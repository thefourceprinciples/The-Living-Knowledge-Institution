# Mission runtime: lifecycle prototype

This is a local, single-writer lifecycle primitive, not an autonomous agent.
It does not schedule work, call providers, execute tasks, authenticate mandates,
or grant authority. The caller is responsible for authorizing all operations.

## States

- ready: advance acknowledges one externally completed task.
- held: only resume is permitted.
- completed: terminal.

Create a mission with an identifier, mandate description and nonempty unique
task names. Save and load checkpoints using the Python API. Invalid input or
transitions raise ValueError. Checkpoint replacement is atomic on a local
filesystem; concurrent writers and power-loss durability are not guaranteed.
Do not treat a checkpoint as authenticated evidence.

## Next integration gate

Before connecting real execution, define an approved mandate contract, scoped
capabilities, durable task receipts and provenance, authorization for resume,
resource budgets, cancellation, concurrency and crash recovery. Connect one
bounded Hoshi research task through an adapter, with independent verification
and a human review gate. No automatic promotion of claims or self-expansion
of permissions is permitted.

This prototype does not modify the Charter or existing record contracts.
Run tests from this directory with python -m unittest -v.
