//! Newly authored CUCFS v2.1 volume formatter.
//! Creates a complete genesis image in a same-directory temporary file and
//! publishes it by rename. Historical mkfs source remains under recovery/.

use std::fs::{self, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use bytemuck::Zeroable;
use uuid::Uuid;

use crate::btree::{pack_rag_leaf_page, pack_stalk_leaf_page};
use crate::layout::{
    ExtentRun, StalkRecordV2, SuperblockV2, BLOCK_SIZE, CODEC_NONE, FLAG_COHERENT_CLEAN,
    MAGIC_V2, STALK_ACTIVE, STALK_INVARIANT_LOCKED,
};

pub struct MkfsOptions<'a> {
    pub target: &'a Path,
    pub size_bytes: Option<u64>,
    pub label: &'a str,
    pub drift_gate_max: f32,
    pub aperture_c_open: f32,
    pub aperture_c_hold: f32,
    pub k_compat: f32,
    pub lambda_cost: f32,
    pub overwrite_existing: bool,
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn validate_options(opts: &MkfsOptions<'_>) -> io::Result<()> {
    if opts.label.is_empty()
        || opts.label.len() > 15
        || !opts.label.is_ascii()
        || !opts.label.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b' ' | b'_' | b'-' | b'.')
        })
    {
        return Err(invalid_input(
            "Volume label must be 1-15 safe ASCII letters, digits, spaces, '.', '_' or '-'",
        ));
    }

    let bounded = [
        ("drift_gate_max", opts.drift_gate_max),
        ("aperture_c_open", opts.aperture_c_open),
        ("aperture_c_hold", opts.aperture_c_hold),
    ];
    for (name, value) in bounded {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return Err(invalid_input(format!("{name} must be finite and within [0, 1]")));
        }
    }
    if opts.aperture_c_hold > opts.aperture_c_open {
        return Err(invalid_input("aperture_c_hold may not exceed aperture_c_open"));
    }
    if !opts.k_compat.is_finite() || opts.k_compat <= 0.0 {
        return Err(invalid_input("k_compat must be finite and positive"));
    }
    if !opts.lambda_cost.is_finite() || !(0.0..=1.0).contains(&opts.lambda_cost) {
        return Err(invalid_input("lambda_cost must be finite and within [0, 1]"));
    }
    Ok(())
}

fn write_block(file: &mut std::fs::File, block: u64, bytes: &[u8]) -> io::Result<()> {
    let offset = block.checked_mul(BLOCK_SIZE as u64)
        .ok_or_else(|| invalid_input("Volume write offset overflow"))?;
    file.seek(SeekFrom::Start(offset))?;
    file.write_all(bytes)
}

fn build_genesis(
    label: &str,
    volume_uuid: Uuid,
    now_ns: u64,
    free_blocks: u64,
) -> io::Result<(StalkRecordV2, [u8; BLOCK_SIZE], [u8; 32])> {
    let genesis_text = format!(
        "CUCFS_V2_GENESIS|UUID={}|LABEL={}|EPOCH=1|C=1.0000\n",
        volume_uuid, label
    );
    let genesis_bytes = genesis_text.as_bytes();
    if genesis_bytes.len() > BLOCK_SIZE {
        return Err(invalid_input("Genesis metadata exceeds its reserved data block"));
    }

    let mut data_page = [0u8; BLOCK_SIZE];
    data_page[..genesis_bytes.len()].copy_from_slice(genesis_bytes);
    let upright_runes = [1i8; 32];
    let mut uri = [0u8; 56];
    uri[..11].copy_from_slice(b"genesis.cuc");

    let mut record = StalkRecordV2 {
        stalk_id: 1,
        parent_stalk_id: 0,
        created_ns: now_ns,
        modified_ns: now_ns,
        byte_length: genesis_bytes.len() as u64,
        primary_extent: ExtentRun {
            logical_offset: 0,
            physical_block: 5,
            block_count: 1,
            flags: 0x01,
            codec: CODEC_NONE,
        },
        overflow_extent_blk: 0,
        stalk_flags: STALK_ACTIVE | STALK_INVARIANT_LOCKED,
        aperture_state: 10_000,
        score_o: 1.0,
        score_e: 1.0,
        score_h: 1.0,
        score_x: 1.0,
        score_c: 1.0,
        drift_d: 0.0,
        lsh_band_sig: StalkRecordV2::compute_lsh_sig(&upright_runes),
        rune_stalk_32: upright_runes,
        payload_blake3: *blake3::hash(genesis_bytes).as_bytes(),
        name_or_uri: uri,
        record_blake3: [0; 32],
    };
    record.record_blake3 = record.compute_mac();

    let _ = free_blocks;
    Ok((record, data_page, *blake3::hash(genesis_bytes).as_bytes()))
}

pub fn format_volume(opts: &MkfsOptions<'_>) -> io::Result<()> {
    validate_options(opts)?;

    let parent = opts.target.parent().filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = fs::canonicalize(parent)?;
    let file_name = opts.target.file_name()
        .ok_or_else(|| invalid_input("Target must include a filename"))?;
    let target = parent.join(file_name);

    let existing = match fs::symlink_metadata(&target) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                return Err(invalid_input("Existing target must be a regular non-symlink file"));
            }
            if !opts.overwrite_existing {
                return Err(io::Error::new(io::ErrorKind::AlreadyExists,
                    "Target already exists; explicit overwrite_existing is required"));
            }
            Some(metadata)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };

    let total_bytes = match opts.size_bytes {
        Some(size) => size,
        None => existing.as_ref().map(|metadata| metadata.len())
            .ok_or_else(|| invalid_input("Specify size_bytes when creating a new volume"))?,
    };
    if total_bytes % BLOCK_SIZE as u64 != 0 {
        return Err(invalid_input("Volume size must be an exact multiple of 4096 bytes"));
    }
    let total_blocks = total_bytes / BLOCK_SIZE as u64;
    if total_blocks < 16 {
        return Err(invalid_input("Minimum CUCFS volume size is 16 blocks"));
    }

    let now_ns = SystemTime::now().duration_since(UNIX_EPOCH)
        .unwrap_or_default().as_nanos().min(u64::MAX as u128) as u64;
    let volume_uuid = Uuid::new_v4();
    let backup_block = total_blocks - 1;
    let free_blocks = backup_block - 6;
    let (genesis_record, genesis_data, genesis_digest) =
        build_genesis(opts.label, volume_uuid, now_ns, free_blocks)?;

    // The initial roots occupy fixed metadata blocks 2, 3, and 4.
    let (active_page, active_root_digest) =
        pack_stalk_leaf_page(2, 1, 0, 0, &[genesis_record])?;
    let (quarantine_page, _) = pack_stalk_leaf_page(3, 1, 0, 0, &[])?;
    let (rag_page, _) = pack_rag_leaf_page(4, 1, 0, 0, &[])?;

    let mut label_bytes = [0u8; 16];
    label_bytes[..opts.label.len()].copy_from_slice(opts.label.as_bytes());

    let mut superblock = SuperblockV2::zeroed();
    superblock.magic = MAGIC_V2;
    superblock.volume_uuid = *volume_uuid.as_bytes();
    superblock.volume_label = label_bytes;
    superblock.block_size = BLOCK_SIZE as u32;
    superblock.state_flags = FLAG_COHERENT_CLEAN;
    superblock.generation_epoch = 1;
    superblock.total_blocks = total_blocks;
    superblock.free_blocks = free_blocks;
    superblock.active_ledger_root = 2;
    superblock.quarantine_root = 3;
    superblock.rag_index_root = 4;
    superblock.free_space_root = 6;
    superblock.drift_gate_max = opts.drift_gate_max;
    superblock.aperture_c_open = opts.aperture_c_open;
    superblock.aperture_c_hold = opts.aperture_c_hold;
    superblock.k_compat = opts.k_compat;
    superblock.lambda_cost = opts.lambda_cost;
    superblock.global_coherence = 1.0;
    superblock.bekenstein_horizon = (free_blocks.max(1) as f32).ln();
    superblock.quarantined_count = 0;
    superblock.merkle_root_blake3 = active_root_digest;
    superblock.prev_sb_blake3 = [0; 32];
    superblock.superblock_blake3 = superblock.compute_mac();

    let nonce = Uuid::new_v4().simple().to_string();
    let temp_path = parent.join(format!(".{}.{}.cucfs-tmp", file_name.to_string_lossy(), nonce));
    let result: io::Result<()> = (|| {
        let mut file = OpenOptions::new().read(true).write(true).create_new(true).open(&temp_path)?;
        file.set_len(total_bytes)?;

        let zero_page = [0u8; BLOCK_SIZE];
        write_block(&mut file, 0, &zero_page)?;
        write_block(&mut file, 1, bytemuck::bytes_of(&superblock))?;
        write_block(&mut file, 2, &active_page)?;
        write_block(&mut file, 3, &quarantine_page)?;
        write_block(&mut file, 4, &rag_page)?;
        write_block(&mut file, 5, &genesis_data)?;
        write_block(&mut file, backup_block, bytemuck::bytes_of(&superblock))?;
        file.sync_all()?;
        drop(file);

        fs::rename(&temp_path, &target)?;
        std::fs::File::open(&parent)?.sync_all()?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result?;

    println!(
        "[OK] Formatted {:?} as CUCFS v2.1: {} blocks, label '{}', UUID {}",
        target, total_blocks, opts.label, volume_uuid
    );
    println!(
        "Genesis active-root digest: {}",
        blake3::Hash::from(active_root_digest).to_hex()
    );
    let _ = genesis_digest;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::btree::{read_all_rag_edges_from_btree, read_all_stalks_from_btree};
    use crate::layout::SuperblockV2;

    fn temp_target() -> std::path::PathBuf {
        let nonce = Uuid::new_v4().simple().to_string();
        std::env::temp_dir().join(format!("cucfs-mkfs-{nonce}.img"))
    }

    fn options<'a>(target: &'a Path, size: u64, overwrite: bool) -> MkfsOptions<'a> {
        MkfsOptions {
            target,
            size_bytes: Some(size),
            label: "TEST_VOLUME",
            drift_gate_max: 0.15,
            aperture_c_open: 0.85,
            aperture_c_hold: 0.70,
            k_compat: 1.0,
            lambda_cost: 0.1,
            overwrite_existing: overwrite,
        }
    }

    #[test]
    fn formats_genesis_volume_with_readable_fixed_roots() {
        let target = temp_target();
        let opts = options(&target, 32 * BLOCK_SIZE as u64, false);
        format_volume(&opts).unwrap();

        let image = std::fs::read(&target).unwrap();
        let total_blocks = (image.len() / BLOCK_SIZE) as u64;
        let sb: SuperblockV2 = bytemuck::pod_read_unaligned(&image[BLOCK_SIZE..2 * BLOCK_SIZE]);
        assert!(sb.verify_mac());
        assert_eq!(sb.active_ledger_root, 2);
        assert_eq!(sb.quarantine_root, 3);
        assert_eq!(sb.rag_index_root, 4);

        let (active, _, root_digest) =
            read_all_stalks_from_btree(&image, sb.active_ledger_root, total_blocks).unwrap();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].stalk_id, 1);
        assert_eq!(root_digest, sb.merkle_root_blake3);
        assert!(read_all_stalks_from_btree(&image, sb.quarantine_root, total_blocks).unwrap().0.is_empty());
        assert!(read_all_rag_edges_from_btree(&image, sb.rag_index_root, total_blocks).unwrap().0.is_empty());

        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn rejects_misaligned_volume_size() {
        let target = temp_target();
        let opts = options(&target, 16 * BLOCK_SIZE as u64 + 1, false);
        assert!(format_volume(&opts).is_err());
        assert!(!target.exists());
    }

    #[test]
    fn refuses_existing_target_without_explicit_overwrite() {
        let target = temp_target();
        std::fs::write(&target, b"keep").unwrap();
        let opts = options(&target, 16 * BLOCK_SIZE as u64, false);
        assert!(format_volume(&opts).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"keep");
        std::fs::remove_file(target).unwrap();
    }
}
