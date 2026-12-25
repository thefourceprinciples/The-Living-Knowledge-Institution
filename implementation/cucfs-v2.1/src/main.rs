//! CUCFS v2.1 command-line interface.
//!
//! Mounting is intentionally disabled. The recovered FUSE daemon is only a
//! directory skeleton and must not be presented as a working filesystem.

use std::path::Path;

use cucfs_v2_1::{
    extract::{extract_from_volume, ExtractOptions},
    fsck::{verify_volume, FsckOptions},
    ingest::{ingest_into_volume, IngestOptions},
    mkfs::{format_volume, MkfsOptions},
};

const DEFAULT_LABEL: &str = "GARDEN_V2";

fn usage() -> &'static str {
    "CUCFS v2.1

USAGE:
  cucfs mkfs <image> <size> [--label LABEL] [--overwrite]
  cucfs ingest <image> <source> [--recursive] [--lock] [--uri-prefix URI] [--min-rho VALUE]
  cucfs fsck <image> [--repair] [--verbose]
  cucfs extract <image> <output-directory> [--prefix URI] [--include-quarantine] [--verbose]
  cucfs help

SIZE:
  Integer byte count or binary suffix K, M, G (also KB/MB/GB or KiB/MiB/GiB).

NOTES:
  mkfs refuses to replace an existing image unless --overwrite is supplied.
  mount is disabled until a complete, tested FUSE implementation exists."
}

fn parse_human_size(value: &str) -> Result<u64, String> {
    let upper = value.trim().to_ascii_uppercase();
    let units = [
        ("GIB", 1024_u64.pow(3)),
        ("GB", 1024_u64.pow(3)),
        ("G", 1024_u64.pow(3)),
        ("MIB", 1024_u64.pow(2)),
        ("MB", 1024_u64.pow(2)),
        ("M", 1024_u64.pow(2)),
        ("KIB", 1024_u64),
        ("KB", 1024_u64),
        ("K", 1024_u64),
        ("B", 1_u64),
    ];

    let (digits, multiplier) = units.iter()
        .find_map(|(suffix, multiplier)| {
            upper.strip_suffix(suffix).map(|digits| (digits, *multiplier))
        })
        .unwrap_or((upper.as_str(), 1));

    let number = digits.trim().parse::<u64>()
        .map_err(|error| format!("Invalid size '{value}': {error}"))?;
    if number == 0 {
        return Err("Size must be greater than zero".into());
    }
    number.checked_mul(multiplier)
        .ok_or_else(|| format!("Size '{value}' overflows u64"))
}

fn required<'a>(args: &'a [String], index: usize, usage_text: &str) -> Result<&'a str, String> {
    args.get(index).map(String::as_str)
        .ok_or_else(|| usage_text.to_string())
}

fn next_value(args: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    *index += 1;
    let value = args.get(*index)
        .ok_or_else(|| format!("{flag} requires a value"))?;
    *index += 1;
    Ok(value.clone())
}

fn run_mkfs(args: &[String]) -> Result<(), String> {
    let target = Path::new(required(args, 2, "mkfs requires an image path")?);
    let size_bytes = parse_human_size(required(args, 3, "mkfs requires an image size")?)?;
    let mut label = DEFAULT_LABEL.to_string();
    let mut overwrite_existing = false;
    let mut index = 4;

    while index < args.len() {
        match args[index].as_str() {
            "--overwrite" => {
                overwrite_existing = true;
                index += 1;
            }
            "--label" => label = next_value(args, &mut index, "--label")?,
            other => return Err(format!("Unknown mkfs option: {other}")),
        }
    }

    let options = MkfsOptions {
        target,
        size_bytes: Some(size_bytes),
        label: &label,
        drift_gate_max: 0.150,
        aperture_c_open: 0.850,
        aperture_c_hold: 0.700,
        k_compat: 1.000,
        lambda_cost: 0.100,
        overwrite_existing,
    };
    format_volume(&options).map_err(|error| format!("mkfs failed: {error}"))
}

fn run_ingest(args: &[String]) -> Result<(), String> {
    let target = Path::new(required(args, 2, "ingest requires an image path")?);
    let source = Path::new(required(args, 3, "ingest requires a source path")?);
    let mut recursive = false;
    let mut lock = false;
    let mut uri_prefix = None;
    let mut min_rho = 0.75_f32;
    let mut index = 4;

    while index < args.len() {
        match args[index].as_str() {
            "--recursive" | "-r" => {
                recursive = true;
                index += 1;
            }
            "--lock" => {
                lock = true;
                index += 1;
            }
            "--uri-prefix" => {
                uri_prefix = Some(next_value(args, &mut index, "--uri-prefix")?);
            }
            "--min-rho" => {
                let value = next_value(args, &mut index, "--min-rho")?;
                min_rho = value.parse::<f32>()
                    .map_err(|error| format!("Invalid --min-rho value: {error}"))?;
                if !min_rho.is_finite() || !(-1.0..=1.0).contains(&min_rho) {
                    return Err("--min-rho must be finite and within [-1, 1]".into());
                }
            }
            other => return Err(format!("Unknown ingest option: {other}")),
        }
    }

    let options = IngestOptions {
        target,
        source,
        uri_prefix: uri_prefix.as_deref(),
        recursive,
        lock,
        min_rho,
    };
    ingest_into_volume(&options).map_err(|error| format!("ingest failed: {error}"))
}

fn run_fsck(args: &[String]) -> Result<(), String> {
    let target = Path::new(required(args, 2, "fsck requires an image path")?);
    let mut repair = false;
    let mut verbose = false;

    for option in args.iter().skip(3) {
        match option.as_str() {
            "--repair" => repair = true,
            "--verbose" | "-v" => verbose = true,
            other => return Err(format!("Unknown fsck option: {other}")),
        }
    }

    let options = FsckOptions { target, repair, verbose };
    if verify_volume(&options).map_err(|error| format!("fsck I/O error: {error}"))? {
        Ok(())
    } else {
        Err("fsck reported an invalid volume".into())
    }
}

fn run_extract(args: &[String]) -> Result<(), String> {
    let target = Path::new(required(args, 2, "extract requires an image path")?);
    let out_dir = Path::new(required(args, 3, "extract requires an output directory")?);
    let mut prefix = None;
    let mut include_quarantine = false;
    let mut verbose = false;
    let mut index = 4;

    while index < args.len() {
        match args[index].as_str() {
            "--prefix" => prefix = Some(next_value(args, &mut index, "--prefix")?),
            "--include-quarantine" => {
                include_quarantine = true;
                index += 1;
            }
            "--verbose" | "-v" => {
                verbose = true;
                index += 1;
            }
            other => return Err(format!("Unknown extract option: {other}")),
        }
    }

    let options = ExtractOptions {
        target,
        out_dir,
        prefix: prefix.as_deref(),
        include_quarantine,
        verbose,
    };
    if extract_from_volume(&options).map_err(|error| format!("extract I/O error: {error}"))? {
        Ok(())
    } else {
        Err("extract completed with one or more failures".into())
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let command = args.get(1).map(String::as_str).unwrap_or("help");
    match command {
        "help" | "--help" | "-h" => {
            println!("{}", usage());
            Ok(())
        }
        "mkfs" => run_mkfs(args),
        "ingest" => run_ingest(args),
        "fsck" => run_fsck(args),
        "extract" => run_extract(args),
        "mount" => Err(
            "mount is disabled: the recovered FUSE daemon is an incomplete placeholder, not a usable filesystem".into()
        ),
        other => Err(format!("Unknown command '{other}'\n\n{}", usage())),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Err(error) = run(&args) {
        eprintln!("Error: {error}\n\n{}", usage());
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_size_parser_uses_checked_binary_units() {
        assert_eq!(parse_human_size("16M").unwrap(), 16 * 1024 * 1024);
        assert_eq!(parse_human_size("2GiB").unwrap(), 2 * 1024 * 1024 * 1024);
        assert_eq!(parse_human_size("4096").unwrap(), 4096);
    }

    #[test]
    fn human_size_parser_rejects_zero_and_overflow() {
        assert!(parse_human_size("0").is_err());
        assert!(parse_human_size("18446744073709551615G").is_err());
        assert!(parse_human_size("not-a-size").is_err());
    }

    #[test]
    fn mount_command_fails_closed_until_fuse_is_real() {
        let args = vec!["cucfs".to_string(), "mount".to_string()];
        assert!(run(&args).unwrap_err().contains("incomplete placeholder"));
    }
}
