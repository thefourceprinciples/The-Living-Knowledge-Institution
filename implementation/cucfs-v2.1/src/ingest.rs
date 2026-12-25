//! Newly authored CUCFS v2.1 ingestion implementation.
//!
//! This file is not recovered historical source. It is an integration candidate.
//! It stages the complete modified image in memory and commits by same-directory
//! atomic rename; it never mutates the original image in place.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::btree::{
    read_all_rag_edges_from_btree, read_all_stalks_from_btree, write_rag_btree,
    write_stalk_btree, DynamicBlockAllocator,
};
use crate::compression::{blocks_for_slab, compress_slab, select_profile_for_uri};
use crate::layout::{
    ExtentRun, RagEdgeV2, StalkRecordV2, SuperblockV2, BLOCK_SIZE, CODEC_NONE,
    EDGE_ACTIVE, EDGE_CROSS_DIR, EDGE_HARMONIC_LOCK, FLAG_COHERENT_CLEAN,
    FLAG_QUARANTINE_ALERT, STALK_ACTIVE, STALK_DIRECTORY, STALK_INVARIANT_LOCKED,
    STALK_QUARANTINED,
};
use crate::policy::{evaluate_with_policy, DomainPolicy, POLICY_FILENAME};

const FIRST_ALLOCATABLE_BLOCK: u64 = 6;
const MAX_URI_BYTES: usize = 55;
const MAX_POLICY_BYTES: u64 = 1024 * 1024;

pub struct IngestOptions<'a> {
    pub target: &'a Path,
    pub source: &'a Path,
    pub uri_prefix: Option<&'a str>,
    pub recursive: bool,
    pub lock: bool,
    pub min_rho: f32,
}

#[derive(Debug)]
struct IngestItem {
    is_dir: bool,
    local_path: Option<PathBuf>,
    uri: String,
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn checked_block_end(start: u64, count: u32) -> io::Result<u64> {
    start
        .checked_add(count as u64)
        .ok_or_else(|| invalid_data("Extent block range overflow"))
}

fn checked_byte_range(block: u64, count: u32, total_bytes: usize) -> io::Result<std::ops::Range<usize>> {
    let start = usize::try_from(block)
        .ok()
        .and_then(|v| v.checked_mul(BLOCK_SIZE))
        .ok_or_else(|| invalid_data("Block offset does not fit address space"))?;
    let length = usize::try_from(count)
        .ok()
        .and_then(|v| v.checked_mul(BLOCK_SIZE))
        .ok_or_else(|| invalid_data("Extent length does not fit address space"))?;
    let end = start
        .checked_add(length)
        .ok_or_else(|| invalid_data("Extent byte range overflow"))?;
    if end > total_bytes {
        return Err(invalid_data("Extent points beyond the volume image"));
    }
    Ok(start..end)
}

fn valid_uri_prefix(prefix: &str) -> io::Result<String> {
    let trimmed = prefix.trim_matches('/');
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.contains('\\') || trimmed.contains('\0') || trimmed.contains(':') {
        return Err(invalid_input("URI prefix contains a forbidden character"));
    }
    for component in trimmed.split('/') {
        if component.is_empty() || component == "." || component == ".." {
            return Err(invalid_input("URI prefix contains an empty or traversal component"));
        }
    }
    if trimmed.as_bytes().len() > MAX_URI_BYTES {
        return Err(invalid_input("URI prefix exceeds the 55-byte on-disk name limit"));
    }
    Ok(trimmed.to_string())
}

fn push_uri_parents(items: &mut Vec<IngestItem>, uri: &str) {
    let parts: Vec<&str> = uri.split('/').collect();
    for depth in 1..parts.len() {
        items.push(IngestItem {
            is_dir: true,
            local_path: None,
            uri: parts[..depth].join("/"),
        });
    }
}

fn collect_items(source: &Path, prefix: Option<&str>, recursive: bool) -> io::Result<Vec<IngestItem>> {
    let source_meta = fs::symlink_metadata(source)?;
    if source_meta.file_type().is_symlink() {
        return Err(invalid_input("Source root may not be a symbolic link"));
    }
    if !source_meta.is_file() && !source_meta.is_dir() {
        return Err(invalid_input("Source must be a regular file or directory"));
    }

    let canonical_root = fs::canonicalize(source)?;
    let mut items = Vec::new();

    if canonical_root.is_file() {
        let name = canonical_root
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or_else(|| invalid_input("Source filename is not valid UTF-8"))?;
        let uri = match prefix {
            Some(value) => valid_uri_prefix(value)?,
            None => name.to_string(),
        };
        if uri.is_empty() {
            return Err(invalid_input("A file URI may not be empty"));
        }
        push_uri_parents(&mut items, &uri);
        items.push(IngestItem {
            is_dir: false,
            local_path: Some(canonical_root),
            uri,
        });
        return validate_item_uris(items);
    }

    if !recursive {
        return Err(invalid_input("Directory ingestion requires recursive=true"));
    }

    let root_prefix = match prefix {
        Some(value) => valid_uri_prefix(value)?,
        None => canonical_root
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or_else(|| invalid_input("Source directory name is not valid UTF-8"))?
            .to_string(),
    };

    if !root_prefix.is_empty() {
        items.push(IngestItem {
            is_dir: true,
            local_path: None,
            uri: root_prefix.clone(),
        });
    }

    fn walk(
        dir: &Path,
        root: &Path,
        prefix: &str,
        output: &mut Vec<IngestItem>,
    ) -> io::Result<()> {
        let mut entries = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|entry| entry.file_name());

        for entry in entries {
            let file_type = entry.file_type()?;
            if file_type.is_symlink() {
                return Err(invalid_input(format!(
                    "Symbolic link is not permitted in ingestion tree: {}",
                    entry.path().display()
                )));
            }
            if !file_type.is_dir() && !file_type.is_file() {
                continue;
            }

            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| invalid_input("Non-UTF-8 path component is not supported"))?;
            if name.starts_with('.') && name != POLICY_FILENAME {
                continue;
            }

            let path = entry.path();
            let canonical = fs::canonicalize(&path)?;
            if !canonical.starts_with(root) {
                return Err(invalid_input("Canonical source path escaped the selected root"));
            }

            let relative = canonical
                .strip_prefix(root)
                .map_err(|_| invalid_input("Source path is outside the selected root"))?;
            let relative_uri = relative
                .components()
                .map(|component| match component {
                    Component::Normal(value) => value
                        .to_str()
                        .ok_or_else(|| invalid_input("Non-UTF-8 path component is not supported")),
                    _ => Err(invalid_input("Unexpected path traversal component")),
                })
                .collect::<io::Result<Vec<_>>>()?
                .join("/");
            let uri = if prefix.is_empty() {
                relative_uri
            } else {
                format!("{}/{}", prefix, relative_uri)
            };
            if uri.as_bytes().len() > MAX_URI_BYTES {
                return Err(invalid_input(format!(
                    "Destination URI exceeds 55 bytes: {}",
                    uri
                )));
            }

            if file_type.is_dir() {
                output.push(IngestItem {
                    is_dir: true,
                    local_path: None,
                    uri,
                });
                walk(&canonical, root, prefix, output)?;
            } else {
                output.push(IngestItem {
                    is_dir: false,
                    local_path: Some(canonical),
                    uri,
                });
            }
        }
        Ok(())
    }

    walk(&canonical_root, &canonical_root, &root_prefix, &mut items)?;
    validate_item_uris(items)
}

fn validate_item_uris(items: Vec<IngestItem>) -> io::Result<Vec<IngestItem>> {
    let mut seen = HashSet::new();
    for item in &items {
        if item.uri.is_empty() || item.uri.as_bytes().len() > MAX_URI_BYTES {
            return Err(invalid_input(format!("Invalid destination URI: {}", item.uri)));
        }
        if !seen.insert(item.uri.clone()) {
            return Err(invalid_input(format!("Duplicate destination URI: {}", item.uri)));
        }
    }
    Ok(items)
}

fn read_policy_value(path: &Path, root: &Path, fallback: f32) -> io::Result<DomainPolicy> {
    let mut cursor = path.parent();
    while let Some(dir) = cursor {
        if !dir.starts_with(root) {
            return Err(invalid_input("Policy search escaped the source root"));
        }
        let candidate = dir.join(POLICY_FILENAME);
        match fs::symlink_metadata(&candidate) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_file() {
                    return Err(invalid_input("Policy file must be a regular, non-symlink file"));
                }
                if metadata.len() > MAX_POLICY_BYTES {
                    return Err(invalid_input("Policy file exceeds the 1 MiB limit"));
                }
                let canonical = fs::canonicalize(&candidate)?;
                if !canonical.starts_with(root) {
                    return Err(invalid_input("Canonical policy path escaped the source root"));
                }
                let raw = fs::read(&canonical)?;
                return parse_policy(&raw, fallback);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        if dir == root {
            break;
        }
        cursor = dir.parent();
    }
    Ok(DomainPolicy::with_default_drift(fallback))
}

fn parse_policy(raw: &[u8], fallback: f32) -> io::Result<DomainPolicy> {
    let value: serde_json::Value =
        serde_json::from_slice(raw).map_err(|error| invalid_data(format!("Invalid policy JSON: {}", error)))?;
    let object = value
        .as_object()
        .ok_or_else(|| invalid_data("Policy root must be a JSON object"))?;

    const ALLOWED: &[&str] = &[
        "policy_id",
        "evaluator",
        "drift_gate_max",
        "required_json_keys",
        "min_bytes",
        "auto_lock_on_pass",
    ];
    for key in object.keys() {
        if !ALLOWED.contains(&key.as_str()) {
            return Err(invalid_data(format!("Unsupported policy field: {}", key)));
        }
    }

    let mut policy = DomainPolicy::with_default_drift(fallback);

    if let Some(value) = object.get("policy_id") {
        let name = value
            .as_str()
            .filter(|value| !value.trim().is_empty() && value.len() <= 128)
            .ok_or_else(|| invalid_data("policy_id must be a non-empty string of at most 128 bytes"))?;
        policy.policy_name = name.to_string();
    }

    if let Some(value) = object.get("evaluator") {
        let evaluator = value
            .as_str()
            .ok_or_else(|| invalid_data("evaluator must be a string"))?;
        if !matches!(
            evaluator,
            "auto" | "json_schema" | "media_header" | "csv_tabular" | "code_syntax" | "generic"
        ) {
            return Err(invalid_data("Unsupported policy evaluator"));
        }
        policy.evaluator = evaluator.to_string();
    }

    if let Some(value) = object.get("drift_gate_max") {
        let number = value
            .as_f64()
            .filter(|number| number.is_finite() && (0.0..=1.0).contains(number))
            .ok_or_else(|| invalid_data("drift_gate_max must be a finite number in [0, 1]"))?;
        policy.drift_gate_max = number as f32;
    }

    if let Some(value) = object.get("required_json_keys") {
        let values = value
            .as_array()
            .ok_or_else(|| invalid_data("required_json_keys must be an array"))?;
        let mut keys = Vec::with_capacity(values.len());
        for value in values {
            let key = value
                .as_str()
                .filter(|key| !key.is_empty() && key.len() <= 256)
                .ok_or_else(|| invalid_data("Each required_json_keys entry must be a non-empty string"))?;
            keys.push(key.to_string());
        }
        policy.required_keys = keys;
    }

    if let Some(value) = object.get("min_bytes") {
        let number = value
            .as_u64()
            .and_then(|number| usize::try_from(number).ok())
            .ok_or_else(|| invalid_data("min_bytes must be a non-negative integer"))?;
        policy.min_bytes = number;
    }

    if let Some(value) = object.get("auto_lock_on_pass") {
        policy.auto_lock_on_pass = value
            .as_bool()
            .ok_or_else(|| invalid_data("auto_lock_on_pass must be boolean"))?;
    }

    // No shell command field is accepted. External commands are never run by ingestion.
    policy.linter_cmd = None;
    Ok(policy)
}

fn compute_rune_resonance(a: &[i8; 32], b: &[i8; 32]) -> (f32, u16) {
    let mut dot = 0i32;
    let mut norm_a = 0i32;
    let mut norm_b = 0i32;
    let mut shared = 0u16;
    for index in 0..32 {
        let left = a[index] as i32;
        let right = b[index] as i32;
        dot += left * right;
        norm_a += left * left;
        norm_b += right * right;
        if left != 0 && left == right {
            shared += 1;
        }
    }
    if norm_a == 0 || norm_b == 0 {
        return (0.0, 0);
    }
    let denominator = (norm_a as f32).sqrt() * (norm_b as f32).sqrt();
    let rho = dot as f32 / denominator;
    if !rho.is_finite() {
        return (0.0, 0);
    }
    (((rho * 10_000.0).round() / 10_000.0).clamp(-1.0, 1.0), shared)
}

fn sign_rag_edge(edge: &mut RagEdgeV2) {
    let bytes = bytemuck::bytes_of(edge);
    let digest = blake3::hash(&bytes[..0x30]);
    edge.edge_blake3_128.copy_from_slice(&digest.as_bytes()[..16]);
}

fn verify_rag_edge(edge: &RagEdgeV2) -> io::Result<()> {
    if edge.edge_id == 0 || edge.src_stalk_id == 0 || edge.dst_stalk_id == 0 {
        return Err(invalid_data("Existing RAG edge contains a reserved zero identifier"));
    }
    if !edge.resonance_weight.is_finite()
        || !(-1.0..=1.0).contains(&edge.resonance_weight)
        || !edge.phase_delta.is_finite()
        || edge.phase_delta < 0.0
    {
        return Err(invalid_data("Existing RAG edge contains invalid numeric fields"));
    }
    let bytes = bytemuck::bytes_of(edge);
    let digest = blake3::hash(&bytes[..0x30]);
    if &edge.edge_blake3_128[..] != &digest.as_bytes()[..16] {
        return Err(invalid_data("Existing RAG edge failed its BLAKE3 check"));
    }
    Ok(())
}

fn make_directory_record(stalk_id: u64, uri: &str, now_ns: u64) -> io::Result<StalkRecordV2> {
    let mut name = [0u8; 56];
    name[..uri.len()].copy_from_slice(uri.as_bytes());
    let runes = [1i8; 32];
    let mut record = StalkRecordV2 {
        stalk_id,
        parent_stalk_id: 0,
        created_ns: now_ns,
        modified_ns: now_ns,
        byte_length: 0,
        primary_extent: ExtentRun {
            logical_offset: 0,
            physical_block: 0,
            block_count: 0,
            flags: 0,
            codec: CODEC_NONE,
        },
        overflow_extent_blk: 0,
        stalk_flags: STALK_ACTIVE | STALK_DIRECTORY,
        aperture_state: 10_000,
        score_o: 1.0,
        score_e: 1.0,
        score_h: 1.0,
        score_x: 1.0,
        score_c: 1.0,
        drift_d: 0.0,
        lsh_band_sig: StalkRecordV2::compute_lsh_sig(&runes),
        rune_stalk_32: runes,
        payload_blake3: *blake3::hash(b"").as_bytes(),
        name_or_uri: name,
        record_blake3: [0u8; 32],
    };
    record.record_blake3 = record.compute_mac();
    Ok(record)
}

fn verify_existing_record(record: &StalkRecordV2, total_blocks: u64) -> io::Result<u64> {
    if !record.verify_mac() {
        return Err(invalid_data(format!("Existing stalk {} failed its BLAKE3 check", record.stalk_id)));
    }
    if record.stalk_id == 0 {
        return Err(invalid_data("Existing stalk has reserved ID zero"));
    }
    let scores = [
        record.score_o,
        record.score_e,
        record.score_h,
        record.score_x,
        record.score_c,
        record.drift_d,
    ];
    if !scores.iter().all(|value| value.is_finite())
        || scores[..5].iter().any(|value| !(0.0..=1.0).contains(value))
        || !(0.0..=1.0).contains(&record.drift_d)
    {
        return Err(invalid_data("Existing stalk contains invalid or non-finite scores"));
    }
    if (record.stalk_flags & STALK_DIRECTORY) != 0 {
        if record.byte_length != 0 || record.primary_extent.block_count != 0 {
            return Err(invalid_data("Directory record unexpectedly owns a data extent"));
        }
        return Ok(0);
    }
    if record.byte_length == 0 && record.primary_extent.block_count == 0 {
        return Ok(0);
    }
    if record.primary_extent.block_count == 0 {
        return Err(invalid_data("Non-empty file record has an empty extent"));
    }
    let end = checked_block_end(
        record.primary_extent.physical_block,
        record.primary_extent.block_count,
    )?;
    if record.primary_extent.physical_block < 2 || end >= total_blocks {
        return Err(invalid_data("Existing data extent overlaps reserved superblock space or exceeds image"));
    }
    Ok(end)
}

fn read_superblock(bytes: &[u8], offset: usize) -> io::Result<SuperblockV2> {
    let end = offset
        .checked_add(BLOCK_SIZE)
        .ok_or_else(|| invalid_data("Superblock offset overflow"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| invalid_data("Superblock lies outside image"))?;
    Ok(bytemuck::pod_read_unaligned(slice))
}

fn choose_superblock(bytes: &[u8], total_blocks: u64) -> io::Result<SuperblockV2> {
    let primary = read_superblock(bytes, BLOCK_SIZE)?;
    let backup_offset = usize::try_from(total_blocks - 1)
        .ok()
        .and_then(|block| block.checked_mul(BLOCK_SIZE))
        .ok_or_else(|| invalid_data("Backup superblock offset overflow"))?;
    let backup = read_superblock(bytes, backup_offset)?;

    let primary_ok = primary.verify_mac()
        && primary.block_size as usize == BLOCK_SIZE
        && primary.total_blocks == total_blocks;
    let backup_ok = backup.verify_mac()
        && backup.block_size as usize == BLOCK_SIZE
        && backup.total_blocks == total_blocks;

    match (primary_ok, backup_ok) {
        (false, false) => Err(invalid_data("Both superblocks are invalid or disagree with image geometry")),
        (true, false) => Ok(primary),
        (false, true) => Ok(backup),
        (true, true) if primary.generation_epoch > backup.generation_epoch => Ok(primary),
        (true, true) if backup.generation_epoch > primary.generation_epoch => Ok(backup),
        (true, true) if primary.superblock_blake3 == backup.superblock_blake3 => Ok(primary),
        (true, true) => Err(invalid_data("Superblocks have equal epochs but conflicting contents")),
    }
}

fn stage_and_commit(target: &Path, image: &[u8], original_permissions: fs::Permissions) -> io::Result<()> {
    let parent = target
        .parent()
        .ok_or_else(|| invalid_input("Target volume has no parent directory"))?;
    let file_name = target
        .file_name()
        .ok_or_else(|| invalid_input("Target volume has no filename"))?
        .to_string_lossy();

    let mut temporary_path = None;
    let mut temporary_file = None;
    for attempt in 0..32u32 {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let candidate = parent.join(format!(
            ".{}.cucfs-stage-{}-{}-{}",
            file_name,
            std::process::id(),
            nonce,
            attempt
        ));
        match OpenOptions::new().write(true).create_new(true).open(&candidate) {
            Ok(file) => {
                temporary_path = Some(candidate);
                temporary_file = Some(file);
                break;
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }

    let path = temporary_path.ok_or_else(|| {
        io::Error::new(io::ErrorKind::AlreadyExists, "Could not allocate a unique staging filename")
    })?;
    let mut file = temporary_file.expect("temporary file is paired with its path");

    let result = (|| {
        file.write_all(image)?;
        file.sync_all()?;
        file.set_permissions(original_permissions)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&path, target)?;
        File::open(parent)?.sync_all()?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&path);
    }
    result
}

pub fn ingest_into_volume(opts: &IngestOptions<'_>) -> io::Result<()> {
    if !opts.min_rho.is_finite() || !(-1.0..=1.0).contains(&opts.min_rho) {
        return Err(invalid_input("min_rho must be finite and within [-1, 1]"));
    }

    let items = collect_items(opts.source, opts.uri_prefix, opts.recursive)?;
    if items.is_empty() {
        return Ok(());
    }
    let canonical_source = fs::canonicalize(opts.source)?;
    let policy_root = if canonical_source.is_dir() {
        canonical_source.clone()
    } else {
        canonical_source
            .parent()
            .ok_or_else(|| invalid_input("Source file has no parent directory"))?
            .to_path_buf()
    };

    let target_meta = fs::symlink_metadata(opts.target)?;
    if target_meta.file_type().is_symlink() || !target_meta.is_file() {
        return Err(invalid_input("Target volume must be a regular, non-symlink file"));
    }
    let target = fs::canonicalize(opts.target)?;
    let target_meta = fs::metadata(&target)?;
    let image_len = usize::try_from(target_meta.len())
        .map_err(|_| invalid_data("Volume image is larger than this platform can address"))?;
    if image_len < BLOCK_SIZE * 16 || image_len % BLOCK_SIZE != 0 {
        return Err(invalid_data("Volume image must be block-aligned and at least 16 blocks"));
    }
    let total_blocks = (image_len / BLOCK_SIZE) as u64;
    let words = image_len / std::mem::size_of::<u64>();
    let mut image_words = Vec::<u64>::new();
    image_words
        .try_reserve_exact(words)
        .map_err(|_| io::Error::new(io::ErrorKind::OutOfMemory, "Unable to stage volume image in memory"))?;
    image_words.resize(words, 0);
    let image_bytes: &mut [u8] = bytemuck::cast_slice_mut(&mut image_words);
    File::open(&target)?.read_exact(image_bytes)?;

    let mut superblock = choose_superblock(image_bytes, total_blocks)?;
    if !superblock.drift_gate_max.is_finite()
        || !(0.0..=1.0).contains(&superblock.drift_gate_max)
        || !superblock.k_compat.is_finite()
        || !superblock.lambda_cost.is_finite()
        || !superblock.global_coherence.is_finite()
    {
        return Err(invalid_data("Superblock contains invalid numeric policy or coherence fields"));
    }
    let previous_superblock_digest = superblock.superblock_blake3;

    for root in [
        superblock.active_ledger_root,
        superblock.quarantine_root,
        superblock.rag_index_root,
    ] {
        if root < 2 || root >= total_blocks - 1 {
            return Err(invalid_data("A superblock B+ tree root is outside the allocatable image range"));
        }
    }

    let (existing_active, old_active_pages, _) =
        read_all_stalks_from_btree(image_bytes, superblock.active_ledger_root, total_blocks)
            .map_err(invalid_data)?;
    let (mut quarantine_records, old_quarantine_pages, _) =
        read_all_stalks_from_btree(image_bytes, superblock.quarantine_root, total_blocks)
            .map_err(invalid_data)?;
    let (existing_edges, old_rag_pages) =
        read_all_rag_edges_from_btree(image_bytes, superblock.rag_index_root, total_blocks)
            .map_err(invalid_data)?;
    for edge in &existing_edges {
        verify_rag_edge(edge)?;
    }

    let mut high_water = superblock.free_space_root.max(FIRST_ALLOCATABLE_BLOCK);
    let mut active_by_uri = HashMap::<String, StalkRecordV2>::new();
    let mut max_stalk_id = 0u64;

    for record in existing_active {
        high_water = high_water.max(verify_existing_record(&record, total_blocks)?);
        max_stalk_id = max_stalk_id.max(record.stalk_id);
        let uri = std::str::from_utf8(&record.name_or_uri)
            .map_err(|_| invalid_data("Existing active record URI is not UTF-8"))?
            .trim_end_matches('\0')
            .to_string();
        if uri.is_empty() || active_by_uri.insert(uri.clone(), record).is_some() {
            return Err(invalid_data(format!("Duplicate or empty active record URI: {}", uri)));
        }
    }

    for record in &quarantine_records {
        high_water = high_water.max(verify_existing_record(record, total_blocks)?);
        max_stalk_id = max_stalk_id.max(record.stalk_id);
    }

    for block in old_active_pages
        .iter()
        .chain(&old_quarantine_pages)
        .chain(&old_rag_pages)
    {
        if *block < 2 || *block >= total_blocks - 1 {
            return Err(invalid_data("B+ tree traversal returned an invalid page block"));
        }
        high_water = high_water.max(block + 1);
    }
    if high_water >= total_blocks - 1 {
        return Err(io::Error::new(io::ErrorKind::StorageFull, "No append-only allocation space remains"));
    }

    let mut allocator = DynamicBlockAllocator::new(total_blocks, high_water);
    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .min(u64::MAX as u128) as u64;

    let mut updated_active = Vec::<StalkRecordV2>::new();
    let mut ingested_files = 0usize;
    let mut quarantined_files = 0usize;
    let mut created_directories = 0usize;
    let mut raw_bytes_total = 0u64;
    let mut stored_bytes_total = 0u64;

    for item in items {
        let uri = item.uri;
        if item.is_dir {
            if active_by_uri.contains_key(&uri) {
                continue;
            }
            max_stalk_id = max_stalk_id
                .checked_add(1)
                .ok_or_else(|| invalid_data("Stalk ID space exhausted"))?;
            let record = make_directory_record(max_stalk_id, &uri, now_ns)?;
            active_by_uri.insert(uri, record);
            created_directories += 1;
            continue;
        }

        let local_path = item
            .local_path
            .ok_or_else(|| invalid_data("File ingestion item is missing its source path"))?;
        if local_path == target {
            return Err(invalid_input("The target volume may not also be an ingestion source"));
        }
        if canonical_source.is_dir() && !local_path.starts_with(&canonical_source) {
            return Err(invalid_input("File path escaped source root"));
        }
        let payload_len = fs::metadata(&local_path)?.len();
        if payload_len > u32::MAX as u64 {
            return Err(invalid_input("Individual file exceeds the v2.1 32-bit slab length limit"));
        }
        let payload = fs::read(&local_path)?;
        if payload.len() as u64 != payload_len {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "Source file changed while being read"));
        }

        let previous_id = match active_by_uri.get(&uri) {
            Some(previous) if (previous.stalk_flags & STALK_INVARIANT_LOCKED) != 0 => {
                return Err(invalid_input(format!("Destination is invariant-locked: {}", uri)));
            }
            Some(previous) => previous.stalk_id,
            None => 0,
        };

        let is_policy_file = local_path.file_name().and_then(|name| name.to_str()) == Some(POLICY_FILENAME);
        let policy = if is_policy_file {
            DomainPolicy::with_default_drift(superblock.drift_gate_max)
        } else {
            read_policy_value(&local_path, &policy_root, superblock.drift_gate_max)?
        };
        if !policy.drift_gate_max.is_finite()
            || !(0.0..=1.0).contains(&policy.drift_gate_max)
        {
            return Err(invalid_data(format!("Policy has an invalid drift threshold for {}", uri)));
        }
        let outcome = evaluate_with_policy(&uri, &payload, &policy);
        if outcome.payload_blake3 != *blake3::hash(&payload).as_bytes() {
            return Err(invalid_data(format!("Evaluator digest mismatch for {}", uri)));
        }
        if outcome.runes.iter().any(|rune| !(-1..=1).contains(rune)) {
            return Err(invalid_data(format!("Evaluator returned an invalid rune value for {}", uri)));
        }
        let (score_o, score_e, score_h, score_x) = outcome.scores;
        let score_c = score_o * score_e * score_h * score_x;
        if ![score_o, score_e, score_h, score_x, score_c, outcome.drift_d].iter().all(|value| value.is_finite()) {
            return Err(invalid_data(format!("Evaluator returned non-finite scores for {}", uri)));
        }
        if [score_o, score_e, score_h, score_x, score_c]
            .iter()
            .any(|value| !(0.0..=1.0).contains(value))
            || !(0.0..=1.0).contains(&outcome.drift_d)
        {
            return Err(invalid_data(format!("Evaluator returned out-of-range scores for {}", uri)));
        }
        let margin = score_c * superblock.k_compat - superblock.lambda_cost;
        if !margin.is_finite() {
            return Err(invalid_data("Compatibility margin is non-finite"));
        }
        let passed = outcome.drift_d <= policy.drift_gate_max && margin > 0.0;

        let profile = select_profile_for_uri(&uri, &payload);
        let compressed = compress_slab(&payload, profile)?;
        if compressed.data.len() > u32::MAX as usize {
            return Err(invalid_input("Compressed payload exceeds the v2.1 extent limit"));
        }
        let block_count = blocks_for_slab(compressed.data.len());
        if block_count == 0 {
            return Err(invalid_data("Compression layer returned an empty extent allocation"));
        }
        let physical_block = allocator.alloc_contiguous(block_count as u64)?;
        let range = checked_byte_range(physical_block, block_count, image_bytes.len())?;
        if range.end > image_bytes.len() - BLOCK_SIZE {
            return Err(invalid_data("New payload allocation overlaps backup superblock"));
        }
        image_bytes[range.clone()].fill(0);
        let data_end = range
            .start
            .checked_add(compressed.data.len())
            .ok_or_else(|| invalid_data("Compressed payload byte range overflow"))?;
        if data_end > range.end {
            return Err(invalid_data("Compressed payload exceeds allocated extent"));
        }
        image_bytes[range.start..data_end].copy_from_slice(&compressed.data);

        raw_bytes_total = raw_bytes_total
            .checked_add(payload.len() as u64)
            .ok_or_else(|| invalid_data("Raw byte accounting overflow"))?;
        stored_bytes_total = stored_bytes_total
            .checked_add(compressed.data.len() as u64)
            .ok_or_else(|| invalid_data("Stored byte accounting overflow"))?;

        max_stalk_id = max_stalk_id
            .checked_add(1)
            .ok_or_else(|| invalid_data("Stalk ID space exhausted"))?;
        let mut name = [0u8; 56];
        name[..uri.len()].copy_from_slice(uri.as_bytes());
        let mut record = StalkRecordV2 {
            stalk_id: max_stalk_id,
            parent_stalk_id: previous_id,
            created_ns: now_ns,
            modified_ns: now_ns,
            byte_length: payload.len() as u64,
            primary_extent: ExtentRun {
                logical_offset: 0,
                physical_block,
                block_count,
                flags: 0x01,
                codec: compressed.codec,
            },
            overflow_extent_blk: 0,
            stalk_flags: if passed {
                STALK_ACTIVE
                    | if opts.lock || policy.auto_lock_on_pass || is_policy_file {
                        STALK_INVARIANT_LOCKED
                    } else {
                        0
                    }
            } else {
                STALK_ACTIVE | STALK_QUARANTINED
            },
            aperture_state: if passed { 10_000 } else { 2_500 },
            score_o,
            score_e,
            score_h,
            score_x,
            score_c,
            drift_d: outcome.drift_d,
            lsh_band_sig: StalkRecordV2::compute_lsh_sig(&outcome.runes),
            rune_stalk_32: outcome.runes,
            payload_blake3: outcome.payload_blake3,
            name_or_uri: name,
            record_blake3: [0u8; 32],
        };
        record.record_blake3 = record.compute_mac();

        if passed {
            active_by_uri.insert(uri, record);
            updated_active.push(record);
            ingested_files += 1;
        } else {
            quarantine_records.push(record);
            quarantined_files += 1;
        }
    }

    let mut active_records: Vec<StalkRecordV2> = active_by_uri.into_values().collect();
    active_records.sort_by_key(|record| record.stalk_id);
    quarantine_records.sort_by_key(|record| record.stalk_id);

    let new_epoch = superblock
        .generation_epoch
        .checked_add(1)
        .ok_or_else(|| invalid_data("Superblock generation epoch exhausted"))?;
    let (active_root, new_merkle) =
        write_stalk_btree(image_bytes, &mut allocator, new_epoch, &active_records)?;
    let (quarantine_root, _) =
        write_stalk_btree(image_bytes, &mut allocator, new_epoch, &quarantine_records)?;

    let updated_ids: HashSet<u64> = updated_active.iter().map(|record| record.stalk_id).collect();
    let mut max_edge_id = 0u64;
    let mut edges = Vec::<RagEdgeV2>::new();
    for edge in existing_edges {
        if edge.edge_id > 0 && (edge.edge_flags & EDGE_ACTIVE) != 0 {
            max_edge_id = max_edge_id.max(edge.edge_id);
            if !updated_ids.contains(&edge.src_stalk_id) && !updated_ids.contains(&edge.dst_stalk_id) {
                edges.push(edge);
            }
        }
    }

    let active_files: Vec<&StalkRecordV2> = active_records
        .iter()
        .filter(|record| (record.stalk_flags & STALK_DIRECTORY) == 0)
        .collect();
    let mut seen_pairs: HashSet<(u64, u64)> = edges
        .iter()
        .map(|edge| (
            edge.src_stalk_id.min(edge.dst_stalk_id),
            edge.src_stalk_id.max(edge.dst_stalk_id),
        ))
        .collect();

    let mut new_edges = 0usize;
    for source in &updated_active {
        let source_uri = std::str::from_utf8(&source.name_or_uri)
            .map_err(|_| invalid_data("New source URI is not UTF-8"))?
            .trim_end_matches('\0');
        let source_dir = source_uri.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
        for peer in &active_files {
            if peer.stalk_id == source.stalk_id {
                continue;
            }
            let pair = (
                source.stalk_id.min(peer.stalk_id),
                source.stalk_id.max(peer.stalk_id),
            );
            if !seen_pairs.insert(pair) {
                continue;
            }
            let (rho, shared) = compute_rune_resonance(&source.rune_stalk_32, &peer.rune_stalk_32);
            if rho < opts.min_rho {
                continue;
            }
            let peer_uri = std::str::from_utf8(&peer.name_or_uri)
                .map_err(|_| invalid_data("Existing peer URI is not UTF-8"))?
                .trim_end_matches('\0');
            let peer_dir = peer_uri.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
            let mut flags = EDGE_ACTIVE;
            if rho >= 0.90 {
                flags |= EDGE_HARMONIC_LOCK;
            }
            if source_dir != peer_dir {
                flags |= EDGE_CROSS_DIR;
            }
            max_edge_id = max_edge_id
                .checked_add(1)
                .ok_or_else(|| invalid_data("RAG edge ID space exhausted"))?;
            let mut edge = RagEdgeV2 {
                edge_id: max_edge_id,
                src_stalk_id: source.stalk_id,
                dst_stalk_id: peer.stalk_id,
                resonance_weight: rho,
                phase_delta: ((source.score_c - peer.score_c).abs() * 10_000.0).round() / 10_000.0,
                edge_flags: flags,
                shared_runes: shared,
                created_ns: now_ns,
                reserved_zero: [0u8; 4],
                edge_blake3_128: [0u8; 16],
            };
            sign_rag_edge(&mut edge);
            edges.push(edge);
            new_edges += 1;
        }
    }
    edges.sort_by_key(|edge| edge.edge_id);
    let (rag_root, _) = write_rag_btree(image_bytes, &mut allocator, new_epoch, &edges)?;

    for old_block in old_active_pages
        .into_iter()
        .chain(old_quarantine_pages)
        .chain(old_rag_pages)
    {
        allocator.free_block(old_block);
    }

    let record_count = active_records.len() + quarantine_records.len();
    let average_coherence = if record_count == 0 {
        1.0
    } else {
        active_records
            .iter()
            .chain(quarantine_records.iter())
            .map(|record| record.score_c)
            .sum::<f32>()
            / record_count as f32
    };
    if !average_coherence.is_finite() {
        return Err(invalid_data("Average coherence is non-finite"));
    }

    superblock.prev_sb_blake3 = previous_superblock_digest;
    superblock.generation_epoch = new_epoch;
    superblock.active_ledger_root = active_root;
    superblock.quarantine_root = quarantine_root;
    superblock.rag_index_root = rag_root;
    superblock.free_space_root = allocator.next_unallocated;
    superblock.free_blocks = allocator.free_count();
    superblock.global_coherence = (average_coherence * 10_000.0).round() / 10_000.0;
    superblock.quarantined_count = u32::try_from(quarantine_records.len())
        .map_err(|_| invalid_data("Quarantine record count exceeds on-disk limit"))?;
    superblock.state_flags = if superblock.quarantined_count > 0 {
        FLAG_QUARANTINE_ALERT
    } else {
        FLAG_COHERENT_CLEAN
    };
    superblock.merkle_root_blake3 = new_merkle;
    superblock.superblock_blake3 = superblock.compute_mac();

    let superblock_bytes = bytemuck::bytes_of(&superblock);
    image_bytes[BLOCK_SIZE..BLOCK_SIZE * 2].copy_from_slice(superblock_bytes);
    let backup_start = (total_blocks as usize - 1) * BLOCK_SIZE;
    image_bytes[backup_start..backup_start + BLOCK_SIZE].copy_from_slice(superblock_bytes);

    stage_and_commit(&target, image_bytes, target_meta.permissions())?;

    println!(
        "[INGEST V2.1 COMMITTED] Epoch={} | active={} | quarantined={} | directories={} | new_rag_edges={}",
        superblock.generation_epoch,
        ingested_files,
        quarantined_files,
        created_directories,
        new_edges
    );
    println!(
        "Payload bytes: {} raw -> {} stored",
        raw_bytes_total,
        stored_bytes_total
    );
    Ok(())
}
