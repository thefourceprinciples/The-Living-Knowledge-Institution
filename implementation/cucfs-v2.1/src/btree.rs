//! Newly authored, bounds-checked CUCFS v2.1 B+ tree implementation.
//!
//! This is an integration implementation, not recovered historical source.
//! Page traversal is fail-closed: duplicate references, cycles, invalid hashes,
//! invalid geometry, malformed counts, and unordered keys are rejected.

use std::collections::BTreeSet;
use std::io;

use bytemuck::{Pod, Zeroable};

use crate::layout::{
    RagEdgeV2, StalkRecordV2, BLOCK_SIZE, EDGE_ACTIVE, EDGE_CROSS_DIR, EDGE_HARMONIC_LOCK,
};

pub const NODE_INTERNAL: u16 = 1;
pub const NODE_LEAF_STALK: u16 = 2;
pub const NODE_LEAF_RAG: u16 = 3;

const HEADER_SIZE: usize = 64;
const PAGE_MAC_OFFSET: usize = 0xFE0;
const FIRST_TREE_PAGE_BLOCK: u64 = 2;
const FIRST_FRESH_BLOCK: u64 = 6;
const RESERVED_GENESIS_DATA_BLOCK: u64 = 5;
const MAX_TREE_DEPTH: usize = 64;

pub const MAX_INTERNAL_KEYS: usize = (PAGE_MAC_OFFSET - HEADER_SIZE) / 32;
pub const MAX_STALK_LEAVES: usize = (PAGE_MAC_OFFSET - HEADER_SIZE) / 256;
pub const MAX_RAG_LEAVES: usize = (PAGE_MAC_OFFSET - HEADER_SIZE) / 64;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct InternalRoutingEntry {
    pub key_min: u64,
    pub child_block: u64,
    pub child_blake3_128: [u8; 16],
}

const _: () = assert!(std::mem::size_of::<InternalRoutingEntry>() == 32);

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct BTreePageHeader {
    pub magic: [u8; 4],
    pub node_type: u16,
    pub item_count: u16,
    pub generation_epoch: u64,
    pub self_block: u64,
    pub next_leaf_block: u64,
    pub prev_leaf_block: u64,
    pub reserved: [u8; 24],
}

const _: () = assert!(std::mem::size_of::<BTreePageHeader>() == HEADER_SIZE);

pub struct DynamicBlockAllocator {
    pub total_blocks: u64,
    pub next_unallocated: u64,
    reclaimed_blocks: BTreeSet<u64>,
}

impl DynamicBlockAllocator {
    pub fn new(total_blocks: u64, next_unallocated: u64) -> Self {
        Self {
            total_blocks,
            next_unallocated,
            reclaimed_blocks: BTreeSet::new(),
        }
    }

    fn valid_tree_page_block(&self, block: u64) -> bool {
        block >= FIRST_TREE_PAGE_BLOCK
            && block != RESERVED_GENESIS_DATA_BLOCK
            && block < self.total_blocks.saturating_sub(1)
    }

    pub fn alloc_block(&mut self) -> io::Result<u64> {
        while let Some(block) = self.reclaimed_blocks.pop_first() {
            if self.valid_tree_page_block(block) {
                return Ok(block);
            }
        }

        if self.next_unallocated < FIRST_FRESH_BLOCK
            || self.next_unallocated >= self.total_blocks.saturating_sub(1)
        {
            return Err(io::Error::new(
                io::ErrorKind::StorageFull,
                "Dynamic block pool exhausted",
            ));
        }

        let block = self.next_unallocated;
        self.next_unallocated = self.next_unallocated.checked_add(1)
            .ok_or_else(|| invalid_data("Allocator high-water mark overflow"))?;
        Ok(block)
    }

    pub fn alloc_contiguous(&mut self, count: u64) -> io::Result<u64> {
        if count == 0 {
            return Err(invalid_input("Contiguous allocation count must be nonzero"));
        }
        if self.next_unallocated < FIRST_FRESH_BLOCK {
            return Err(invalid_data("Allocator high-water mark overlaps reserved blocks"));
        }
        let end = self.next_unallocated.checked_add(count)
            .ok_or_else(|| invalid_data("Contiguous allocation range overflow"))?;
        if end > self.total_blocks.saturating_sub(1) {
            return Err(io::Error::new(
                io::ErrorKind::StorageFull,
                "Insufficient contiguous blocks remaining on volume",
            ));
        }
        let start = self.next_unallocated;
        self.next_unallocated = end;
        Ok(start)
    }

    pub fn free_block(&mut self, block: u64) {
        if self.valid_tree_page_block(block) && block < self.next_unallocated {
            self.reclaimed_blocks.insert(block);
        }
    }

    pub fn free_count(&self) -> u64 {
        self.total_blocks.saturating_sub(1)
            .saturating_sub(self.next_unallocated)
            .saturating_add(self.reclaimed_blocks.len() as u64)
    }
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn image_geometry(image: &[u8], total_blocks: u64) -> Result<usize, String> {
    if total_blocks < 16 {
        return Err("Volume has fewer than the required 16 CUCFS blocks".into());
    }
    let expected = usize::try_from(total_blocks)
        .ok()
        .and_then(|count| count.checked_mul(BLOCK_SIZE))
        .ok_or_else(|| "Volume byte length overflows address space".to_string())?;
    if image.len() != expected {
        return Err(format!(
            "Image length mismatch: got {} bytes, expected {}",
            image.len(), expected
        ));
    }
    Ok(expected)
}

fn page_offset(block: u64, total_blocks: u64, image_len: usize) -> Result<usize, String> {
    if block < FIRST_TREE_PAGE_BLOCK
        || block == RESERVED_GENESIS_DATA_BLOCK
        || block >= total_blocks.saturating_sub(1)
    {
        return Err(format!("B+ tree page block {} is reserved or out of bounds", block));
    }
    let offset = usize::try_from(block)
        .ok()
        .and_then(|value| value.checked_mul(BLOCK_SIZE))
        .ok_or_else(|| "B+ tree page offset overflows address space".to_string())?;
    let end = offset.checked_add(BLOCK_SIZE)
        .ok_or_else(|| "B+ tree page end overflows address space".to_string())?;
    if end > image_len {
        return Err(format!("B+ tree page {} lies outside the image", block));
    }
    Ok(offset)
}

fn content_limit(node_type: u16) -> Result<(usize, usize), String> {
    match node_type {
        NODE_INTERNAL => Ok((MAX_INTERNAL_KEYS, 32)),
        NODE_LEAF_STALK => Ok((MAX_STALK_LEAVES, 256)),
        NODE_LEAF_RAG => Ok((MAX_RAG_LEAVES, 64)),
        other => Err(format!("Unsupported B+ tree node type {}", other)),
    }
}

pub fn verify_btree_page(page: &[u8]) -> Result<BTreePageHeader, String> {
    if page.len() != BLOCK_SIZE {
        return Err("Invalid B+ tree page length".into());
    }

    let header: BTreePageHeader = bytemuck::pod_read_unaligned(&page[..HEADER_SIZE]);
    if &header.magic != b"CUCB" {
        return Err("Invalid B+ tree page magic".into());
    }
    if header.self_block < FIRST_TREE_PAGE_BLOCK || header.self_block == RESERVED_GENESIS_DATA_BLOCK {
        return Err("B+ tree page self_block overlaps reserved volume blocks".into());
    }
    if header.reserved.iter().any(|byte| *byte != 0) {
        return Err("B+ tree page reserved header bytes are nonzero".into());
    }

    let (maximum, item_size) = content_limit(header.node_type)?;
    let count = header.item_count as usize;
    if count > maximum {
        return Err(format!("B+ tree item_count {} exceeds limit {}", count, maximum));
    }
    if header.node_type == NODE_INTERNAL && count == 0 {
        return Err("Internal B+ tree page may not be empty".into());
    }
    if header.node_type == NODE_INTERNAL
        && (header.next_leaf_block != 0 || header.prev_leaf_block != 0)
    {
        return Err("Internal B+ tree page has leaf-chain pointers".into());
    }

    let used_end = HEADER_SIZE.checked_add(count.checked_mul(item_size)
        .ok_or_else(|| "B+ tree item byte count overflow".to_string())?)
        .ok_or_else(|| "B+ tree content end overflow".to_string())?;
    if page[used_end..PAGE_MAC_OFFSET].iter().any(|byte| *byte != 0) {
        return Err("B+ tree page has nonzero unused content bytes".into());
    }

    let digest = blake3::hash(&page[..PAGE_MAC_OFFSET]);
    if &page[PAGE_MAC_OFFSET..] != digest.as_bytes() {
        return Err(format!(
            "B+ tree page at block {} failed its BLAKE3 page digest",
            header.self_block
        ));
    }
    Ok(header)
}

fn page_mac(page: &[u8; BLOCK_SIZE]) -> [u8; 32] {
    *blake3::hash(&page[..PAGE_MAC_OFFSET]).as_bytes()
}

fn make_header(
    self_block: u64,
    epoch: u64,
    node_type: u16,
    item_count: usize,
    prev_leaf: u64,
    next_leaf: u64,
) -> io::Result<BTreePageHeader> {
    if self_block < FIRST_TREE_PAGE_BLOCK || self_block == RESERVED_GENESIS_DATA_BLOCK {
        return Err(invalid_input("B+ tree page block overlaps reserved volume blocks"));
    }
    let item_count = u16::try_from(item_count)
        .map_err(|_| invalid_input("B+ tree item count exceeds on-disk width"))?;
    Ok(BTreePageHeader {
        magic: *b"CUCB",
        node_type,
        item_count,
        generation_epoch: epoch,
        self_block,
        next_leaf_block: next_leaf,
        prev_leaf_block: prev_leaf,
        reserved: [0; 24],
    })
}

fn pack_page(
    header: BTreePageHeader,
    payload: &[u8],
) -> io::Result<([u8; BLOCK_SIZE], [u8; 32])> {
    if payload.len() > PAGE_MAC_OFFSET - HEADER_SIZE {
        return Err(invalid_input("B+ tree page payload exceeds available space"));
    }
    let mut page = [0u8; BLOCK_SIZE];
    page[..HEADER_SIZE].copy_from_slice(bytemuck::bytes_of(&header));
    page[HEADER_SIZE..HEADER_SIZE + payload.len()].copy_from_slice(payload);
    let mac = page_mac(&page);
    page[PAGE_MAC_OFFSET..].copy_from_slice(&mac);
    Ok((page, mac))
}

pub fn pack_stalk_leaf_page(
    self_block: u64,
    epoch: u64,
    prev_leaf: u64,
    next_leaf: u64,
    records: &[StalkRecordV2],
) -> io::Result<([u8; BLOCK_SIZE], [u8; 32])> {
    if records.len() > MAX_STALK_LEAVES {
        return Err(invalid_input("Stalk leaf page exceeds record capacity"));
    }
    let mut previous = None;
    let mut payload = Vec::with_capacity(records.len() * 256);
    for record in records {
        if record.stalk_id == 0 || !record.verify_mac() {
            return Err(invalid_data("Cannot pack stalk record with zero ID or invalid record digest"));
        }
        if previous.is_some_and(|value| record.stalk_id <= value) {
            return Err(invalid_input("Stalk records must be strictly ordered by stalk_id"));
        }
        previous = Some(record.stalk_id);
        payload.extend_from_slice(bytemuck::bytes_of(record));
    }
    let header = make_header(
        self_block, epoch, NODE_LEAF_STALK, records.len(), prev_leaf, next_leaf,
    )?;
    pack_page(header, &payload)
}

pub fn pack_rag_leaf_page(
    self_block: u64,
    epoch: u64,
    prev_leaf: u64,
    next_leaf: u64,
    edges: &[RagEdgeV2],
) -> io::Result<([u8; BLOCK_SIZE], [u8; 32])> {
    if edges.len() > MAX_RAG_LEAVES {
        return Err(invalid_input("RAG leaf page exceeds edge capacity"));
    }
    let mut previous = None;
    let mut payload = Vec::with_capacity(edges.len() * 64);
    for edge in edges {
        verify_rag_edge(edge).map_err(invalid_data)?;
        if previous.is_some_and(|value| edge.edge_id <= value) {
            return Err(invalid_input("RAG edges must be strictly ordered by edge_id"));
        }
        previous = Some(edge.edge_id);
        payload.extend_from_slice(bytemuck::bytes_of(edge));
    }
    let header = make_header(
        self_block, epoch, NODE_LEAF_RAG, edges.len(), prev_leaf, next_leaf,
    )?;
    pack_page(header, &payload)
}

pub fn pack_internal_node_page(
    self_block: u64,
    epoch: u64,
    entries: &[InternalRoutingEntry],
) -> io::Result<([u8; BLOCK_SIZE], [u8; 32])> {
    if entries.is_empty() || entries.len() > MAX_INTERNAL_KEYS {
        return Err(invalid_input("Internal routing page has invalid entry count"));
    }
    let mut previous = None;
    let mut payload = Vec::with_capacity(entries.len() * 32);
    for entry in entries {
        if entry.key_min == 0
            || entry.child_block < FIRST_TREE_PAGE_BLOCK
            || entry.child_block == RESERVED_GENESIS_DATA_BLOCK
        {
            return Err(invalid_input("Internal routing entry has invalid key or child block"));
        }
        if previous.is_some_and(|value| entry.key_min <= value) {
            return Err(invalid_input("Internal routing keys must be strictly increasing"));
        }
        previous = Some(entry.key_min);
        payload.extend_from_slice(bytemuck::bytes_of(entry));
    }
    let header = make_header(self_block, epoch, NODE_INTERNAL, entries.len(), 0, 0)?;
    pack_page(header, &payload)
}

fn write_page(image: &mut [u8], block: u64, total_blocks: u64, page: &[u8; BLOCK_SIZE]) -> io::Result<()> {
    let offset = page_offset(block, total_blocks, image.len()).map_err(invalid_data)?;
    image[offset..offset + BLOCK_SIZE].copy_from_slice(page);
    Ok(())
}

fn balanced_groups(length: usize, maximum: usize) -> Vec<std::ops::Range<usize>> {
    if length == 0 {
        return Vec::new();
    }
    let groups = length.div_ceil(maximum);
    let base = length / groups;
    let extra = length % groups;
    let mut ranges = Vec::with_capacity(groups);
    let mut start = 0usize;
    for index in 0..groups {
        let size = base + usize::from(index < extra);
        ranges.push(start..start + size);
        start += size;
    }
    ranges
}

fn build_internal_hierarchy(
    image: &mut [u8],
    allocator: &mut DynamicBlockAllocator,
    total_blocks: u64,
    epoch: u64,
    mut level: Vec<InternalRoutingEntry>,
) -> io::Result<(u64, [u8; 32])> {
    if level.is_empty() {
        return Err(invalid_input("Cannot build B+ tree without a root child"));
    }
    while level.len() > 1 {
        let mut next = Vec::new();
        for range in balanced_groups(level.len(), MAX_INTERNAL_KEYS) {
            let chunk = &level[range];
            let block = allocator.alloc_block()?;
            let (page, mac) = pack_internal_node_page(block, epoch, chunk)?;
            write_page(image, block, total_blocks, &page)?;
            let mut child_mac = [0u8; 16];
            child_mac.copy_from_slice(&mac[..16]);
            next.push(InternalRoutingEntry {
                key_min: chunk[0].key_min,
                child_block: block,
                child_blake3_128: child_mac,
            });
        }
        level = next;
    }
    let root = level[0].child_block;
    let offset = page_offset(root, total_blocks, image.len()).map_err(invalid_data)?;
    let mut mac = [0u8; 32];
    mac.copy_from_slice(&image[offset + PAGE_MAC_OFFSET..offset + BLOCK_SIZE]);
    Ok((root, mac))
}

pub fn write_stalk_btree(
    image: &mut [u8],
    allocator: &mut DynamicBlockAllocator,
    epoch: u64,
    records: &[StalkRecordV2],
) -> io::Result<(u64, [u8; 32])> {
    let total_blocks = allocator.total_blocks;
    image_geometry(image, total_blocks).map_err(invalid_data)?;
    if records.windows(2).any(|pair| pair[0].stalk_id >= pair[1].stalk_id) {
        return Err(invalid_input("Stalk records must be globally ordered by unique stalk_id"));
    }
    for record in records {
        verify_stalk_record(record).map_err(invalid_data)?;
    }
    if records.is_empty() {
        let block = allocator.alloc_block()?;
        let (page, mac) = pack_stalk_leaf_page(block, epoch, 0, 0, &[])?;
        write_page(image, block, total_blocks, &page)?;
        return Ok((block, mac));
    }

    let ranges = balanced_groups(records.len(), MAX_STALK_LEAVES);
    let mut blocks = Vec::with_capacity(ranges.len());
    for _ in &ranges {
        blocks.push(allocator.alloc_block()?);
    }

    let mut level = Vec::with_capacity(ranges.len());
    for (index, range) in ranges.iter().enumerate() {
        let block = blocks[index];
        let previous = if index == 0 { 0 } else { blocks[index - 1] };
        let next = blocks.get(index + 1).copied().unwrap_or(0);
        let (page, mac) = pack_stalk_leaf_page(block, epoch, previous, next, &records[range.clone()])?;
        write_page(image, block, total_blocks, &page)?;
        let mut child_mac = [0u8; 16];
        child_mac.copy_from_slice(&mac[..16]);
        level.push(InternalRoutingEntry {
            key_min: records[range.start].stalk_id,
            child_block: block,
            child_blake3_128: child_mac,
        });
    }
    build_internal_hierarchy(image, allocator, total_blocks, epoch, level)
}

pub fn write_rag_btree(
    image: &mut [u8],
    allocator: &mut DynamicBlockAllocator,
    epoch: u64,
    edges: &[RagEdgeV2],
) -> io::Result<(u64, [u8; 32])> {
    let total_blocks = allocator.total_blocks;
    image_geometry(image, total_blocks).map_err(invalid_data)?;
    if edges.windows(2).any(|pair| pair[0].edge_id >= pair[1].edge_id) {
        return Err(invalid_input("RAG edges must be globally ordered by unique edge_id"));
    }
    for edge in edges {
        verify_rag_edge(edge).map_err(invalid_data)?;
    }
    if edges.is_empty() {
        let block = allocator.alloc_block()?;
        let (page, mac) = pack_rag_leaf_page(block, epoch, 0, 0, &[])?;
        write_page(image, block, total_blocks, &page)?;
        return Ok((block, mac));
    }

    let ranges = balanced_groups(edges.len(), MAX_RAG_LEAVES);
    let mut blocks = Vec::with_capacity(ranges.len());
    for _ in &ranges {
        blocks.push(allocator.alloc_block()?);
    }

    let mut level = Vec::with_capacity(ranges.len());
    for (index, range) in ranges.iter().enumerate() {
        let block = blocks[index];
        let previous = if index == 0 { 0 } else { blocks[index - 1] };
        let next = blocks.get(index + 1).copied().unwrap_or(0);
        let (page, mac) = pack_rag_leaf_page(block, epoch, previous, next, &edges[range.clone()])?;
        write_page(image, block, total_blocks, &page)?;
        let mut child_mac = [0u8; 16];
        child_mac.copy_from_slice(&mac[..16]);
        level.push(InternalRoutingEntry {
            key_min: edges[range.start].edge_id,
            child_block: block,
            child_blake3_128: child_mac,
        });
    }
    build_internal_hierarchy(image, allocator, total_blocks, epoch, level)
}

fn verify_stalk_record(record: &StalkRecordV2) -> Result<(), String> {
    if record.stalk_id == 0 {
        return Err("Stalk record contains reserved zero ID".into());
    }
    if !record.verify_mac() {
        return Err(format!("Stalk {} failed its record BLAKE3 digest", record.stalk_id));
    }
    let scores = [
        record.score_o, record.score_e, record.score_h,
        record.score_x, record.score_c, record.drift_d,
    ];
    if !scores.iter().all(|value| value.is_finite())
        || scores.iter().any(|value| !(0.0..=1.0).contains(value))
    {
        return Err(format!("Stalk {} contains invalid score values", record.stalk_id));
    }
    Ok(())
}

fn verify_rag_edge(edge: &RagEdgeV2) -> Result<(), String> {
    let known_flags = EDGE_ACTIVE | EDGE_HARMONIC_LOCK | EDGE_CROSS_DIR;
    if (edge.edge_flags & !known_flags) != 0 {
        return Err(format!("RAG edge {} contains unsupported flag bits", edge.edge_id));
    }
    if edge.edge_id == 0 || edge.src_stalk_id == 0 || edge.dst_stalk_id == 0 {
        return Err("RAG edge contains reserved zero identifier".into());
    }
    if !edge.resonance_weight.is_finite()
        || !(-1.0..=1.0).contains(&edge.resonance_weight)
        || !edge.phase_delta.is_finite()
        || edge.phase_delta < 0.0
    {
        return Err(format!("RAG edge {} contains invalid numeric values", edge.edge_id));
    }
    if edge.reserved_zero.iter().any(|byte| *byte != 0) {
        return Err(format!("RAG edge {} has nonzero reserved bytes", edge.edge_id));
    }
    let digest = blake3::hash(&bytemuck::bytes_of(edge)[..0x30]);
    if &edge.edge_blake3_128[..] != &digest.as_bytes()[..16] {
        return Err(format!("RAG edge {} failed its BLAKE3 digest", edge.edge_id));
    }
    Ok(())
}

fn verify_leaf_chain(leaves: &[(u64, u64, u64)]) -> Result<(), String> {
    for (index, (block, previous, next)) in leaves.iter().enumerate() {
        let expected_previous = if index == 0 { 0 } else { leaves[index - 1].0 };
        let expected_next = leaves.get(index + 1).map(|leaf| leaf.0).unwrap_or(0);
        if *previous != expected_previous || *next != expected_next {
            return Err(format!("Leaf-chain links are inconsistent at block {}", block));
        }
    }
    Ok(())
}

fn walk_stalk(
    image: &[u8],
    total_blocks: u64,
    block: u64,
    expected_mac: Option<[u8; 16]>,
    depth: usize,
    visited: &mut BTreeSet<u64>,
    epoch: &mut Option<u64>,
    last_key: &mut Option<u64>,
    records: &mut Vec<StalkRecordV2>,
    leaves: &mut Vec<(u64, u64, u64)>,
    is_root: bool,
) -> Result<Option<u64>, String> {
    if depth > MAX_TREE_DEPTH {
        return Err("B+ tree exceeds maximum traversal depth".into());
    }
    if !visited.insert(block) {
        return Err(format!("B+ tree contains a cycle or duplicate page reference at block {}", block));
    }
    let offset = page_offset(block, total_blocks, image.len())?;
    let page = &image[offset..offset + BLOCK_SIZE];
    let header = verify_btree_page(page)?;
    if header.self_block != block {
        return Err(format!("B+ tree page self_block mismatch at block {}", block));
    }
    match epoch {
        Some(expected) if *expected != header.generation_epoch =>
            return Err(format!("B+ tree generation mismatch at block {}", block)),
        None => *epoch = Some(header.generation_epoch),
        _ => {}
    }
    let digest = &page[PAGE_MAC_OFFSET..];
    if let Some(expected) = expected_mac {
        if digest[..16] != expected {
            return Err(format!("B+ tree child digest mismatch at block {}", block));
        }
    }

    match header.node_type {
        NODE_INTERNAL => {
            let count = header.item_count as usize;
            let mut subtree_min = None;
            let mut previous_key = None;
            for index in 0..count {
                let start = HEADER_SIZE + index * 32;
                let entry: InternalRoutingEntry = bytemuck::pod_read_unaligned(&page[start..start + 32]);
                if entry.key_min == 0 || previous_key.is_some_and(|value| entry.key_min <= value) {
                    return Err(format!("Internal routing keys are invalid at block {}", block));
                }
                previous_key = Some(entry.key_min);
                let child_min = walk_stalk(
                    image, total_blocks, entry.child_block, Some(entry.child_blake3_128),
                    depth + 1, visited, epoch, last_key, records, leaves, false,
                )?.ok_or_else(|| format!("Internal child at block {} has no records", entry.child_block))?;
                if child_min != entry.key_min {
                    return Err(format!("Internal key_min mismatch for child block {}", entry.child_block));
                }
                if subtree_min.is_none() {
                    subtree_min = Some(child_min);
                }
            }
            Ok(subtree_min)
        }
        NODE_LEAF_STALK => {
            let count = header.item_count as usize;
            if count == 0 && !is_root {
                return Err(format!("Non-root stalk leaf {} is empty", block));
            }
            leaves.push((block, header.prev_leaf_block, header.next_leaf_block));
            let mut first = None;
            for index in 0..count {
                let start = HEADER_SIZE + index * 256;
                let record: StalkRecordV2 = bytemuck::pod_read_unaligned(&page[start..start + 256]);
                verify_stalk_record(&record)?;
                if last_key.is_some_and(|value| record.stalk_id <= value) {
                    return Err(format!("Stalk IDs are not globally increasing at {}", record.stalk_id));
                }
                *last_key = Some(record.stalk_id);
                if first.is_none() {
                    first = Some(record.stalk_id);
                }
                records.push(record);
            }
            Ok(first)
        }
        other => Err(format!("Unexpected node type {} in stalk tree at block {}", other, block)),
    }
}

pub fn read_all_stalks_from_btree(
    image: &[u8],
    root_block: u64,
    total_blocks: u64,
) -> Result<(Vec<StalkRecordV2>, Vec<u64>, [u8; 32]), String> {
    image_geometry(image, total_blocks)?;
    let mut visited = BTreeSet::new();
    let mut epoch = None;
    let mut last_key = None;
    let mut records = Vec::new();
    let mut leaves = Vec::new();
    walk_stalk(
        image, total_blocks, root_block, None, 0, &mut visited, &mut epoch,
        &mut last_key, &mut records, &mut leaves, true,
    )?;
    verify_leaf_chain(&leaves)?;
    let offset = page_offset(root_block, total_blocks, image.len())?;
    let root_mac: [u8; 32] = image[offset + PAGE_MAC_OFFSET..offset + BLOCK_SIZE]
        .try_into().map_err(|_| "Unable to read root page digest".to_string())?;
    Ok((records, visited.into_iter().collect(), root_mac))
}

fn walk_rag(
    image: &[u8],
    total_blocks: u64,
    block: u64,
    expected_mac: Option<[u8; 16]>,
    depth: usize,
    visited: &mut BTreeSet<u64>,
    epoch: &mut Option<u64>,
    last_key: &mut Option<u64>,
    edges: &mut Vec<RagEdgeV2>,
    leaves: &mut Vec<(u64, u64, u64)>,
    is_root: bool,
) -> Result<Option<u64>, String> {
    if depth > MAX_TREE_DEPTH {
        return Err("RAG B+ tree exceeds maximum traversal depth".into());
    }
    if !visited.insert(block) {
        return Err(format!("RAG B+ tree contains a cycle or duplicate page reference at block {}", block));
    }
    let offset = page_offset(block, total_blocks, image.len())?;
    let page = &image[offset..offset + BLOCK_SIZE];
    let header = verify_btree_page(page)?;
    if header.self_block != block {
        return Err(format!("RAG page self_block mismatch at block {}", block));
    }
    match epoch {
        Some(expected) if *expected != header.generation_epoch =>
            return Err(format!("RAG generation mismatch at block {}", block)),
        None => *epoch = Some(header.generation_epoch),
        _ => {}
    }
    let digest = &page[PAGE_MAC_OFFSET..];
    if let Some(expected) = expected_mac {
        if digest[..16] != expected {
            return Err(format!("RAG child digest mismatch at block {}", block));
        }
    }

    match header.node_type {
        NODE_INTERNAL => {
            let count = header.item_count as usize;
            let mut subtree_min = None;
            let mut previous_key = None;
            for index in 0..count {
                let start = HEADER_SIZE + index * 32;
                let entry: InternalRoutingEntry = bytemuck::pod_read_unaligned(&page[start..start + 32]);
                if entry.key_min == 0 || previous_key.is_some_and(|value| entry.key_min <= value) {
                    return Err(format!("RAG internal routing keys are invalid at block {}", block));
                }
                previous_key = Some(entry.key_min);
                let child_min = walk_rag(
                    image, total_blocks, entry.child_block, Some(entry.child_blake3_128),
                    depth + 1, visited, epoch, last_key, edges, leaves, false,
                )?.ok_or_else(|| format!("RAG internal child at block {} has no edges", entry.child_block))?;
                if child_min != entry.key_min {
                    return Err(format!("RAG internal key_min mismatch for child block {}", entry.child_block));
                }
                if subtree_min.is_none() {
                    subtree_min = Some(child_min);
                }
            }
            Ok(subtree_min)
        }
        NODE_LEAF_RAG => {
            let count = header.item_count as usize;
            if count == 0 && !is_root {
                return Err(format!("Non-root RAG leaf {} is empty", block));
            }
            leaves.push((block, header.prev_leaf_block, header.next_leaf_block));
            let mut first = None;
            for index in 0..count {
                let start = HEADER_SIZE + index * 64;
                let edge: RagEdgeV2 = bytemuck::pod_read_unaligned(&page[start..start + 64]);
                verify_rag_edge(&edge)?;
                if last_key.is_some_and(|value| edge.edge_id <= value) {
                    return Err(format!("RAG edge IDs are not globally increasing at {}", edge.edge_id));
                }
                *last_key = Some(edge.edge_id);
                if first.is_none() {
                    first = Some(edge.edge_id);
                }
                edges.push(edge);
            }
            Ok(first)
        }
        other => Err(format!("Unexpected node type {} in RAG tree at block {}", other, block)),
    }
}

pub fn read_all_rag_edges_from_btree(
    image: &[u8],
    root_block: u64,
    total_blocks: u64,
) -> Result<(Vec<RagEdgeV2>, Vec<u64>), String> {
    image_geometry(image, total_blocks)?;
    let mut visited = BTreeSet::new();
    let mut epoch = None;
    let mut last_key = None;
    let mut edges = Vec::new();
    let mut leaves = Vec::new();
    walk_rag(
        image, total_blocks, root_block, None, 0, &mut visited, &mut epoch,
        &mut last_key, &mut edges, &mut leaves, true,
    )?;
    verify_leaf_chain(&leaves)?;
    Ok((edges, visited.into_iter().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_image(blocks: u64) -> Vec<u8> {
        vec![0u8; blocks as usize * BLOCK_SIZE]
    }

    fn record(id: u64) -> StalkRecordV2 {
        let mut value = StalkRecordV2::zeroed();
        value.stalk_id = id;
        value.score_o = 1.0;
        value.score_e = 1.0;
        value.score_h = 1.0;
        value.score_x = 1.0;
        value.score_c = 1.0;
        value.drift_d = 0.0;
        value.record_blake3 = value.compute_mac();
        value
    }

    #[test]
    fn allocator_reclaims_genesis_tree_pages_but_not_genesis_data() {
        let mut allocator = DynamicBlockAllocator::new(32, 6);
        allocator.free_block(2);
        allocator.free_block(5);
        let first = allocator.alloc_block().unwrap();
        assert_eq!(first, 2);
        allocator.free_block(first);
        allocator.free_block(first);
        assert_eq!(allocator.alloc_block().unwrap(), first);
        assert_eq!(allocator.alloc_block().unwrap(), 6);
    }

    #[test]
    fn reserved_genesis_tree_roots_are_readable() {
        let mut image = empty_image(32);
        let (active, _) = pack_stalk_leaf_page(2, 1, 0, 0, &[]).unwrap();
        let (quarantine, _) = pack_stalk_leaf_page(3, 1, 0, 0, &[]).unwrap();
        let (rag, _) = pack_rag_leaf_page(4, 1, 0, 0, &[]).unwrap();
        image[2 * BLOCK_SIZE..3 * BLOCK_SIZE].copy_from_slice(&active);
        image[3 * BLOCK_SIZE..4 * BLOCK_SIZE].copy_from_slice(&quarantine);
        image[4 * BLOCK_SIZE..5 * BLOCK_SIZE].copy_from_slice(&rag);

        assert!(read_all_stalks_from_btree(&image, 2, 32).unwrap().0.is_empty());
        assert!(read_all_stalks_from_btree(&image, 3, 32).unwrap().0.is_empty());
        assert!(read_all_rag_edges_from_btree(&image, 4, 32).unwrap().0.is_empty());
    }

    #[test]
    fn empty_stalk_tree_round_trips() {
        let mut image = empty_image(32);
        let mut allocator = DynamicBlockAllocator::new(32, 6);
        let (root, _) = write_stalk_btree(&mut image, &mut allocator, 7, &[]).unwrap();
        let (records, visited, _) = read_all_stalks_from_btree(&image, root, 32).unwrap();
        assert!(records.is_empty());
        assert_eq!(visited, vec![root]);
    }

    #[test]
    fn sorted_stalk_records_round_trip() {
        let mut image = empty_image(32);
        let mut allocator = DynamicBlockAllocator::new(32, 6);
        let source = vec![record(10), record(20), record(30)];
        let (root, _) = write_stalk_btree(&mut image, &mut allocator, 8, &source).unwrap();
        let (records, _, _) = read_all_stalks_from_btree(&image, root, 32).unwrap();
        assert_eq!(records.iter().map(|record| record.stalk_id).collect::<Vec<_>>(), vec![10, 20, 30]);
    }

    #[test]
    fn duplicate_stalk_ids_are_rejected_before_writing() {
        let mut image = empty_image(32);
        let mut allocator = DynamicBlockAllocator::new(32, 6);
        let source = vec![record(10), record(10)];
        assert!(write_stalk_btree(&mut image, &mut allocator, 8, &source).is_err());
    }

    #[test]
    fn page_digest_corruption_is_rejected() {
        let mut image = empty_image(32);
        let mut allocator = DynamicBlockAllocator::new(32, 6);
        let (root, _) = write_stalk_btree(&mut image, &mut allocator, 8, &[record(1)]).unwrap();
        image[root as usize * BLOCK_SIZE + 100] ^= 0x01;
        assert!(read_all_stalks_from_btree(&image, root, 32).is_err());
    }

    #[test]
    fn image_geometry_must_match_declared_block_count() {
        let image = empty_image(16);
        assert!(read_all_stalks_from_btree(&image, 6, 15).is_err());
    }

    #[test]
    fn multiple_stalk_leaves_round_trip_with_checked_leaf_links() {
        let mut image = empty_image(64);
        let mut allocator = DynamicBlockAllocator::new(64, 6);
        let source: Vec<_> = (1..=17).map(record).collect();
        let (root, _) = write_stalk_btree(&mut image, &mut allocator, 9, &source).unwrap();
        let (records, visited, _) = read_all_stalks_from_btree(&image, root, 64).unwrap();
        assert_eq!(records.len(), 17);
        assert_eq!(visited.len(), 3);
    }

    #[test]
    fn duplicate_child_page_reference_is_rejected() {
        let mut image = empty_image(32);
        let (leaf, leaf_mac) = pack_stalk_leaf_page(7, 10, 0, 0, &[record(1)]).unwrap();
        image[7 * BLOCK_SIZE..8 * BLOCK_SIZE].copy_from_slice(&leaf);

        let mut short_mac = [0u8; 16];
        short_mac.copy_from_slice(&leaf_mac[..16]);
        let entries = [
            InternalRoutingEntry { key_min: 1, child_block: 7, child_blake3_128: short_mac },
            InternalRoutingEntry { key_min: 2, child_block: 7, child_blake3_128: short_mac },
        ];
        let (root_page, _) = pack_internal_node_page(6, 10, &entries).unwrap();
        image[6 * BLOCK_SIZE..7 * BLOCK_SIZE].copy_from_slice(&root_page);
        assert!(read_all_stalks_from_btree(&image, 6, 32).is_err());
    }

    #[test]
    fn rag_edges_round_trip_with_record_digest_validation() {
        let mut edge = RagEdgeV2::zeroed();
        edge.edge_id = 1;
        edge.src_stalk_id = 10;
        edge.dst_stalk_id = 20;
        edge.resonance_weight = 0.5;
        edge.phase_delta = 0.5;
        let digest = blake3::hash(&bytemuck::bytes_of(&edge)[..0x30]);
        edge.edge_blake3_128.copy_from_slice(&digest.as_bytes()[..16]);

        let mut image = empty_image(32);
        let mut allocator = DynamicBlockAllocator::new(32, 6);
        let (root, _) = write_rag_btree(&mut image, &mut allocator, 11, &[edge]).unwrap();
        let (edges, visited) = read_all_rag_edges_from_btree(&image, root, 32).unwrap();
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].edge_id, 1);
        assert_eq!(visited, vec![root]);
    }

    #[test]
    fn rag_edge_writer_rejects_unsupported_flag_bits() {
        let mut edge = RagEdgeV2::zeroed();
        edge.edge_id = 1;
        edge.src_stalk_id = 10;
        edge.dst_stalk_id = 20;
        edge.resonance_weight = 0.5;
        edge.phase_delta = 0.5;
        edge.edge_flags = 0x8000;
        let digest = blake3::hash(&bytemuck::bytes_of(&edge)[..0x30]);
        edge.edge_blake3_128.copy_from_slice(&digest.as_bytes()[..16]);

        let mut image = empty_image(32);
        let mut allocator = DynamicBlockAllocator::new(32, 6);
        assert!(write_rag_btree(&mut image, &mut allocator, 11, &[edge]).is_err());
    }


}
