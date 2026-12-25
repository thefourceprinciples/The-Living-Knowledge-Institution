use std::fs;
use std::path::PathBuf;

use cucfs_v2_1_core_check::{
    extract::{extract_from_volume, ExtractOptions},
    fsck::{verify_volume, FsckOptions},
    ingest::{ingest_into_volume, IngestOptions},
    mkfs::{format_volume, MkfsOptions},
    layout::BLOCK_SIZE,
};

fn unique_path(suffix: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "cucfs-e2e-{}-{}.{}",
        suffix,
        uuid::Uuid::new_v4().simple(),
        suffix
    ))
}

#[test]
fn format_ingest_fsck_extract_round_trip() {
    let volume = unique_path("volume");
    let source = unique_path("source");
    let output = unique_path("output");
    let payload = br#"{"claim_id":"E2E-001","statement":"round trip"}"#;

    fs::write(&source, payload).unwrap();

    let mkfs = MkfsOptions {
        target: &volume,
        size_bytes: Some(64 * BLOCK_SIZE as u64),
        label: "E2E_VOLUME",
        drift_gate_max: 0.15,
        aperture_c_open: 0.85,
        aperture_c_hold: 0.70,
        k_compat: 1.0,
        lambda_cost: 0.1,
        overwrite_existing: false,
    };
    format_volume(&mkfs).unwrap();

    let ingest = IngestOptions {
        target: &volume,
        source: &source,
        uri_prefix: Some("docs/payload.json"),
        recursive: false,
        lock: false,
        min_rho: -1.0,
    };
    ingest_into_volume(&ingest).unwrap();

    let fsck = FsckOptions {
        target: &volume,
        repair: false,
        verbose: false,
    };
    assert!(verify_volume(&fsck).unwrap());

    let extract = ExtractOptions {
        target: &volume,
        out_dir: &output,
        prefix: Some("docs"),
        include_quarantine: false,
        verbose: false,
    };
    assert!(extract_from_volume(&extract).unwrap());
    assert_eq!(fs::read(output.join("docs/payload.json")).unwrap(), payload);

    fs::remove_file(volume).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_dir_all(output).unwrap();
}
