//! CUCFS v2.1 on-disk layout definitions.
//!
//! Provenance: copied from the preserved recovery candidate
//! recovery/cucfs/candidates/layout-v2.1.rs.candidate.
//! This copy is an integration source; the historical candidate remains unchanged.

use bytemuck::{Pod, Zeroable};

pub const BLOCK_SIZE: usize = 4096;
pub const MAGIC_V2: [u8; 8] = *b"CUCFS\x02\x00\x00";

pub const FLAG_COHERENT_CLEAN: u32 = 0x01;
pub const FLAG_ACTIVE_MOUNT: u32 = 0x02;
pub const FLAG_QUARANTINE_ALERT: u32 = 0x04;
pub const FLAG_RO_APERTURE_LOCK: u32 = 0x08;

pub const STALK_ACTIVE: u16 = 0x01;
pub const STALK_INVARIANT_LOCKED: u16 = 0x02;
pub const STALK_QUARANTINED: u16 = 0x04;
pub const STALK_APERTURE_STAGED: u16 = 0x08;
pub const STALK_DIRECTORY: u16 = 0x10;

pub const CODEC_NONE: u16 = 0;
pub const CODEC_LZ4: u16 = 1;
pub const CODEC_ZSTD: u16 = 2;

pub const EDGE_ACTIVE: u16 = 0x01;
pub const EDGE_HARMONIC_LOCK: u16 = 0x02;
pub const EDGE_CROSS_DIR: u16 = 0x04;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct SuperblockV2 {
    pub magic: [u8; 8],
    pub volume_uuid: [u8; 16],
    pub volume_label: [u8; 16],
    pub block_size: u32,
    pub state_flags: u32,
    pub generation_epoch: u64,
    pub total_blocks: u64,
    pub free_blocks: u64,
    pub active_ledger_root: u64,
    pub quarantine_root: u64,
    pub rag_index_root: u64,
    pub free_space_root: u64,
    pub drift_gate_max: f32,
    pub aperture_c_open: f32,
    pub aperture_c_hold: f32,
    pub k_compat: f32,
    pub lambda_cost: f32,
    pub global_coherence: f32,
    pub bekenstein_horizon: f32,
    pub quarantined_count: u32,
    pub merkle_root_blake3: [u8; 32],
    pub prev_sb_blake3: [u8; 32],
    pub reserved_zero: [u8; 3864],
    pub superblock_blake3: [u8; 32],
}

const _: () = assert!(std::mem::size_of::<SuperblockV2>() == BLOCK_SIZE);

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct ExtentRun {
    pub logical_offset: u64,
    pub physical_block: u64,
    pub block_count: u32,
    pub flags: u16,
    pub codec: u16,
}

const _: () = assert!(std::mem::size_of::<ExtentRun>() == 24);

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct StalkRecordV2 {
    pub stalk_id: u64,
    pub parent_stalk_id: u64,
    pub created_ns: u64,
    pub modified_ns: u64,
    pub byte_length: u64,
    pub primary_extent: ExtentRun,
    pub overflow_extent_blk: u64,
    pub stalk_flags: u16,
    pub aperture_state: u16,
    pub score_o: f32,
    pub score_e: f32,
    pub score_h: f32,
    pub score_x: f32,
    pub score_c: f32,
    pub drift_d: f32,
    pub lsh_band_sig: u32,
    pub rune_stalk_32: [i8; 32],
    pub payload_blake3: [u8; 32],
    pub name_or_uri: [u8; 56],
    pub record_blake3: [u8; 32],
}

const _: () = assert!(std::mem::size_of::<StalkRecordV2>() == 256);

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct RagEdgeV2 {
    pub edge_id: u64,
    pub src_stalk_id: u64,
    pub dst_stalk_id: u64,
    pub resonance_weight: f32,
    pub phase_delta: f32,
    pub edge_flags: u16,
    pub shared_runes: u16,
    // Explicitly occupies bytes 36..40; avoids implicit C alignment padding.
    pub reserved_zero: [u8; 4],
    pub created_ns: u64,
    // Digest covers bytes 0..48 and occupies bytes 48..64.
    pub edge_blake3_128: [u8; 16],
}

const _: () = assert!(std::mem::size_of::<RagEdgeV2>() == 64);

impl SuperblockV2 {
    pub fn compute_mac(&self) -> [u8; 32] {
        let raw = bytemuck::bytes_of(self);
        *blake3::hash(&raw[..0xFE0]).as_bytes()
    }

    pub fn verify_mac(&self) -> bool {
        self.magic == MAGIC_V2 && self.superblock_blake3 == self.compute_mac()
    }
}

impl StalkRecordV2 {
    pub fn compute_mac(&self) -> [u8; 32] {
        let raw = bytemuck::bytes_of(self);
        *blake3::hash(&raw[..0xE0]).as_bytes()
    }

    pub fn verify_mac(&self) -> bool {
        self.record_blake3 == self.compute_mac()
    }

    pub fn compute_lsh_sig(runes: &[i8; 32]) -> u32 {
        let mut sig: u32 = 0;
        for (i, &r) in runes.iter().enumerate() {
            if r > 0 {
                sig |= 1u32 << i;
            }
        }
        sig
    }
}
