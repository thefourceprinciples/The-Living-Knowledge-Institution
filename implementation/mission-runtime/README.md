# LKI mission runtime — local integration prototype

This is a single-writer, local prototype, not a deployed autonomous agent.
It does not authenticate mandates, execute model calls, schedule itself,
invoke the kernel, publish records, or grant review authority.

## Demonstrated path

1. Create a one-task mandate for importing a supplied Hoshi Almanac synthesis.
2. Supply an entry with id, topic and synthesis as JSON.
3. Tick the queue to import matching topics as provisional material.
4. Inspect the receipt and local digest, or hold/resume before execution.
5. Generate a read-only HTML steward console.

From this directory:

```sh
python steward_console.py create demo "Example topic"
```

Place a JSON object such as the following in
`missions/demo.mission.json.input.json`:

```json
{"id":"example-1","topic":"Example topic","synthesis":"Example draft."}
```

```sh
python steward_console.py tick
python steward_console.py console console.html
python -m unittest -v
```

Open console.html in a browser. A tick handles at most one input per ready
mission. It is not a background scheduler. The input is supplied locally;
the Hoshi label is not authenticated. Digests detect mismatches but are not
signatures, evidence of truth, or protection against a writer changing both
content and digest. All results remain provisional and pending review.

## Remaining gates

- Adopt and authenticate mandate, capability, budget and receipt contracts.
- Integrate a real Hoshi producer through an approved, bounded adapter.
- Add independent kernel checks with pinned versions and scoped results.
- Reconcile LKI envelope identity and Garden persistence with existing contracts.
- Implement durable scheduling, concurrency control, crash reconciliation,
  cancellation, resource accounting and operator authorization.
- Integrate the console into Lumen and test end-to-end before deployment.

A crash after receipt creation but before checkpoint update requires manual
reconciliation. Local checkpoint replacement is atomic, not a transactional
multi-file commit. No automatic promotion or permission expansion is allowed.
