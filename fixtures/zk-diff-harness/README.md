# fixtures

Captured by script, never by hand (docs/CONVENTIONS.md). Nothing is committed at scaffold time except this file and the provenance format. Contents allowed here: synthetic witnesses, proofs, VKs, public inputs, tool `--help` text. Not allowed: keys, mainnet data, third-party source.

Planned directories (tickets): `toolchain-help/` (ZKD-003), `register/` (ZKD-006), `witnesses/` (ZKD-005/014), `proofs/` manifest (ZKD-015), `report-golden/` (ZKD-013).

Capture script stub: `scripts/capture-register.sh` is created by ZKD-006. Until then no fixture exists; tests that need one are `#[ignore]`d with a pointer to the ticket.

See `PROVENANCE-FORMAT.md` for the required `<name>.provenance.json`.
