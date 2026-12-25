# CUCFS reconstruction candidates

These files are recovered source candidates with explicit provenance. They are not the canonical implementation.

See [core module reconstruction status](STATUS.md) for source origins, completeness, known risks, and promotion gates.

- `layout-v2.rs.candidate`: complete v2 layout source block.
- `btree-v2.rs.candidate`: complete v2 B+ tree source block.
- `policy-v2.1.fragment.txt`: incomplete v2.1 policy fragment, retained for reconstruction only.

Do not rename candidate files to `.rs`, wire them into a crate, or claim they compile until compatibility review and CI establish that.
