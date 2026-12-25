//! Newly authored CUCFS v2.1 compression integration module.
//! The recovered candidate is retained unchanged under recovery/.

use std::io;

use crate::layout::{BLOCK_SIZE, CODEC_LZ4, CODEC_NONE, CODEC_ZSTD};

pub const SLAB_SIZE: usize = 64 * 1024;
const MIN_SAVINGS_NUMERATOR: u128 = 7;
const MIN_SAVINGS_DENOMINATOR: u128 = 8;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CompressionProfile {
    Disabled,
    GamingLz4,
    ArchiveZstd { level: i32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompressedSlab {
    pub codec: u16,
    pub original_len: u32,
    pub data: Vec<u8>,
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub fn is_precompressed_magic(header: &[u8]) -> bool {
    header.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) // Zstandard
        || header.starts_with(&[0x04, 0x22, 0x4D, 0x18]) // LZ4 frame
        || header.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) // Matroska/WebM EBML
        || header.starts_with(b"PK\x03\x04") // ZIP
        || header.starts_with(&[0x89, b'P', b'N', b'G']) // PNG
        || (header.len() >= 8 && &header[4..8] == b"ftyp") // ISO base media
}

pub fn select_profile_for_uri(uri: &str, header: &[u8]) -> CompressionProfile {
    if is_precompressed_magic(header) {
        return CompressionProfile::Disabled;
    }

    let lower = uri.to_ascii_lowercase();
    if [
        ".mp4", ".mkv", ".webm", ".zst", ".lz4", ".png", ".jpg", ".jpeg",
        ".gif", ".zip", ".gz", ".xz",
    ]
    .iter()
    .any(|extension| lower.ends_with(extension))
    {
        CompressionProfile::Disabled
    } else if [".pak", ".nca", ".dds", ".bin", ".asset", ".mesh"]
        .iter()
        .any(|extension| lower.ends_with(extension))
    {
        CompressionProfile::GamingLz4
    } else {
        CompressionProfile::ArchiveZstd { level: 3 }
    }
}

pub fn compress_slab(raw: &[u8], profile: CompressionProfile) -> io::Result<CompressedSlab> {
    let original_len = u32::try_from(raw.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Payload exceeds 4 GiB extent limit"))?;

    if raw.is_empty() || profile == CompressionProfile::Disabled || is_precompressed_magic(raw) {
        return Ok(CompressedSlab {
            codec: CODEC_NONE,
            original_len,
            data: raw.to_vec(),
        });
    }

    let (codec, compressed) = match profile {
        CompressionProfile::Disabled => unreachable!(),
        CompressionProfile::GamingLz4 => {
            (CODEC_LZ4, lz4_flex::compress_prepend_size(raw))
        }
        CompressionProfile::ArchiveZstd { level } => {
            let body = zstd::bulk::compress(raw, level)?;
            let mut framed = Vec::with_capacity(4 + body.len());
            framed.extend_from_slice(&original_len.to_le_bytes());
            framed.extend_from_slice(&body);
            (CODEC_ZSTD, framed)
        }
    };

    let meets_savings = (compressed.len() as u128) * MIN_SAVINGS_DENOMINATOR
        < (raw.len() as u128) * MIN_SAVINGS_NUMERATOR;

    if meets_savings {
        Ok(CompressedSlab {
            codec,
            original_len,
            data: compressed,
        })
    } else {
        Ok(CompressedSlab {
            codec: CODEC_NONE,
            original_len,
            data: raw.to_vec(),
        })
    }
}

pub fn decompress_slab(
    stored: &[u8],
    codec: u16,
    expected_len: usize,
) -> io::Result<Vec<u8>> {
    let expected_u32 = u32::try_from(expected_len)
        .map_err(|_| invalid_data("Expected decoded length exceeds the on-disk limit"))?;

    let decoded = match codec {
        CODEC_NONE => {
            if stored.len() != expected_len {
                return Err(invalid_data("Uncompressed payload length does not match extent metadata"));
            }
            stored.to_vec()
        }
        CODEC_LZ4 => lz4_flex::decompress_size_prepended(stored)
            .map_err(|error| invalid_data(format!("LZ4 decode error: {error}")))?,
        CODEC_ZSTD => {
            if stored.len() < 4 {
                return Err(invalid_data("Truncated Zstandard slab length prefix"));
            }
            let declared = u32::from_le_bytes([stored[0], stored[1], stored[2], stored[3]]);
            if declared != expected_u32 {
                return Err(invalid_data("Zstandard frame length prefix disagrees with extent metadata"));
            }
            zstd::bulk::decompress(&stored[4..], expected_len)
                .map_err(|error| invalid_data(format!("Zstandard decode error: {error}")))?
        }
        other => return Err(invalid_data(format!("Unsupported extent compression codec: {other}"))),
    };

    if decoded.len() != expected_len {
        return Err(invalid_data(format!(
            "Decoded payload length mismatch: got {}, expected {}",
            decoded.len(), expected_len
        )));
    }
    Ok(decoded)
}

pub fn blocks_for_slab(compressed_len: usize) -> u32 {
    let blocks = compressed_len.max(1).div_ceil(BLOCK_SIZE);
    u32::try_from(blocks).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lz4_round_trip_checks_exact_length() {
        let raw = vec![b'A'; 32 * 1024];
        let encoded = compress_slab(&raw, CompressionProfile::GamingLz4).unwrap();
        assert_eq!(encoded.codec, CODEC_LZ4);
        assert_eq!(decompress_slab(&encoded.data, encoded.codec, raw.len()).unwrap(), raw);
    }

    #[test]
    fn zstd_round_trip_checks_exact_length() {
        let raw = vec![b'B'; 32 * 1024];
        let encoded = compress_slab(&raw, CompressionProfile::ArchiveZstd { level: 3 }).unwrap();
        assert_eq!(encoded.codec, CODEC_ZSTD);
        assert_eq!(decompress_slab(&encoded.data, encoded.codec, raw.len()).unwrap(), raw);
    }

    #[test]
    fn disabled_profile_preserves_bytes_and_codec() {
        let raw = b"plain bytes";
        let encoded = compress_slab(raw, CompressionProfile::Disabled).unwrap();
        assert_eq!(encoded.codec, CODEC_NONE);
        assert_eq!(decompress_slab(&encoded.data, encoded.codec, raw.len()).unwrap(), raw);
    }

    #[test]
    fn uncompressed_length_mismatch_is_rejected() {
        assert!(decompress_slab(b"short", CODEC_NONE, 8).is_err());
    }

    #[test]
    fn block_count_uses_checked_ceiling_behavior() {
        assert_eq!(blocks_for_slab(1), 1);
        assert_eq!(blocks_for_slab(BLOCK_SIZE), 1);
        assert_eq!(blocks_for_slab(BLOCK_SIZE + 1), 2);
    }
}
