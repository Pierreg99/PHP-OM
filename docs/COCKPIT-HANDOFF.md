# Handoff / Entwicklungsübergabe

Task: PH-COCKPIT-20261216. Goal: docs navigation and evidence-preserving resume. Owner role: repository maintainer; next owner: core/CI reviewer (not assigned to an agent).

Source ref: `8bffb136fa5126bde1a11bdc2f2973f94ff3f680`. Target ref: [draft #4](https://github.com/Pierreg99/PHP-OM/pull/4), branch `omega/wave-04-auth-ipc`; resolve final head from PR (self-referential commit hash intentionally omitted). Evidence ref: `8bffb136fa5126bde1a11bdc2f2973f94ff3f680`, [CI](https://github.com/Pierreg99/PHP-OM/actions/runs/49796391994).

Allowed paths: README.md, assets/cockpit/*.svg, docs/PROGRESS.md, docs/DELIVERY-PLAN.md, docs/COCKPIT-HANDOFF.md, docs/COCKPIT-HANDOVER.md, docs/COCKPIT-AUDIT.md. No source, dependency or workflow changes in this patch.

Acceptance: all six CTA destinations and assets exist; meaningful alt and text fallback; no executable SVG; source ref and evidence match; preserve prior instructions. Browser rendering and exact new head CI NOT_RUN unless separately evidenced. [Plan](DELIVERY-PLAN.md) · [Progress](PROGRESS.md).

Next: Expand measured PHP semantics and differential fixtures; AST/VM parity; FastCGI adapter and bounded SDK; studio and packages. Before code work fetch current main and open PRs, inspect conflict/diff, preserve prior tests, use a bounded feature branch and draft PR. Rollback: revert documentation commit on its own branch (do not reset or force-push main). No merge, release or spending authorization implied.

DE: Übergabe ist dokumentiert; kein autonomer Empfänger oder externer Lauf behauptet.
