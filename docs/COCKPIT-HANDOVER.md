# Handover / Betrieb und Wartung

Maintainer owns acceptance, secrets, release and rollback. This is a development preview, not production operations.

## Runbook
- Fetch branch and record exact commit. Read [architecture](ARCHITECTURE.md) and [progress](PROGRESS.md).
- Run `cargo test --locked --all-targets` and `cargo build --locked` from repository root; `python tools/verify_abi.py` for scalar C ABI and wire probe. Then run `python tools/test_omega_ipc.py`. 
- Review actual CI logs; record exact SHA, OS, failed step, exit code and scope. No automatic retry of unrelated jobs.
- Stop on failure; revert only scoped feature/docs commit in own branch. Preserve history and existing PRs.

## Known gaps
Trusted local reference transport is not encrypted, not OS identity attestation or sandbox. Native mobile/WASM, OS credential IPC, installer signing and release acceptance remain open. No assumed license grant. Do not copy private data or secrets to public repositories.

## Maintenance
Refresh [progress](PROGRESS.md), [plan](DELIVERY-PLAN.md) and [handoff](COCKPIT-HANDOFF.md) after evidence changes. No credentials in docs. Explicit maintainer approval before publishing.

DE: Betrieb erst nach dokumentierter Abnahme; Wiederherstellung über gezielten Revert, niemals erzwungenes main-Update.
