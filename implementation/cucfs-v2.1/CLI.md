# CUCFS v2.1 CLI

The current binary exposes four operational commands. Mounting is intentionally disabled because the recovered FUSE daemon is only a directory-listing skeleton; it does not implement file reads, writes, or a usable inode tree.

## Build and test

From the repository root:

```sh
cargo test --locked --manifest-path implementation/cucfs-v2.1/Cargo.toml
cargo build --locked --release --manifest-path implementation/cucfs-v2.1/Cargo.toml
```

The binary is named `cucfs`.

## Format a volume

```sh
cucfs mkfs ./garden.cucfs 256M --label GARDEN --overwrite
```

- Size accepts bytes or binary `K`, `M`, `G`, `KB`, `MB`, `GB`, `KiB`, `MiB`, or `GiB`.
- The size must be a multiple of 4096 bytes and at least 16 blocks.
- Existing images are never replaced unless `--overwrite` is supplied.

## Ingest

```sh
cucfs ingest ./garden.cucfs ./research --recursive --uri-prefix research --min-rho 0.75
```

- `--recursive` walks a source directory.
- `--lock` marks ingested records invariant-locked.
- `--uri-prefix URI` supplies the logical URI prefix.
- `--min-rho VALUE` sets the RAG edge threshold and must be within [-1, 1].

## Verify

```sh
cucfs fsck ./garden.cucfs
cucfs fsck ./garden.cucfs --repair
```

Read-only verification is the default. `--repair` only reconciles primary/backup superblock replicas when one valid copy is available. It does not repair damaged B+ tree pages or payload extents.

## Extract

```sh
cucfs extract ./garden.cucfs ./restored
cucfs extract ./garden.cucfs ./restored --prefix research --include-quarantine
```

Extraction does not overwrite existing files. It rejects unsafe relative paths and symlinked output components. Quarantine records are omitted unless `--include-quarantine` is supplied.

## Mount status

`cucfs mount` deliberately returns an error. The archived FUSE candidate lacks functional lookup/readdir/read/write coverage and is not safe to expose as a filesystem. A real read-only FUSE implementation and its own integration tests are required before mounting can be enabled.

## Safety status

The complete current crate compiles and its unit and round-trip tests pass in GitHub Actions. It is still an integration implementation, not production-certified filesystem software. Do not use it as the sole copy or preservation layer for irreplaceable data.
