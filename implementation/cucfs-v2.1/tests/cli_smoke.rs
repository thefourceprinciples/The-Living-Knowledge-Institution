use std::fs;
use std::process::{Command, Output};

use uuid::Uuid;

fn cucfs(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cucfs"))
        .args(args)
        .output()
        .expect("failed to launch cucfs binary")
}

fn assert_success(output: Output, command: &str) {
    assert!(
        output.status.success(),
        "{command} failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn executable_help_and_mount_safety_are_enforced() {
    let help = cucfs(&["help"]);
    assert_success(help, "cucfs help");

    let mount = cucfs(&["mount"]);
    assert!(!mount.status.success(), "mount must remain disabled");
    assert!(
        String::from_utf8_lossy(&mount.stderr).contains("mount is disabled"),
        "mount refusal should explain why it is disabled"
    );
}

#[test]
fn executable_runs_format_ingest_fsck_and_extract_round_trip() {
    let root = std::env::temp_dir().join(format!("cucfs-cli-{}", Uuid::new_v4().simple()));
    fs::create_dir(&root).expect("create temporary test directory");

    let image = root.join("test.cucfs");
    let source = root.join("payload.json");
    let output = root.join("restored");
    let payload = br#"{ "claim_id": "CLI-E2E-001", "statement": "executable round trip" }"#;
    fs::write(&source, payload).expect("write source payload");

    let image_arg = image.to_string_lossy().into_owned();
    let source_arg = source.to_string_lossy().into_owned();
    let output_arg = output.to_string_lossy().into_owned();

    assert_success(
        cucfs(&["mkfs", &image_arg, "256K", "--label", "CLI_TEST"]),
        "cucfs mkfs",
    );
    assert_success(
        cucfs(&["ingest", &image_arg, &source_arg, "--uri-prefix", "docs/payload.json", "--min-rho", "-1"]),
        "cucfs ingest",
    );
    assert_success(cucfs(&["fsck", &image_arg]), "cucfs fsck");
    assert_success(
        cucfs(&["extract", &image_arg, &output_arg, "--prefix", "docs"]),
        "cucfs extract",
    );

    assert_eq!(
        fs::read(output.join("docs/payload.json")).expect("read extracted payload"),
        payload
    );

    fs::remove_dir_all(root).expect("remove temporary test directory");
}
