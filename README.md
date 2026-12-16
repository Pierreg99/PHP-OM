# PHP-OM ULTRA

![PHP-OM ULTRA: independent experimental language engine](assets/omega.svg)

[Start / Einstieg](docs/MASTERCLASS.md) · [100 phases](docs/ROADMAP-100.md) · [Architecture](docs/ULTRA-ARCHITECTURE.md) · [Evidence / Nachweise](docs/WAVE-03.md) · [CI](https://github.com/Pierreg99/PHP-OM/actions) · [Draft PR](https://github.com/Pierreg99/PHP-OM/pull/1)

Independent Rust language implementation, no Zend Engine dependency. **Experimental:** not a drop-in PHP replacement.
Eigenständige Rust-Sprachengine ohne Zend Engine. Noch kein PHP-Ersatz für Produktion.

## Quick start / Schnellstart

```sh
cargo test --locked --all-targets
printf '%s' '<?php function twice($x){return $x*2;} echo twice(21);' | cargo run --locked -- --php-subset
printf '%s' 'fn twice(x){return x*2;} let n=21; print twice(n);' | cargo run --locked -- --omega
```

Expected / Erwartet: 42. Default CLI remains legacy Wave 01. New modes pending verification.

## Federation / Verbund

[OmegaMPP](https://github.com/Pierreg99/OmegaMPP) · [Runtimes-OM](https://github.com/Pierreg99/Runtimes-OM) · [Orion](https://github.com/Pierreg99/Orion-Electron-Alternative) · [React-OM](https://github.com/Pierreg99/React-OM) · [CPG](https://github.com/Pierreg99/CryoPG-Programminglanguage)

Integration is planned, not operational. Existing [wire specification](docs/WIRE-V1.md) is not authenticated transport.

## Editions / Editionen

Lite · Web · Server · Developer · Secure · Ultra — planned distribution profiles, not released packages.

## Wave 04 — AST & bytecode VM (experimental)

```sh
printf '%s' '<?php $n=3; while ($n) {echo $n; $n=$n-1;}' | cargo run --locked -- --php-vm
PHP_OM_ORACLE=1 cargo test --locked --test differential live_php_oracle -- --nocapture
```
Expected: 321. [Wave 04 evidence / Nachweise](docs/WAVE-04.md). PHP is a test oracle only; no Zend Engine dependency in runtime. New CI acceptance pending.
