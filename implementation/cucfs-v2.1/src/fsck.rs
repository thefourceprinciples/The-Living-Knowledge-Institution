//! Newly authored CUCFS v2.1 volume verifier.
//! This implementation is separate from the preserved historical fsck candidate.

use std::collections::{HashMap, HashSet};
use std::fs::OpenOptions;
use std::io;
use std::path::Path;

use memmap2::{Mmap, MmapMut};

use crate::btree::{read_all_rag_edges_from_btree, read_all_stalks_from_btree};
use crate::compression::decompress_slab;
use crate::layout::{
    RagEdgeV2, StalkRecordV2, SuperblockV2, BLOCK_SIZE, EDGE_ACTIVE, EDGE_CROSS_DIR,
    EDGE_HARMONIC_LOCK, FLAG_QUARANTINE_ALERT, MAGIC_V2, STALK_ACTIVE,
    STALK_APERTURE_STAGED, STALK_DIRECTORY, STALK_INVARIANT_LOCKED, STALK_QUARANTINED,
};

const FIRST_FRESH_BLOCK: u64 = 6;

pub struct FsckOptions<'a> {
    pub target: &'a Path,
    pub repair: bool,
    pub verbose: bool,
}

#[derive(Default)]
struct Report {
    errors: Vec<String>,
    warnings: Vec<String>,
    active_records: usize,
    quarantined_records: usize,
    valid_edges: usize,
    invalid_edges: usize,
    btree_pages: usize,
}

struct SuperblockChoice {
    selected: SuperblockV2,
    repair_primary: bool,
    repair_backup: bool,
    warnings: Vec<String>,
}

fn tree_page_block(block: u64, total_blocks: u64) -> bool {
    block >= 2
        && block != 5
        && block < total_blocks.saturating_sub(1)
}

fn validate_superblock(sb: &SuperblockV2, total_blocks: u64) -> Result<(), String> {
    if sb.magic != MAGIC_V2 || !sb.verify_mac() {
        return Err("Superblock magic or BLAKE3 digest is invalid".into());
    }
    if sb.block_size as usize != BLOCK_SIZE || sb.total_blocks != total_blocks {
        return Err("Superblock block geometry disagrees with the image".into());
    }
    if !tree_page_block(sb.active_ledger_root, total_blocks)
        || !tree_page_block(sb.quarantine_root, total_blocks)
        || !tree_page_block(sb.rag_index_root, total_blocks)
    {
        return Err("Superblock contains an invalid B+ tree root block".into());
    }
    if sb.active_ledger_root == sb.quarantine_root
        || sb.active_ledger_root == sb.rag_index_root
        || sb.quarantine_root == sb.rag_index_root
    {
        return Err("Superblock B+ tree roots are not distinct".into());
    }
    if sb.free_space_root < FIRST_FRESH_BLOCK || sb.free_space_root > total_blocks - 1 {
        return Err("Superblock free-space high-water mark is out of bounds".into());
    }

    let bounded = [
        ("drift_gate_max", sb.drift_gate_max),
        ("aperture_c_open", sb.aperture_c_open),
        ("aperture_c_hold", sb.aperture_c_hold),
        ("global_coherence", sb.global_coherence),
    ];
    for (name, value) in bounded {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return Err(format!("Superblock {name} is non-finite or outside [0, 1]"));
        }
    }
    if sb.aperture_c_hold > sb.aperture_c_open
        || !sb.k_compat.is_finite()
        || sb.k_compat <= 0.0
        || !sb.lambda_cost.is_finite()
        || !(0.0..=1.0).contains(&sb.lambda_cost)
        || !sb.bekenstein_horizon.is_finite()
        || sb.bekenstein_horizon < 0.0
    {
        return Err("Superblock contains invalid policy or horizon parameters".into());
    }
    Ok(())
}

fn read_superblock(image: &[u8], block: u64, total_blocks: u64) -> Result<SuperblockV2, String> {
    let offset = usize::try_from(block)
        .ok()
        .and_then(|value| value.checked_mul(BLOCK_SIZE))
        .ok_or_else(|| "Superblock offset overflow".to_string())?;
    let end = offset.checked_add(BLOCK_SIZE)
        .ok_or_else(|| "Superblock range overflow".to_string())?;
    if end > image.len() {
        return Err("Superblock lies outside the image".into());
    }
    let sb: SuperblockV2 = bytemuck::pod_read_unaligned(&image[offset..end]);
    validate_superblock(&sb, total_blocks)?;
    Ok(sb)
}

fn choose_superblock(image: &[u8]) -> Result<SuperblockChoice, String> {
    if image.len() < BLOCK_SIZE * 16 || image.len() % BLOCK_SIZE != 0 {
        return Err("Image must contain at least 16 whole 4096-byte blocks".into());
    }
    let total_blocks = (image.len() / BLOCK_SIZE) as u64;
    let backup_block = total_blocks - 1;
    let primary = read_superblock(image, 1, total_blocks);
    let backup = read_superblock(image, backup_block, total_blocks);

    match (primary, backup) {
        (Ok(primary), Ok(backup)) => {
            if primary.volume_uuid != backup.volume_uuid {
                return Err("Primary and backup superblocks identify different volumes".into());
            }
            if primary.generation_epoch == backup.generation_epoch {
                if primary.superblock_blake3 != backup.superblock_blake3 {
                    return Err("Primary and backup superblocks diverge at the same generation".into());
                }
                Ok(SuperblockChoice {
                    selected: primary,
                    repair_primary: false,
                    repair_backup: false,
                    warnings: Vec::new(),
                })
            } else {
                let (newer, older, repair_primary) =
                    if primary.generation_epoch > backup.generation_epoch {
                        (&primary, &backup, false)
                    } else {
                        (&backup, &primary, true)
                    };
                if newer.prev_sb_blake3 != older.superblock_blake3 {
                    return Err("Superblock generation chain is inconsistent".into());
                }
                Ok(SuperblockChoice {
                    selected: *newer,
                    repair_primary,
                    repair_backup: !repair_primary,
                    warnings: vec!["Superblock replicas have different valid generations".into()],
                })
            }
        }
        (Ok(primary), Err(_)) => Ok(SuperblockChoice {
            selected: primary,
            repair_primary: false,
            repair_backup: true,
            warnings: vec!["Backup superblock is invalid; primary copy is usable".into()],
        }),
        (Err(_), Ok(backup)) => Ok(SuperblockChoice {
            selected: backup,
            repair_primary: true,
            repair_backup: false,
            warnings: vec!["Primary superblock is invalid; backup copy is usable".into()],
        }),
        (Err(primary_error), Err(backup_error)) => Err(format!(
            "Both superblocks are invalid (primary: {}; backup: {})",
            primary_error, backup_error
        )),
    }
}

pub(crate) fn selected_superblock(image: &[u8]) -> Result<SuperblockV2, String> {
    Ok(choose_superblock(image)?.selected)
}

fn rune_resonance(a: &[i8; 32], b: &[i8; 32]) -> (f32, u16) {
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
    ((dot as f32) / denominator, shared)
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

fn rag_edge_modifier_flags_valid(
    edge: &RagEdgeV2,
    source: &StalkRecordV2,
    destination: &StalkRecordV2,
) -> bool {
    if (source.stalk_flags & STALK_DIRECTORY) != 0
        || (destination.stalk_flags & STALK_DIRECTORY) != 0
    {
        return false;
    }
    let (Ok(source_uri), Ok(destination_uri)) = (record_uri(source), record_uri(destination)) else {
        return false;
    };
    let source_dir = source_uri.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
    let destination_dir = destination_uri
        .rsplit_once('/')
        .map(|(dir, _)| dir)
        .unwrap_or("");

    let mut expected = 0;
    if edge.resonance_weight >= 0.90 {
        expected |= EDGE_HARMONIC_LOCK;
    }
    if source_dir != destination_dir {
        expected |= EDGE_CROSS_DIR;
    }
    (edge.edge_flags & (EDGE_HARMONIC_LOCK | EDGE_CROSS_DIR)) == expected
}

fn audit_stalk(
    image: &[u8],
    total_blocks: u64,
    sb: &SuperblockV2,
    record: &StalkRecordV2,
    in_quarantine: bool,
    tree_pages: &HashSet<u64>,
    report: &mut Report,
) {
    let uri = match record_uri(record) {
        Ok(uri) => uri,
        Err(error) => {
            report.errors.push(error);
            return;
        }
    };

    if !record.verify_mac() {
        report.errors.push(format!("Stalk {} ({uri}) failed its record digest", record.stalk_id));
    }
    let expected_coherence = record.score_o * record.score_e * record.score_h * record.score_x;
    if !expected_coherence.is_finite() || (expected_coherence - record.score_c).abs() > 1e-4 {
        report.errors.push(format!("Stalk {} ({uri}) has coherence-product drift", record.stalk_id));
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
        || scores.iter().any(|value| !(0.0..=1.0).contains(value))
    {
        report.errors.push(format!(
            "Stalk {} ({uri}) contains invalid or non-finite scores",
            record.stalk_id
        ));
    }
    if record.rune_stalk_32.iter().any(|rune| !(-1..=1).contains(rune)) {
        report.errors.push(format!("Stalk {} ({uri}) has out-of-range runes", record.stalk_id));
    }

    let known_stalk_flags = STALK_ACTIVE
        | STALK_INVARIANT_LOCKED
        | STALK_QUARANTINED
        | STALK_APERTURE_STAGED
        | STALK_DIRECTORY;
    if record.stalk_flags & !known_stalk_flags != 0 {
        report.errors.push(format!(
            "Stalk {} ({uri}) contains unsupported flag bits",
            record.stalk_id
        ));
    }
    let quarantine_flag = (record.stalk_flags & STALK_QUARANTINED) != 0;
    if in_quarantine != quarantine_flag {
        report.errors.push(format!("Stalk {} ({uri}) is in the wrong quarantine tree/flag state", record.stalk_id));
    }
    if (record.stalk_flags & STALK_ACTIVE) == 0 {
        report.errors.push(format!("Stalk {} ({uri}) is missing the active-state flag", record.stalk_id));
    }
    let margin = record.score_c * sb.k_compat - sb.lambda_cost;
    if !in_quarantine && (record.drift_d > sb.drift_gate_max || margin <= 0.0) {
        report.errors.push(format!("Active stalk {} ({uri}) violates drift or persistence gate", record.stalk_id));
    }

    if record.overflow_extent_blk != 0 {
        report.errors.push(format!("Stalk {} ({uri}) references an unsupported overflow extent", record.stalk_id));
        return;
    }

    if (record.stalk_flags & STALK_DIRECTORY) != 0 {
        if record.byte_length != 0
            || record.primary_extent.physical_block != 0
            || record.primary_extent.block_count != 0
        {
            report.errors.push(format!("Directory stalk {} ({uri}) has a data extent", record.stalk_id));
        }
        return;
    }

    let extent = record.primary_extent;
    if extent.block_count == 0 {
        report.errors.push(format!("File stalk {} ({uri}) has a zero-length extent allocation", record.stalk_id));
        return;
    }
    let genesis_extent = record.stalk_id == 1
        && extent.physical_block == 5
        && extent.block_count == 1
        && extent.codec == crate::layout::CODEC_NONE;
    if !genesis_extent && extent.physical_block < FIRST_FRESH_BLOCK {
        report.errors.push(format!("File stalk {} ({uri}) overlaps reserved volume blocks", record.stalk_id));
        return;
    }
    if record.stalk_id == 1 && !genesis_extent {
        report.errors.push("Genesis stalk does not reference its reserved payload block".into());
        return;
    }

    let end_block = match extent.physical_block.checked_add(extent.block_count as u64) {
        Some(end) if end <= total_blocks - 1 => end,
        _ => {
            report.errors.push(format!("File stalk {} ({uri}) extent overflows or reaches backup superblock", record.stalk_id));
            return;
        }
    };
    for block in extent.physical_block..end_block {
        if tree_pages.contains(&block) {
            report.errors.push(format!("File stalk {} ({uri}) overlaps B+ tree page block {}", record.stalk_id, block));
            return;
        }
    }

    let byte_length = match usize::try_from(record.byte_length) {
        Ok(length) => length,
        Err(_) => {
            report.errors.push(format!("File stalk {} ({uri}) byte length exceeds address space", record.stalk_id));
            return;
        }
    };
    let start = match usize::try_from(extent.physical_block)
        .ok().and_then(|block| block.checked_mul(BLOCK_SIZE))
    {
        Some(start) => start,
        None => {
            report.errors.push(format!("File stalk {} ({uri}) extent offset overflows", record.stalk_id));
            return;
        }
    };
    let stored_len = match usize::try_from(extent.block_count)
        .ok().and_then(|count| count.checked_mul(BLOCK_SIZE))
    {
        Some(length) => length,
        None => {
            report.errors.push(format!("File stalk {} ({uri}) extent length overflows", record.stalk_id));
            return;
        }
    };
    let end = match start.checked_add(stored_len) {
        Some(end) if end <= image.len() => end,
        _ => {
            report.errors.push(format!("File stalk {} ({uri}) extent lies outside image", record.stalk_id));
            return;
        }
    };

    match decompress_slab(&image[start..end], extent.codec, byte_length) {
        Ok(payload) => {
            if *blake3::hash(&payload).as_bytes() != record.payload_blake3 {
                report.errors.push(format!("File stalk {} ({uri}) payload digest mismatch", record.stalk_id));
            }
        }
        Err(error) => report.errors.push(format!("File stalk {} ({uri}) decode failed: {error}", record.stalk_id)),
    }
}


fn audit_extent_overlaps(records: &[&StalkRecordV2], report: &mut Report) {
    let mut extents = Vec::new();
    for record in records {
        if (record.stalk_flags & STALK_DIRECTORY) != 0
            || record.overflow_extent_blk != 0
            || record.primary_extent.block_count == 0
        {
            continue;
        }
        let start = record.primary_extent.physical_block;
        let Some(end) = start.checked_add(record.primary_extent.block_count as u64) else {
            continue;
        };
        extents.push((start, end, record.stalk_id));
    }

    extents.sort_unstable_by_key(|(start, end, id)| (*start, *end, *id));
    let mut furthest: Option<(u64, u64)> = None;
    for (start, end, stalk_id) in extents {
        if let Some((furthest_end, previous_id)) = furthest {
            if start < furthest_end {
                report.errors.push(format!(
                    "Stalk {} shares payload extent blocks with stalk {}",
                    stalk_id, previous_id
                ));
            }
            if end > furthest_end {
                furthest = Some((end, stalk_id));
            }
        } else {
            furthest = Some((end, stalk_id));
        }
    }
}

fn active_edge_endpoints<'a>(
    edge: &RagEdgeV2,
    active_records: &HashMap<u64, &'a StalkRecordV2>,
) -> Option<(&'a StalkRecordV2, &'a StalkRecordV2)> {
    Some((
        *active_records.get(&edge.src_stalk_id)?,
        *active_records.get(&edge.dst_stalk_id)?,
    ))
}

fn inspect_image(image: &[u8], verbose: bool) -> Result<Report, String> {
    let choice = choose_superblock(image)?;
    let sb = choice.selected;
    let total_blocks = (image.len() / BLOCK_SIZE) as u64;
    let mut report = Report::default();
    report.warnings = choice.warnings;

    let (active, active_pages, active_root_digest) =
        read_all_stalks_from_btree(image, sb.active_ledger_root, total_blocks)?;
    report.btree_pages += active_pages.len();
    if active_root_digest != sb.merkle_root_blake3 {
        report.errors.push("Active B+ tree root digest disagrees with superblock".into());
    }

    let (quarantine, quarantine_pages, _) =
        read_all_stalks_from_btree(image, sb.quarantine_root, total_blocks)?;
    report.btree_pages += quarantine_pages.len();

    let (edges, rag_pages) =
        read_all_rag_edges_from_btree(image, sb.rag_index_root, total_blocks)?;
    report.btree_pages += rag_pages.len();

    let mut tree_pages: HashSet<u64> = active_pages.into_iter().collect();
    tree_pages.extend(quarantine_pages);
    tree_pages.extend(rag_pages);

    let all_records: Vec<&StalkRecordV2> = active.iter().chain(quarantine.iter()).collect();
    audit_extent_overlaps(&all_records, &mut report);

    let mut stalk_index = HashMap::new();
    let mut active_stalk_index = HashMap::new();
    for record in &active {
        report.active_records += 1;
        if stalk_index.insert(record.stalk_id, record).is_some() {
            report.errors.push(format!("Duplicate stalk ID {} across active records", record.stalk_id));
        }
        active_stalk_index.insert(record.stalk_id, record);
        audit_stalk(image, total_blocks, &sb, record, false, &tree_pages, &mut report);
    }
    for record in &quarantine {
        report.quarantined_records += 1;
        if stalk_index.insert(record.stalk_id, record).is_some() {
            report.errors.push(format!("Duplicate stalk ID {} across active/quarantine trees", record.stalk_id));
        }
        audit_stalk(image, total_blocks, &sb, record, true, &tree_pages, &mut report);
    }

    if report.quarantined_records as u32 != sb.quarantined_count {
        report.warnings.push(format!(
            "Superblock quarantined_count={} but quarantine tree contains {} records",
            sb.quarantined_count, report.quarantined_records
        ));
    }
    let alert_set = (sb.state_flags & FLAG_QUARANTINE_ALERT) != 0;
    if alert_set != (report.quarantined_records > 0) {
        report.warnings.push("Superblock quarantine-alert flag disagrees with quarantine-tree contents".into());
    }

    let mut seen_pairs = HashSet::new();
    let known_edge_flags = EDGE_ACTIVE | EDGE_HARMONIC_LOCK | EDGE_CROSS_DIR;
    for edge in &edges {
        if (edge.edge_flags & !known_edge_flags) != 0 {
            report.invalid_edges += 1;
            report.errors.push(format!(
                "RAG edge {} contains unsupported flag bits",
                edge.edge_id
            ));
            continue;
        }
        if (edge.edge_flags & EDGE_ACTIVE) == 0 {
            continue;
        }
        let mut valid = true;
        valid &= edge.src_stalk_id != edge.dst_stalk_id;
        let pair = (edge.src_stalk_id.min(edge.dst_stalk_id), edge.src_stalk_id.max(edge.dst_stalk_id));
        valid &= seen_pairs.insert(pair);

        match active_edge_endpoints(edge, &active_stalk_index) {
            Some((source, destination)) => {
                let (rho, shared) = rune_resonance(&source.rune_stalk_32, &destination.rune_stalk_32);
                valid &= (rho - edge.resonance_weight).abs() <= 1e-3;
                valid &= shared == edge.shared_runes;
                valid &= rag_edge_modifier_flags_valid(edge, source, destination);
                let phase = (source.score_c - destination.score_c).abs();
                valid &= (phase - edge.phase_delta).abs() <= 1e-3;
            }
            _ => valid = false,
        }

        if valid {
            report.valid_edges += 1;
        } else {
            report.invalid_edges += 1;
            report.errors.push(format!("RAG edge {} failed endpoint or resonance verification", edge.edge_id));
        }
    }

    if verbose {
        println!(
            "CUCFS fsck: {} active, {} quarantined, {} RAG edges, {} B+ tree pages",
            report.active_records, report.quarantined_records, report.valid_edges, report.btree_pages
        );
    }
    Ok(report)
}

pub fn verify_volume(opts: &FsckOptions<'_>) -> io::Result<bool> {
    let metadata = std::fs::symlink_metadata(opts.target)?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "fsck target must be a regular non-symlink file"));
    }
    if metadata.len() < (BLOCK_SIZE * 16) as u64 || metadata.len() % BLOCK_SIZE as u64 != 0 {
        eprintln!("[FAIL] Image size is not a valid CUCFS block geometry");
        return Ok(false);
    }

    if opts.repair {
        let file = OpenOptions::new().read(true).write(true).open(opts.target)?;
        // SAFETY: the file is held open and no other writer is coordinated here;
        // callers must ensure exclusive access while repair is requested.
        let mut mmap = unsafe { MmapMut::map_mut(&file)? };
        let choice = match choose_superblock(&mmap) {
            Ok(choice) => choice,
            Err(error) => {
                eprintln!("[FATAL] {error}");
                return Ok(false);
            }
        };
        let backup_block = (mmap.len() / BLOCK_SIZE - 1) as u64;
        if choice.repair_primary {
            let start = BLOCK_SIZE;
            mmap[start..start + BLOCK_SIZE].copy_from_slice(bytemuck::bytes_of(&choice.selected));
        }
        if choice.repair_backup {
            let start = backup_block as usize * BLOCK_SIZE;
            mmap[start..start + BLOCK_SIZE].copy_from_slice(bytemuck::bytes_of(&choice.selected));
        }
        if choice.repair_primary || choice.repair_backup {
            mmap.flush()?;
            file.sync_all()?;
            println!("[REPAIR] Reconciled superblock replicas from the valid generation");
        }

        match inspect_image(&mmap, opts.verbose) {
            Ok(report) => {
                for warning in &report.warnings { println!("[WARN] {warning}"); }
                for error in &report.errors { eprintln!("[FAIL] {error}"); }
                let valid = report.errors.is_empty();
                println!("[RESULT] fsck {}", if valid { "PASSED" } else { "FAILED" });
                Ok(valid)
            }
            Err(error) => {
                eprintln!("[FATAL] {error}");
                Ok(false)
            }
        }
    } else {
        let file = OpenOptions::new().read(true).open(opts.target)?;
        // SAFETY: the file is held open and the mapping is read-only.
        let mmap = unsafe { Mmap::map(&file)? };
        match inspect_image(&mmap, opts.verbose) {
            Ok(report) => {
                for warning in &report.warnings { println!("[WARN] {warning}"); }
                for error in &report.errors { eprintln!("[FAIL] {error}"); }
                let valid = report.errors.is_empty();
                println!("[RESULT] fsck {}", if valid { "PASSED" } else { "FAILED" });
                Ok(valid)
            }
            Err(error) => {
                eprintln!("[FATAL] {error}");
                Ok(false)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;
    use crate::mkfs::{format_volume, MkfsOptions};
    use std::io::{Seek, SeekFrom, Write};

    fn temp_target() -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "cucfs-fsck-{}.img",
            uuid::Uuid::new_v4().simple()
        ))
    }

    fn make_volume(target: &Path) {
        let opts = MkfsOptions {
            target,
            size_bytes: Some(32 * BLOCK_SIZE as u64),
            label: "FSCK_TEST",
            drift_gate_max: 0.15,
            aperture_c_open: 0.85,
            aperture_c_hold: 0.70,
            k_compat: 1.0,
            lambda_cost: 0.1,
            overwrite_existing: false,
        };
        format_volume(&opts).unwrap();
    }

    #[test]
    fn formatted_genesis_volume_passes_read_only_fsck() {
        let target = temp_target();
        make_volume(&target);
        let opts = FsckOptions { target: &target, repair: false, verbose: false };
        assert!(verify_volume(&opts).unwrap());
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn corrupted_genesis_payload_fails_fsck() {
        let target = temp_target();
        make_volume(&target);
        let mut file = OpenOptions::new().read(true).write(true).open(&target).unwrap();
        file.seek(SeekFrom::Start(5 * BLOCK_SIZE as u64)).unwrap();
        file.write_all(b"X").unwrap();
        file.sync_all().unwrap();
        let opts = FsckOptions { target: &target, repair: false, verbose: false };
        assert!(!verify_volume(&opts).unwrap());
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn invalid_primary_superblock_is_repaired_from_backup() {
        let target = temp_target();
        make_volume(&target);
        let mut file = OpenOptions::new().read(true).write(true).open(&target).unwrap();
        file.seek(SeekFrom::Start(BLOCK_SIZE as u64 + 100)).unwrap();
        file.write_all(b"X").unwrap();
        file.sync_all().unwrap();

        let opts = FsckOptions { target: &target, repair: true, verbose: false };
        assert!(verify_volume(&opts).unwrap());

        let image = std::fs::read(&target).unwrap();
        let primary = &image[BLOCK_SIZE..2 * BLOCK_SIZE];
        let backup_start = image.len() - BLOCK_SIZE;
        let backup = &image[backup_start..];
        assert_eq!(primary, backup);
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn rejects_non_block_aligned_image() {
        let target = temp_target();
        std::fs::write(&target, vec![0u8; 16 * BLOCK_SIZE + 1]).unwrap();
        let opts = FsckOptions { target: &target, repair: false, verbose: false };
        assert!(!verify_volume(&opts).unwrap());
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn read_only_fsck_does_not_modify_a_volume_with_a_corrupt_primary() {
        let target = temp_target();
        make_volume(&target);
        let mut file = OpenOptions::new().read(true).write(true).open(&target).unwrap();
        file.seek(SeekFrom::Start(BLOCK_SIZE as u64 + 100)).unwrap();
        file.write_all(b"X").unwrap();
        file.sync_all().unwrap();
        drop(file);

        let before = std::fs::read(&target).unwrap();
        let opts = FsckOptions { target: &target, repair: false, verbose: false };
        assert!(verify_volume(&opts).unwrap());
        let after = std::fs::read(&target).unwrap();

        assert_eq!(after, before, "read-only fsck must not change any image byte");
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn invalid_backup_superblock_is_repaired_from_primary() {
        let target = temp_target();
        make_volume(&target);
        let length = std::fs::metadata(&target).unwrap().len();
        let mut file = OpenOptions::new().read(true).write(true).open(&target).unwrap();
        file.seek(SeekFrom::Start(length - BLOCK_SIZE as u64 + 100)).unwrap();
        file.write_all(b"X").unwrap();
        file.sync_all().unwrap();
        drop(file);

        let opts = FsckOptions { target: &target, repair: true, verbose: false };
        assert!(verify_volume(&opts).unwrap());

        let image = std::fs::read(&target).unwrap();
        let primary = &image[BLOCK_SIZE..2 * BLOCK_SIZE];
        let backup_start = image.len() - BLOCK_SIZE;
        let backup = &image[backup_start..];
        assert_eq!(primary, backup);
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn repair_fails_closed_when_both_superblocks_are_invalid() {
        let target = temp_target();
        make_volume(&target);
        let length = std::fs::metadata(&target).unwrap().len();
        let mut file = OpenOptions::new().read(true).write(true).open(&target).unwrap();
        file.seek(SeekFrom::Start(BLOCK_SIZE as u64 + 100)).unwrap();
        file.write_all(b"P").unwrap();
        file.seek(SeekFrom::Start(length - BLOCK_SIZE as u64 + 100)).unwrap();
        file.write_all(b"B").unwrap();
        file.sync_all().unwrap();
        drop(file);

        let before = std::fs::read(&target).unwrap();
        let opts = FsckOptions { target: &target, repair: true, verbose: false };
        assert!(!verify_volume(&opts).unwrap());
        let after = std::fs::read(&target).unwrap();

        assert_eq!(after, before, "fsck must not modify a volume when neither superblock is valid");
        std::fs::remove_file(target).unwrap();
    }


    #[test]
    fn corruption_in_each_btree_root_fails_read_only_fsck_without_mutation() {
        let target = temp_target();
        make_volume(&target);
        let original = std::fs::read(&target).unwrap();
        let superblock = selected_superblock(&original).unwrap();
        let roots = [
            superblock.active_ledger_root,
            superblock.quarantine_root,
            superblock.rag_index_root,
        ];

        for root in roots {
            let mut damaged = original.clone();
            let offset = usize::try_from(root).unwrap() * BLOCK_SIZE + 100;
            damaged[offset] ^= 0xFF;
            std::fs::write(&target, &damaged).unwrap();

            let before = std::fs::read(&target).unwrap();
            let opts = FsckOptions { target: &target, repair: false, verbose: false };
            assert!(
                !verify_volume(&opts).unwrap(),
                "fsck must reject corruption in B+ tree root block {root}"
            );
            let after = std::fs::read(&target).unwrap();
            assert_eq!(
                after, before,
                "read-only fsck must not modify a volume with a corrupt B+ tree root"
            );
        }

        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn repair_mode_does_not_rewrite_a_volume_with_btree_corruption() {
        let target = temp_target();
        make_volume(&target);
        let original = std::fs::read(&target).unwrap();
        let superblock = selected_superblock(&original).unwrap();
        let root = superblock.active_ledger_root;
        let mut damaged = original;
        let offset = usize::try_from(root).unwrap() * BLOCK_SIZE + 100;
        damaged[offset] ^= 0xFF;
        std::fs::write(&target, &damaged).unwrap();

        let before = std::fs::read(&target).unwrap();
        let opts = FsckOptions { target: &target, repair: true, verbose: false };
        assert!(!verify_volume(&opts).unwrap());
        let after = std::fs::read(&target).unwrap();

        assert_eq!(
            after, before,
            "repair mode must not rewrite tree pages or payloads when only superblock repair is supported"
        );
        std::fs::remove_file(target).unwrap();
    }


    #[test]
    fn record_metadata_corruption_fails_read_only_fsck_without_mutation() {
        let target = temp_target();
        make_volume(&target);
        let mut damaged = std::fs::read(&target).unwrap();

        // Genesis active-tree leaf: header (64 bytes), then the first 256-byte record.
        let page_start = 2 * BLOCK_SIZE;
        let record_start = page_start + 64;
        // score_o is at byte 76 in StalkRecordV2. Re-sign the record so the
        // semantic finite-number checks, not merely its record digest, reject it.
        damaged[record_start + 76..record_start + 80]
            .copy_from_slice(&f32::NAN.to_ne_bytes());
        let record_digest = blake3::hash(&damaged[record_start..record_start + 224]);
        damaged[record_start + 224..record_start + 256]
            .copy_from_slice(record_digest.as_bytes());

        // Re-sign the B+ tree page and both superblocks so the test isolates
        // record-level validation beneath valid outer integrity checks.
        let page_digest = blake3::hash(&damaged[page_start..page_start + 0xFE0]);
        damaged[page_start + 0xFE0..page_start + BLOCK_SIZE]
            .copy_from_slice(page_digest.as_bytes());

        let mut primary: SuperblockV2 =
            bytemuck::pod_read_unaligned(&damaged[BLOCK_SIZE..2 * BLOCK_SIZE]);
        primary.merkle_root_blake3 = *page_digest.as_bytes();
        primary.superblock_blake3 = primary.compute_mac();
        damaged[BLOCK_SIZE..2 * BLOCK_SIZE]
            .copy_from_slice(bytemuck::bytes_of(&primary));
        let backup_start = damaged.len() - BLOCK_SIZE;
        damaged[backup_start..]
            .copy_from_slice(bytemuck::bytes_of(&primary));
        std::fs::write(&target, &damaged).unwrap();

        let before = std::fs::read(&target).unwrap();
        let opts = FsckOptions { target: &target, repair: false, verbose: false };
        assert!(!verify_volume(&opts).unwrap());
        let after = std::fs::read(&target).unwrap();
        assert_eq!(after, before, "read-only fsck must not modify a volume with invalid record metadata");
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn payload_digest_mismatch_fails_read_only_fsck_without_mutation() {
        let target = temp_target();
        make_volume(&target);
        let mut file = OpenOptions::new().read(true).write(true).open(&target).unwrap();
        file.seek(SeekFrom::Start(5 * BLOCK_SIZE as u64)).unwrap();
        file.write_all(b"X").unwrap();
        file.sync_all().unwrap();
        drop(file);

        let before = std::fs::read(&target).unwrap();
        let opts = FsckOptions { target: &target, repair: false, verbose: false };
        assert!(!verify_volume(&opts).unwrap());
        let after = std::fs::read(&target).unwrap();
        assert_eq!(after, before, "read-only fsck must not modify a volume with a payload digest mismatch");
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn overlapping_payload_extents_fail_read_only_fsck_without_mutation() {
        let target = temp_target();
        make_volume(&target);
        let mut damaged = std::fs::read(&target).unwrap();

        // Preserve the genesis record on reserved block 5. Add two otherwise
        // valid records that both claim the same ordinary payload block 6.
        let page_start = 2 * BLOCK_SIZE;
        let records_start = page_start + 64;
        let mut first: StalkRecordV2 =
            bytemuck::pod_read_unaligned(&damaged[records_start..records_start + 256]);
        let genesis_payload = damaged[5 * BLOCK_SIZE..6 * BLOCK_SIZE].to_vec();
        damaged[6 * BLOCK_SIZE..7 * BLOCK_SIZE]
            .copy_from_slice(&genesis_payload);

        let mut second = first;
        second.stalk_id = 2;
        second.primary_extent.physical_block = 6;
        second.name_or_uri = [0; 56];
        second.name_or_uri[..10].copy_from_slice(b"/overlap-a");
        second.record_blake3 = second.compute_mac();

        let mut third = first;
        third.stalk_id = 3;
        third.primary_extent.physical_block = 6;
        third.name_or_uri = [0; 56];
        third.name_or_uri[..10].copy_from_slice(b"/overlap-b");
        third.record_blake3 = third.compute_mac();

        first.record_blake3 = first.compute_mac();
        damaged[records_start + 256..records_start + 512]
            .copy_from_slice(bytemuck::bytes_of(&second));
        damaged[records_start + 512..records_start + 768]
            .copy_from_slice(bytemuck::bytes_of(&third));
        // Leaf item_count is the u16 at header byte offset 6.
        damaged[page_start + 6..page_start + 8]
            .copy_from_slice(&3u16.to_ne_bytes());

        let page_digest = blake3::hash(&damaged[page_start..page_start + 0xFE0]);
        damaged[page_start + 0xFE0..page_start + BLOCK_SIZE]
            .copy_from_slice(page_digest.as_bytes());
        let mut primary: SuperblockV2 =
            bytemuck::pod_read_unaligned(&damaged[BLOCK_SIZE..2 * BLOCK_SIZE]);
        primary.merkle_root_blake3 = *page_digest.as_bytes();
        primary.superblock_blake3 = primary.compute_mac();
        damaged[BLOCK_SIZE..2 * BLOCK_SIZE]
            .copy_from_slice(bytemuck::bytes_of(&primary));
        let backup_start = damaged.len() - BLOCK_SIZE;
        damaged[backup_start..].copy_from_slice(bytemuck::bytes_of(&primary));
        std::fs::write(&target, &damaged).unwrap();

        let before = std::fs::read(&target).unwrap();
        let opts = FsckOptions { target: &target, repair: false, verbose: false };
        assert!(!verify_volume(&opts).unwrap());
        let after = std::fs::read(&target).unwrap();
        assert_eq!(
            after, before,
            "read-only fsck must not modify a volume with overlapping payload extents"
        );
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn extent_boundaries_reject_reserved_and_tree_blocks_but_allow_adjacent_data() {
        let target = temp_target();
        make_volume(&target);
        let mut image = std::fs::read(&target).unwrap();
        let sb = selected_superblock(&image).unwrap();

        // Give a non-genesis file a valid payload in the first allocatable block.
        let payload = image[5 * BLOCK_SIZE..6 * BLOCK_SIZE].to_vec();
        image[6 * BLOCK_SIZE..7 * BLOCK_SIZE].copy_from_slice(&payload);
        let record_start = 2 * BLOCK_SIZE + 64;
        let mut record: StalkRecordV2 =
            bytemuck::pod_read_unaligned(&image[record_start..record_start + 256]);
        record.stalk_id = 2;
        record.primary_extent.physical_block = 6;
        record.name_or_uri = [0; 56];
        record.name_or_uri[..9].copy_from_slice(b"/boundary");
        record.record_blake3 = record.compute_mac();

        // Block 5 is reserved for genesis and cannot be claimed by another file.
        let mut reserved_record = record;
        reserved_record.primary_extent.physical_block = 5;
        reserved_record.record_blake3 = reserved_record.compute_mac();
        let mut reserved_report = Report::default();
        audit_stalk(
            &image,
            32,
            &sb,
            &reserved_record,
            false,
            &HashSet::new(),
            &mut reserved_report,
        );
        assert!(
            reserved_report.errors.iter().any(|error| error.contains("reserved volume blocks")),
            "a non-genesis record must not claim the reserved genesis block"
        );

        // A physically allocatable block is still unavailable when occupied by a B+ tree page.
        let mut tree_report = Report::default();
        audit_stalk(
            &image,
            32,
            &sb,
            &record,
            false,
            &HashSet::from([6u64]),
            &mut tree_report,
        );
        assert!(
            tree_report.errors.iter().any(|error| error.contains("overlaps B+ tree page block 6")),
            "a payload extent must not claim a B+ tree page"
        );

        // Half-open extent [6, 7) ends exactly where the next metadata page begins.
        // Adjacency is valid; only an actual shared block is an overlap.
        let mut adjacent_report = Report::default();
        audit_stalk(
            &image,
            32,
            &sb,
            &record,
            false,
            &HashSet::from([7u64]),
            &mut adjacent_report,
        );
        assert!(
            adjacent_report.errors.is_empty(),
            "an extent ending immediately before a metadata page must remain valid: {:?}",
            adjacent_report.errors
        );

        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn non_finite_and_out_of_range_record_scores_fail_read_only_fsck_without_mutation() {
        let target = temp_target();
        make_volume(&target);
        let original = std::fs::read(&target).unwrap();

        // score_c and drift_d are especially important: NaN comparisons can
        // otherwise evaluate false and bypass the coherence or drift gates.
        for (field_offset, value) in [
            (92usize, f32::NAN), // score_c
            (96usize, f32::NAN), // drift_d
            (92usize, 1.5f32),   // score_c outside [0, 1]
        ] {
            let mut damaged = original.clone();
            let page_start = 2 * BLOCK_SIZE;
            let record_start = page_start + 64;
            damaged[record_start + field_offset..record_start + field_offset + 4]
                .copy_from_slice(&value.to_ne_bytes());

            let record_digest = blake3::hash(&damaged[record_start..record_start + 224]);
            damaged[record_start + 224..record_start + 256]
                .copy_from_slice(record_digest.as_bytes());

            let page_digest = blake3::hash(&damaged[page_start..page_start + 0xFE0]);
            damaged[page_start + 0xFE0..page_start + BLOCK_SIZE]
                .copy_from_slice(page_digest.as_bytes());

            let mut primary: SuperblockV2 =
                bytemuck::pod_read_unaligned(&damaged[BLOCK_SIZE..2 * BLOCK_SIZE]);
            primary.merkle_root_blake3 = *page_digest.as_bytes();
            primary.superblock_blake3 = primary.compute_mac();
            damaged[BLOCK_SIZE..2 * BLOCK_SIZE]
                .copy_from_slice(bytemuck::bytes_of(&primary));
            let backup_start = damaged.len() - BLOCK_SIZE;
            damaged[backup_start..]
                .copy_from_slice(bytemuck::bytes_of(&primary));
            std::fs::write(&target, &damaged).unwrap();

            let before = std::fs::read(&target).unwrap();
            let opts = FsckOptions { target: &target, repair: false, verbose: false };
            assert!(
                !verify_volume(&opts).unwrap(),
                "fsck must reject invalid record score at byte offset {field_offset}"
            );
            let after = std::fs::read(&target).unwrap();
            assert_eq!(
                after, before,
                "read-only fsck must not modify a volume with invalid record scores"
            );
        }

        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn unknown_record_flag_bits_fail_read_only_fsck_without_mutation() {
        let target = temp_target();
        make_volume(&target);
        let mut damaged = std::fs::read(&target).unwrap();

        let page_start = 2 * BLOCK_SIZE;
        let record_start = page_start + 64;
        let flags_start = record_start + 64;
        let flags = u16::from_ne_bytes(
            damaged[flags_start..flags_start + 2].try_into().unwrap()
        );
        damaged[flags_start..flags_start + 2]
            .copy_from_slice(&(flags | 0x8000).to_ne_bytes());

        let record_digest = blake3::hash(&damaged[record_start..record_start + 224]);
        damaged[record_start + 224..record_start + 256]
            .copy_from_slice(record_digest.as_bytes());
        let page_digest = blake3::hash(&damaged[page_start..page_start + 0xFE0]);
        damaged[page_start + 0xFE0..page_start + BLOCK_SIZE]
            .copy_from_slice(page_digest.as_bytes());

        let mut primary: SuperblockV2 =
            bytemuck::pod_read_unaligned(&damaged[BLOCK_SIZE..2 * BLOCK_SIZE]);
        primary.merkle_root_blake3 = *page_digest.as_bytes();
        primary.superblock_blake3 = primary.compute_mac();
        damaged[BLOCK_SIZE..2 * BLOCK_SIZE]
            .copy_from_slice(bytemuck::bytes_of(&primary));
        let backup_start = damaged.len() - BLOCK_SIZE;
        damaged[backup_start..].copy_from_slice(bytemuck::bytes_of(&primary));
        std::fs::write(&target, &damaged).unwrap();

        let before = std::fs::read(&target).unwrap();
        let opts = FsckOptions { target: &target, repair: false, verbose: false };
        assert!(!verify_volume(&opts).unwrap());
        let after = std::fs::read(&target).unwrap();
        assert_eq!(
            after, before,
            "read-only fsck must not modify a volume with unsupported record flags"
        );
        std::fs::remove_file(target).unwrap();
    }


    #[test]
    fn unknown_flags_on_inactive_rag_edges_fail_read_only_fsck_without_mutation() {
        let target = temp_target();
        make_volume(&target);
        let mut damaged = std::fs::read(&target).unwrap();
        let sb = selected_superblock(&damaged).unwrap();

        // The formatted test volume has an empty RAG root leaf. Insert one
        // otherwise well-formed inactive edge with a reserved flag bit.
        let page_start = usize::try_from(sb.rag_index_root).unwrap() * BLOCK_SIZE;
        let edge_start = page_start + 64;
        damaged[edge_start..edge_start + 8].copy_from_slice(&1u64.to_ne_bytes());
        damaged[edge_start + 8..edge_start + 16].copy_from_slice(&1u64.to_ne_bytes());
        damaged[edge_start + 16..edge_start + 24].copy_from_slice(&1u64.to_ne_bytes());
        damaged[edge_start + 32..edge_start + 34].copy_from_slice(&0x8000u16.to_ne_bytes());
        let edge_digest = blake3::hash(&damaged[edge_start..edge_start + 48]);
        damaged[edge_start + 48..edge_start + 64]
            .copy_from_slice(&edge_digest.as_bytes()[..16]);

        // Re-sign the leaf page so fsck reaches semantic edge-flag validation.
        damaged[page_start + 6..page_start + 8].copy_from_slice(&1u16.to_ne_bytes());
        let page_digest = blake3::hash(&damaged[page_start..page_start + 0xFE0]);
        damaged[page_start + 0xFE0..page_start + BLOCK_SIZE]
            .copy_from_slice(page_digest.as_bytes());
        std::fs::write(&target, &damaged).unwrap();

        let before = std::fs::read(&target).unwrap();
        let opts = FsckOptions { target: &target, repair: false, verbose: false };
        assert!(
            !verify_volume(&opts).unwrap(),
            "fsck must reject unsupported flags even when the RAG edge is inactive"
        );
        let after = std::fs::read(&target).unwrap();
        assert_eq!(
            after, before,
            "read-only fsck must not modify a volume with unsupported inactive-edge flags"
        );
        std::fs::remove_file(target).unwrap();
    }


    fn set_test_uri(record: &mut StalkRecordV2, uri: &str) {
        record.name_or_uri = [0; 56];
        record.name_or_uri[..uri.len()].copy_from_slice(uri.as_bytes());
    }

    #[test]
    fn harmonic_lock_flag_matches_ingest_resonance_threshold() {
        let mut source = StalkRecordV2::zeroed();
        let mut destination = StalkRecordV2::zeroed();
        set_test_uri(&mut source, "/docs/source.txt");
        set_test_uri(&mut destination, "/docs/destination.txt");
        let mut edge = RagEdgeV2::zeroed();
        edge.resonance_weight = 0.95;
        edge.edge_flags = EDGE_ACTIVE | EDGE_HARMONIC_LOCK;
        assert!(rag_edge_modifier_flags_valid(&edge, &source, &destination));
        edge.edge_flags = EDGE_ACTIVE;
        assert!(!rag_edge_modifier_flags_valid(&edge, &source, &destination));
    }

    #[test]
    fn cross_directory_flag_matches_uri_parent_directories() {
        let mut source = StalkRecordV2::zeroed();
        let mut destination = StalkRecordV2::zeroed();
        set_test_uri(&mut source, "/docs/source.txt");
        set_test_uri(&mut destination, "/archive/destination.txt");
        let mut edge = RagEdgeV2::zeroed();
        edge.resonance_weight = 0.85;
        edge.edge_flags = EDGE_ACTIVE | EDGE_CROSS_DIR;
        assert!(rag_edge_modifier_flags_valid(&edge, &source, &destination));
        edge.edge_flags = EDGE_ACTIVE;
        assert!(!rag_edge_modifier_flags_valid(&edge, &source, &destination));
    }

    #[test]
    fn active_rag_edges_cannot_reference_directory_records() {
        let mut source = StalkRecordV2::zeroed();
        let mut destination = StalkRecordV2::zeroed();
        set_test_uri(&mut source, "/docs/source.txt");
        set_test_uri(&mut destination, "/docs/folder");
        destination.stalk_flags = STALK_DIRECTORY;
        let mut edge = RagEdgeV2::zeroed();
        edge.resonance_weight = 0.95;
        edge.edge_flags = EDGE_ACTIVE | EDGE_HARMONIC_LOCK;
        assert!(!rag_edge_modifier_flags_valid(&edge, &source, &destination));
    }

    #[test]
    fn active_rag_edges_require_both_endpoints_in_active_tree() {
        let mut source = StalkRecordV2::zeroed();
        source.stalk_id = 10;
        let mut quarantined_destination = StalkRecordV2::zeroed();
        quarantined_destination.stalk_id = 20;
        let mut edge = RagEdgeV2::zeroed();
        edge.edge_id = 1;
        edge.src_stalk_id = 10;
        edge.dst_stalk_id = 20;
        let mut active_records = HashMap::new();
        active_records.insert(source.stalk_id, &source);

        // The destination exists in the quarantine tree, but is deliberately
        // absent from the active-only endpoint index.
        let _quarantine_record = quarantined_destination;
        assert!(active_edge_endpoints(&edge, &active_records).is_none());
    }

}
