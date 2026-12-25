//! Newly authored CUCFS v2.1 extraction module.
//! Extraction is non-overwriting and rejects unsafe paths and symlinked output
//! components. Historical extraction source remains under recovery/.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

use memmap2::Mmap;
use uuid::Uuid;

use crate::btree::{read_all_rag_edges_from_btree, read_all_stalks_from_btree};
use crate::compression::decompress_slab;
use crate::fsck::selected_superblock;
use crate::layout::{
    StalkRecordV2, BLOCK_SIZE, STALK_DIRECTORY, STALK_INVARIANT_LOCKED,
    STALK_QUARANTINED,
};

pub struct ExtractOptions<'a> {
    pub target: &'a Path,
    pub out_dir: &'a Path,
    pub prefix: Option<&'a str>,
    pub include_quarantine: bool,
    pub verbose: bool,
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn sanitize_relative_uri(uri: &str) -> Option<PathBuf> {
    if uri.contains('\\') || uri.contains('\0') || uri.contains(':') {
        return None;
    }
    let trimmed = uri.trim_start_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    let mut clean = PathBuf::new();
    for component in trimmed.split('/') {
        if component.is_empty() || component == "." || component == ".." {
            return None;
        }
        clean.push(component);
    }
    for component in clean.components() {
        if !matches!(component, Component::Normal(_)) {
            return None;
        }
    }
    Some(clean)
}

fn prepare_output_root(path: &Path) -> io::Result<PathBuf> {
    let parent = path.parent().filter(|value| !value.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = fs::canonicalize(parent)?;
    let name = path.file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Output directory must have a final path component"))?;
    let root = parent.join(name);

    match fs::symlink_metadata(&root) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_dir() {
                return Err(io::Error::new(io::ErrorKind::InvalidInput,
                    "Output root must be a regular directory, not a symlink"));
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => fs::create_dir(&root)?,
        Err(error) => return Err(error),
    }

    let canonical = fs::canonicalize(&root)?;
    if !canonical.starts_with(&parent) {
        return Err(invalid_data("Canonical output root escaped its parent"));
    }
    Ok(canonical)
}

fn ensure_safe_directory(root: &Path, relative: &Path) -> io::Result<PathBuf> {
    let mut current = root.to_path_buf();
    for component in relative.components() {
        let name = match component {
            Component::Normal(name) => name,
            _ => return Err(invalid_data("Output path contains a non-normal component")),
        };
        current.push(name);

        match fs::symlink_metadata(&current) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_dir() {
                    return Err(invalid_data(format!(
                        "Output path component is a symlink or non-directory: {:?}",
                        current
                    )));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => fs::create_dir(&current)?,
            Err(error) => return Err(error),
        }

        current = fs::canonicalize(&current)?;
        if !current.starts_with(root) {
            return Err(invalid_data("Output directory escaped the selected root"));
        }
    }
    Ok(current)
}

fn record_uri(record: &StalkRecordV2) -> Result<&str, String> {
    let end = record.name_or_uri.iter().position(|byte| *byte == 0)
        .unwrap_or(record.name_or_uri.len());
    let uri = std::str::from_utf8(&record.name_or_uri[..end])
        .map_err(|_| format!("Stalk {} URI is not valid UTF-8", record.stalk_id))?;
    if uri.is_empty() {
        return Err(format!("Stalk {} has an empty URI", record.stalk_id));
    }
    Ok(uri)
}

fn prefix_matches(uri: &str, prefix: &str) -> bool {
    uri == prefix || uri.strip_prefix(prefix)
        .is_some_and(|remainder| remainder.starts_with('/'))
}

fn restore_payload(
    image: &[u8],
    total_blocks: u64,
    record: &StalkRecordV2,
    tree_pages: &HashSet<u64>,
) -> io::Result<Vec<u8>> {
    if !record.verify_mac() {
        return Err(invalid_data(format!("Stalk {} record digest mismatch", record.stalk_id)));
    }
    if record.overflow_extent_blk != 0 {
        return Err(invalid_data(format!("Stalk {} uses an unsupported overflow extent", record.stalk_id)));
    }
    let extent = record.primary_extent;
    let genesis_extent = record.stalk_id == 1
        && extent.physical_block == 5
        && extent.block_count == 1
        && extent.codec == crate::layout::CODEC_NONE;
    if extent.block_count == 0 || (!genesis_extent && extent.physical_block < 6) {
        return Err(invalid_data(format!("Stalk {} has an invalid data extent", record.stalk_id)));
    }
    if record.stalk_id == 1 && !genesis_extent {
        return Err(invalid_data("Genesis stalk does not reference reserved block 5"));
    }

    let end_block = extent.physical_block.checked_add(extent.block_count as u64)
        .ok_or_else(|| invalid_data("Data extent block range overflow"))?;
    if end_block > total_blocks - 1 {
        return Err(invalid_data("Data extent reaches or exceeds backup superblock"));
    }
    for block in extent.physical_block..end_block {
        if tree_pages.contains(&block) {
            return Err(invalid_data(format!("Data extent overlaps B+ tree page {block}")));
        }
    }

    let start = usize::try_from(extent.physical_block)
        .ok().and_then(|block| block.checked_mul(BLOCK_SIZE))
        .ok_or_else(|| invalid_data("Data extent byte offset overflow"))?;
    let length = usize::try_from(extent.block_count)
        .ok().and_then(|count| count.checked_mul(BLOCK_SIZE))
        .ok_or_else(|| invalid_data("Data extent byte length overflow"))?;
    let end = start.checked_add(length)
        .filter(|end| *end <= image.len())
        .ok_or_else(|| invalid_data("Data extent lies outside the image"))?;
    let expected = usize::try_from(record.byte_length)
        .map_err(|_| invalid_data("Payload length exceeds address space"))?;

    let payload = decompress_slab(&image[start..end], extent.codec, expected)?;
    if *blake3::hash(&payload).as_bytes() != record.payload_blake3 {
        return Err(invalid_data(format!("Stalk {} payload digest mismatch", record.stalk_id)));
    }
    Ok(payload)
}

fn write_new_file(path: &Path, parent: &Path, payload: &[u8], locked: bool) -> io::Result<()> {
    let temp_path = parent.join(format!(
        ".cucfs-extract-{}.tmp",
        Uuid::new_v4().simple()
    ));
    let result: io::Result<()> = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        file.write_all(payload)?;
        file.sync_all()?;
        if locked {
            let mut permissions = file.metadata()?.permissions();
            permissions.set_readonly(true);
            file.set_permissions(permissions)?;
            file.sync_all()?;
        }
        drop(file);

        // A same-directory hard link publishes the complete file atomically
        // without replacing an existing destination.
        fs::hard_link(&temp_path, path)?;
        fs::remove_file(&temp_path)?;
        fs::File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}

pub fn extract_from_volume(opts: &ExtractOptions<'_>) -> io::Result<bool> {
    let target_metadata = fs::symlink_metadata(opts.target)?;
    if target_metadata.file_type().is_symlink() || !target_metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput,
            "Volume target must be a regular non-symlink file"));
    }
    if target_metadata.len() < (BLOCK_SIZE * 16) as u64
        || target_metadata.len() % BLOCK_SIZE as u64 != 0
    {
        return Ok(false);
    }

    let file = OpenOptions::new().read(true).open(opts.target)?;
    // SAFETY: the file is held open and the mapping is read-only.
    let mmap = unsafe { Mmap::map(&file)? };
    let total_blocks = (mmap.len() / BLOCK_SIZE) as u64;
    let superblock = selected_superblock(&mmap).map_err(invalid_data)?;

    let (active, active_pages, active_digest) =
        read_all_stalks_from_btree(&mmap, superblock.active_ledger_root, total_blocks)
            .map_err(invalid_data)?;
    if active_digest != superblock.merkle_root_blake3 {
        return Err(invalid_data("Active root digest disagrees with superblock"));
    }
    let (quarantine, quarantine_pages, _) =
        read_all_stalks_from_btree(&mmap, superblock.quarantine_root, total_blocks)
            .map_err(invalid_data)?;
    let (_rag_edges, rag_pages) =
        read_all_rag_edges_from_btree(&mmap, superblock.rag_index_root, total_blocks)
            .map_err(invalid_data)?;

    let mut tree_pages: HashSet<u64> = active_pages.into_iter().collect();
    tree_pages.extend(quarantine_pages);
    tree_pages.extend(rag_pages);

    let mut records: Vec<(bool, StalkRecordV2)> = Vec::new();
    let mut seen_stalk_ids = HashSet::new();
    for record in active {
        if !seen_stalk_ids.insert(record.stalk_id) {
            return Err(invalid_data(format!("Duplicate stalk ID {} across active/quarantine trees", record.stalk_id)));
        }
        if (record.stalk_flags & STALK_QUARANTINED) != 0
            || record.drift_d > superblock.drift_gate_max
            || record.score_c * superblock.k_compat <= superblock.lambda_cost
        {
            return Err(invalid_data(format!("Active stalk {} violates quarantine or persistence policy", record.stalk_id)));
        }
        records.push((false, record));
    }
    for record in quarantine {
        if !seen_stalk_ids.insert(record.stalk_id) {
            return Err(invalid_data(format!("Duplicate stalk ID {} across active/quarantine trees", record.stalk_id)));
        }
        if (record.stalk_flags & STALK_QUARANTINED) == 0 {
            return Err(invalid_data(format!("Quarantine stalk {} lacks quarantine flag", record.stalk_id)));
        }
        records.push((true, record));
    }
    records.sort_by_key(|(is_quarantine, record)| {
        ((record.stalk_flags & STALK_DIRECTORY) == 0, *is_quarantine, record.stalk_id)
    });

    let prefix = match opts.prefix {
        Some(value) => {
            let value = value.trim_matches('/');
            if value.is_empty() { None } else {
                let safe = sanitize_relative_uri(value)
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Unsafe extraction prefix"))?;
                Some(safe.to_string_lossy().into_owned())
            }
        }
        None => None,
    };

    let root = prepare_output_root(opts.out_dir)?;
    let mut restored_files = 0usize;
    let mut restored_dirs = 0usize;
    let mut skipped_quarantine = 0usize;
    let mut failures = 0usize;
    let mut destinations = HashSet::new();

    for (in_quarantine, record) in records {
        let uri = match record_uri(&record) {
            Ok(uri) => uri,
            Err(error) => {
                eprintln!("[FAIL] {error}");
                failures += 1;
                continue;
            }
        };
        if let Some(prefix) = &prefix {
            if !prefix_matches(uri, prefix) {
                continue;
            }
        }
        let flagged_quarantine = (record.stalk_flags & STALK_QUARANTINED) != 0;
        if in_quarantine != flagged_quarantine {
            eprintln!("[FAIL] Stalk {} quarantine tree/flag mismatch", record.stalk_id);
            failures += 1;
            continue;
        }
        if in_quarantine && !opts.include_quarantine {
            skipped_quarantine += 1;
            continue;
        }

        let relative = match sanitize_relative_uri(uri) {
            Some(path) => path,
            None => {
                eprintln!("[FAIL] Stalk {} has an unsafe extraction URI", record.stalk_id);
                failures += 1;
                continue;
            }
        };
        let destination_relative = if in_quarantine {
            PathBuf::from("quarantine").join(relative)
        } else {
            relative
        };
        if !destinations.insert(destination_relative.clone()) {
            eprintln!("[FAIL] Duplicate extraction destination: {:?}", destination_relative);
            failures += 1;
            continue;
        }

        let is_directory = (record.stalk_flags & STALK_DIRECTORY) != 0;
        if is_directory {
            match ensure_safe_directory(&root, &destination_relative) {
                Ok(_) => restored_dirs += 1,
                Err(error) => {
                    eprintln!("[FAIL] Directory {:?}: {error}", destination_relative);
                    failures += 1;
                }
            }
            continue;
        }

        let payload = match restore_payload(&mmap, total_blocks, &record, &tree_pages) {
            Ok(payload) => payload,
            Err(error) => {
                eprintln!("[FAIL] Stalk {}: {error}", record.stalk_id);
                failures += 1;
                continue;
            }
        };

        let parent_relative = destination_relative.parent().unwrap_or_else(|| Path::new(""));
        let parent = match ensure_safe_directory(&root, parent_relative) {
            Ok(parent) => parent,
            Err(error) => {
                eprintln!("[FAIL] Parent directory for {:?}: {error}", destination_relative);
                failures += 1;
                continue;
            }
        };
        let name = match destination_relative.file_name() {
            Some(name) => name,
            None => {
                failures += 1;
                continue;
            }
        };
        let destination = parent.join(name);
        let locked = (record.stalk_flags & STALK_INVARIANT_LOCKED) != 0;
        match write_new_file(&destination, &parent, &payload, locked) {
            Ok(()) => {
                restored_files += 1;
                if opts.verbose {
                    println!("[RESTORED] Stalk {} -> {:?}", record.stalk_id, destination);
                }
            }
            Err(error) => {
                eprintln!("[FAIL] Could not create {:?}: {error}", destination);
                failures += 1;
            }
        }
    }

    println!(
        "[EXTRACT] restored {} file(s), {} directory(s); skipped quarantine {}; failures {}",
        restored_files, restored_dirs, skipped_quarantine, failures
    );
    Ok(failures == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mkfs::{format_volume, MkfsOptions};
    use uuid::Uuid;

    fn temp_path(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!("cucfs-extract-{label}-{}.tmp", Uuid::new_v4().simple()))
    }

    fn make_volume(target: &Path) {
        let options = MkfsOptions {
            target,
            size_bytes: Some(32 * BLOCK_SIZE as u64),
            label: "EXTRACT_TEST",
            drift_gate_max: 0.15,
            aperture_c_open: 0.85,
            aperture_c_hold: 0.70,
            k_compat: 1.0,
            lambda_cost: 0.1,
            overwrite_existing: false,
        };
        format_volume(&options).unwrap();
    }

    #[test]
    fn uri_sanitizer_rejects_parent_and_platform_paths() {
        assert!(sanitize_relative_uri("../escape").is_none());
        assert!(sanitize_relative_uri("a/../../escape").is_none());
        assert!(sanitize_relative_uri(r"..\escape").is_none());
        assert!(sanitize_relative_uri("C:/escape").is_none());
        assert!(sanitize_relative_uri("folder/file.txt").is_some());
    }

    #[test]
    fn prefix_matching_uses_component_boundaries() {
        assert!(prefix_matches("docs/file.txt", "docs"));
        assert!(!prefix_matches("docstuff/file.txt", "docs"));
        assert!(!prefix_matches("docs-old/file.txt", "docs"));
    }

    #[test]
    fn rejects_nested_symlink_directory() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let root = temp_path("nested-root");
            let outside = temp_path("nested-outside");
            std::fs::create_dir(&root).unwrap();
            std::fs::create_dir(&outside).unwrap();
            symlink(&outside, root.join("redirect")).unwrap();
            assert!(ensure_safe_directory(&root, Path::new("redirect/subdir")).is_err());
            std::fs::remove_file(root.join("redirect")).unwrap();
            std::fs::remove_dir(root).unwrap();
            std::fs::remove_dir(outside).unwrap();
        }
    }

    #[test]
    fn extracts_genesis_payload_without_overwriting() {
        let volume = temp_path("volume");
        let output = temp_path("output");
        make_volume(&volume);
        let options = ExtractOptions {
            target: &volume,
            out_dir: &output,
            prefix: None,
            include_quarantine: false,
            verbose: false,
        };
        assert!(extract_from_volume(&options).unwrap());
        let restored = std::fs::read(output.join("genesis.cuc")).unwrap();
        assert!(std::str::from_utf8(&restored).unwrap().contains("CUCFS_V2_GENESIS"));
        let permissions = std::fs::metadata(output.join("genesis.cuc")).unwrap().permissions();
        assert!(permissions.readonly());

        assert!(!extract_from_volume(&options).unwrap());
        std::fs::remove_file(volume).unwrap();
        std::fs::remove_dir_all(output).unwrap();
    }

    #[test]
    fn refuses_symlink_as_output_root() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let volume = temp_path("symlink-volume");
            let real_output = temp_path("real-output");
            let output_link = temp_path("output-link");
            make_volume(&volume);
            std::fs::create_dir(&real_output).unwrap();
            symlink(&real_output, &output_link).unwrap();

            let options = ExtractOptions {
                target: &volume,
                out_dir: &output_link,
                prefix: None,
                include_quarantine: false,
                verbose: false,
            };
            assert!(extract_from_volume(&options).is_err());
            std::fs::remove_file(volume).unwrap();
            std::fs::remove_file(output_link).unwrap();
            std::fs::remove_dir_all(real_output).unwrap();
        }
    }
}
