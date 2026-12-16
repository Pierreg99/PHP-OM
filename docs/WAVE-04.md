# Wave 04 / Nachweise

Baseline c342fe97ff4e4c72e13a747df4315f27680f6b75, draft PR #2. CI [49453597065](https://github.com/Pierreg99/PHP-OM/actions/runs/49453597065): Linux job 152232900771, macOS 152232901154, Windows 152232901188; all test/build steps successful, each log explicitly records 18 passed / 0 failed on Rust 1.100.1 (20ddd0171). No baseline repair necessary. These receipts are historical, not proof for new HEAD.

Local reference-only execution: PHP 8.4.24 CLI with -n, each fixture exit 0 and stderr empty. Rust compiler unavailable locally; no new PHP-OM execution claimed.
| fixture | reference stdout |
|---|---|
| arithmetic | `14` |
| function | `42` |
| float | `3.75` |
| boolean-null | `1` |
| array | `8` |
| branch | `42` |
| loop | `321` |

New source: finite decimal floats and mixed numeric arithmetic, booleans/null, immutable packed arrays and integer reads, if/else, while, shared truth/output semantics, typed in-memory instructions, AST lowering, stack VM, function call frames and shared fuel. Explicit VM CLI flags; legacy and old CLI remain. Six new test functions (24 total defined): two VM unit tests, four integration tests. Live oracle test opt-in on existing Linux CI job (no installation or extra runner); other jobs execute golden and parity fixtures. Missing PHP on Linux is a visible failure, not a pass. PHP version printed per run; no version pin enforced yet. New CI NOT_RUN at authoring.

Scope: no associative keys, array mutation, general comparisons, string coercion, exponent notation, full PHP float formatting/overflow semantics, nested declarations, complete PHP byte strings, bytecode serialization/loader/static verifier, JIT, or GC. AST and VM fuel/depth count different operations; exact failure parity not promised for all limit boundaries. Rc arrays are immutable and may retain memory; no complete memory quota or OS sandbox. No PHP execution dependency except test oracle. No merge or paid service requested.

DE: 16 bisherige MVP-Phasen auf dem alten Commit verifiziert; 13 weitere Teilphasen bearbeitet, 71 offen. Keine vollständige PHP-Kompatibilität. Neue Tests noch nicht abgenommen.
