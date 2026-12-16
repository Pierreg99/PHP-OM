# Masterclass DE/EN — lesson 01

## English
Build with Rust stable: cargo test --locked --all-targets. Run the examples in the README. Expected output 42 (not yet verified for Wave 03). Trace source → byte-spanned tokens → AST → bounded evaluator. Functions accept positional arguments and a single return expression. Variables live in an isolated call environment. Try an undefined name, a wrong argument count, and an overflowing multiplication: each must fail with the appropriate Fault.

## Deutsch
Baue mit Rust stable: cargo test --locked --all-targets. Führe die README-Beispiele aus. Erwartet: 42 (Wave 03 noch nicht verifiziert). Verfolge Quelltext → Tokens mit Bytepositionen → AST → begrenzter Interpreter. Funktionen akzeptieren Positionsargumente und einen Rückgabeausdruck; Aufrufe besitzen eigene Variablenumgebungen. Teste unbekannte Namen, falsche Argumentanzahl und Ganzzahlüberläufe.

Next / Weiter: PHP reference fixtures, types, arrays, control flow, then bytecode VM. No compatibility or performance promise.
