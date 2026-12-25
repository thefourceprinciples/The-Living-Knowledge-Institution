# CUCFS reconstruction candidates

These files are recovered source candidates with explicit provenance. They are not the canonical implementation.

See [core module reconstruction status](STATUS.md) for source origins, completeness, known risks, and promotion gates.

- `layout-v2.rs.candidate`: complete v2 layout source block.
- `btree-v2.rs.candidate`: complete v2 B+ tree source block.
- `policy-v2.1.fragment.txt`: incomplete v2.1 policy fragment, retained for reconstruction only.

Do not rename candidate files to `.rs`, wire them into a crate, or claim they compile until compatibility review and CI establish that.

- `compression-v2.1.rs.candidate`, `policy-v2.1.rs.candidate`, `mkfs-v2.1.rs.candidate`, `fsck-v2.1.rs.candidate`, `extract-v2.1.rs.candidate`, and `main-v2.1.rs.candidate`: recovered v2.1 bootstrap here-doc candidates.
- `ingest-v2.1.fragment.txt`: transcript-contaminated ingest fragment; not compilable source.
- `ingest-v2.1-policy-aware.fragment.txt`: independent 270-line policy-aware ingest submission, ending mid-function; fragment only.

- `ingest-v2.rs.candidate`: recovered complete v2.0 ingest submission; historical source only, not compiled, and not compatible by assumption with the v2.1 module set.
