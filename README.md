# PHP-OM ULTRA

![PHP-OM ULTRA: independent experimental language engine](assets/omega.svg)

[Start / Einstieg](docs/MASTERCLASS.md) · [100 phases](docs/ROADMAP-100.md) · [Architecture](docs/ULTRA-ARCHITECTURE.md) · [Evidence / Nachweise](docs/WAVE-03.md) · [CI](https://github.com/Pierreg99/PHP-OM/actions) · [Draft PR #4](https://github.com/Pierreg99/PHP-OM/pull/4)

Independent Rust language implementation, no Zend Engine dependency. **Experimental:** not a drop-in PHP replacement.
Eigenständige Rust-Sprachengine ohne Zend Engine. Noch kein PHP-Ersatz für Produktion.

## OMEGA delivery cockpit / Entwicklungszentrale

[![PROGRESS — Fortschritt / Evidence](assets/cockpit/progress.svg)](docs/PROGRESS.md) [![ROADMAP — 50 Phasen / Phases](assets/cockpit/roadmap.svg)](docs/ROADMAP-50.md) [![PLAN — Etappen / Delivery](assets/cockpit/plan.svg)](docs/DELIVERY-PLAN.md)

[![HANDOFF — Entwicklung / Resume](assets/cockpit/handoff.svg)](docs/COCKPIT-HANDOFF.md) [![HANDOVER — Betrieb / Runbook](assets/cockpit/handover.svg)](docs/COCKPIT-HANDOVER.md) [![ARCHITECTURE — System / Architektur](assets/cockpit/architecture.svg)](docs/ARCHITECTURE.md)

[PROGRESS](docs/PROGRESS.md) · [ROADMAP](docs/ROADMAP-50.md) · [PLAN](docs/DELIVERY-PLAN.md) · [HANDOFF](docs/COCKPIT-HANDOFF.md) · [HANDOVER](docs/COCKPIT-HANDOVER.md) · [ARCHITECTURE](docs/ARCHITECTURE.md)

**Evidence snapshot / Nachweisstand — 2026-12-16:** [Wave 04 CI](https://github.com/Pierreg99/PHP-OM/actions/runs/49796391994) reports 3/3 desktop jobs passed at `8bffb13`; [federation](https://github.com/Pierreg99/Runtimes-OM/actions/runs/49796422180) reports 12/12 authenticated HELLO pairs on Linux. Experimental; no production release. [Progress and scope](docs/PROGRESS.md) · [Review draft #4](https://github.com/Pierreg99/PHP-OM/pull/4).


## Quick start / Schnellstart

```sh
cargo test --locked --all-targets
printf '%s' '<?php function twice($x){return $x*2;} echo twice(21);' | cargo run --locked -- --php-subset
printf '%s' 'fn twice(x){return x*2;} let n=21; print twice(n);' | cargo run --locked -- --omega
```

Expected / Erwartet: 42. Default CLI remains legacy Wave 01. Wave 03/04 CI evidence is linked below; subset compatibility only.

## Federation / Verbund

[OmegaMPP](https://github.com/Pierreg99/MPP-OM) · [Runtimes-OM](https://github.com/Pierreg99/Runtimes-OM) · [Orion](https://github.com/Pierreg99/Orion-Electron-Alternative) · [React-OM](https://github.com/Pierreg99/React-OM) · [CPG](https://github.com/Pierreg99/CryoPG-Programminglanguage)

Integration is planned, not operational. Existing [wire specification](docs/WIRE-V1.md) is not authenticated transport.

## Editions / Editionen

Lite · Web · Server · Developer · Secure · Ultra — planned distribution profiles, not released packages.

## Wave 04 — AST & bytecode VM (experimental)

```sh
printf '%s' '<?php $n=3; while ($n) {echo $n; $n=$n-1;}' | cargo run --locked -- --php-vm
PHP_OM_ORACLE=1 cargo test --locked --test differential live_php_oracle -- --nocapture
```
Expected: 321. [Wave 04 evidence / Nachweise](docs/WAVE-04.md). PHP is a test oracle only; no Zend Engine dependency in runtime. Historical Wave 04 federation CI passed; see progress for the exact revision.
