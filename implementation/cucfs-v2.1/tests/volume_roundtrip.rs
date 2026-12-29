use std::fs;
use std::path::PathBuf;

use cucfs_v2_1::{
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


fn make_test_volume(volume: &std::path::Path) {
    let options = MkfsOptions {
        target: volume,
        size_bytes: Some(96 * BLOCK_SIZE as u64),
        label: "LIFECYCLE_TEST",
        drift_gate_max: 0.15,
        aperture_c_open: 0.85,
        aperture_c_hold: 0.70,
        k_compat: 1.0,
        lambda_cost: 0.1,
        overwrite_existing: false,
    };
    format_volume(&options).unwrap();
}

fn ingest_uri(volume: &std::path::Path, source: &std::path::Path, uri: &str) {
    let options = IngestOptions {
        target: volume,
        source,
        uri_prefix: Some(uri),
        recursive: false,
        lock: false,
        min_rho: -1.0,
    };
    ingest_into_volume(&options).unwrap();
}

#[test]
fn characterization_replacing_rag_endpoint_leaves_fsck_invalid() {
    let volume = unique_path("volume");
    let first = unique_path("first");
    let second = unique_path("second");
    let replacement = unique_path("replacement");

    make_test_volume(&volume);
    let shared = br#"{"claim_id":"SHARED","statement":"same initial payload"}"#;
    fs::write(&first, shared).unwrap();
    fs::write(&second, shared).unwrap();
    ingest_uri(&volume, &first, "docs/a.json");
    ingest_uri(&volume, &second, "docs/b.json");

    let before = FsckOptions { target: &volume, repair: false, verbose: false };
    assert!(verify_volume(&before).unwrap(), "control volume should pass fsck before replacement");

    fs::write(&replacement, br#"{"claim_id":"REPLACED","statement":"new accepted payload"}"#).unwrap();
    ingest_uri(&volume, &replacement, "docs/a.json");

    // Characterization of the current defect: an old active RAG edge can
    // retain the replaced stalk ID, which is no longer in the active tree.
    let after = FsckOptions { target: &volume, repair: false, verbose: false };
    assert!(
        !verify_volume(&after).unwrap(),
        "current implementation is expected to expose the stale RAG endpoint"
    );

    fs::remove_file(volume).unwrap();
    fs::remove_file(first).unwrap();
    fs::remove_file(second).unwrap();
    fs::remove_file(replacement).unwrap();
}

#[test]
fn characterization_same_uri_quarantine_candidates_collide_on_export() {
    let volume = unique_path("volume");
    let first = unique_path("first");
    let second = unique_path("second");
    let output = unique_path("output");

    make_test_volume(&volume);
    fs::write(&first, b"{invalid first json").unwrap();
    fs::write(&second, b"{invalid second json").unwrap();
    ingest_uri(&volume, &first, "quarantine/candidate.json");
    ingest_uri(&volume, &second, "quarantine/candidate.json");

    let fsck = FsckOptions { target: &volume, repair: false, verbose: false };
    assert!(verify_volume(&fsck).unwrap(), "quarantine-only control volume should pass fsck");

    let extract = ExtractOptions {
        target: &volume,
        out_dir: &output,
        prefix: None,
        include_quarantine: true,
        verbose: false,
    };
    // Both records have the same URI and the extractor has no version-aware
    // destination scheme. It refuses to overwrite the first exported file.
    assert!(
        !extract_from_volume(&extract).unwrap(),
        "current implementation is expected to report a same-URI export collision"
    );

    fs::remove_file(volume).unwrap();
    fs::remove_file(first).unwrap();
    fs::remove_file(second).unwrap();
    fs::remove_dir_all(output).unwrap();
}
