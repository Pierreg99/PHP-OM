# PHP-OM ULTRA — 100 prioritized phases / 100 priorisierte Phasen

Evidence ledger: V = Wave 03 bounded MVP verified at c342fe97 (18 tests on each desktop OS); A = Wave 04 authored subset pending CI; O = open. V is historical, not proof for current HEAD. No new phase accepted until pinned tests. Existing ROADMAP-50 retained as historical baseline, this is the expanded plan. Each gate requires positive/negative fixtures and a recorded result on the relevant target.

| Phase | Module / gate | Status |
|---|---|---|
| 001 | Lexer: source bound | V |
| 002 | Lexer: token spans | V |
| 003 | Lexer: ASCII identifiers | V |
| 004 | Lexer: UTF-8 literals | V |
| 005 | Lexer: escape subset | V |
| 006 | Parser: expression grammar | V |
| 007 | Parser: precedence | V |
| 008 | Parser: AST | V |
| 009 | Parser: statement grammar | V |
| 010 | Parser: parse bounds | V |
| 011 | Values: checked integer operations | V |
| 012 | Values: float semantics | A |
| 013 | Values: boolean/null | A |
| 014 | Values: byte strings | O |
| 015 | Values: coercion matrix | O |
| 016 | Variables/functions: assignments | V |
| 017 | Variables/functions: isolated scopes | V |
| 018 | Variables/functions: return-expression functions | V |
| 019 | Variables/functions: arity/duplicates | V |
| 020 | Variables/functions: recursive call bounds | V |
| 021 | Language growth: arrays | A |
| 022 | Language growth: ordered maps | O |
| 023 | Language growth: branches | A |
| 024 | Language growth: loops | A |
| 025 | Language growth: references | O |
| 026 | Objects: classes | O |
| 027 | Objects: interfaces | O |
| 028 | Objects: inheritance | O |
| 029 | Objects: exceptions | O |
| 030 | Objects: namespaces | O |
| 031 | Compiler: IR schema | A |
| 032 | Compiler: AST lowering | A |
| 033 | Compiler: bytecode encoding | O |
| 034 | Compiler: bytecode verification | O |
| 035 | Compiler: optimizer | O |
| 036 | VM: stack machine | A |
| 037 | VM: call frames | A |
| 038 | VM: VM error model | A |
| 039 | VM: interpreter parity | A |
| 040 | VM: execution fuel | A |
| 041 | Memory: heap objects | O |
| 042 | Memory: allocation quotas | O |
| 043 | Memory: tracing GC | O |
| 044 | Memory: cycle fixtures | O |
| 045 | Memory: memory benchmarks | O |
| 046 | JIT: architecture contract | O |
| 047 | JIT: x86_64 backend | O |
| 048 | JIT: ARM64 backend | O |
| 049 | JIT: W^X policy | O |
| 050 | JIT: differential JIT tests | O |
| 051 | Standard library: strings | O |
| 052 | Standard library: collections | O |
| 053 | Standard library: JSON | O |
| 054 | Standard library: time | O |
| 055 | Standard library: math | O |
| 056 | Host capabilities: filesystem | O |
| 057 | Host capabilities: network | O |
| 058 | Host capabilities: crypto | O |
| 059 | Host capabilities: process deny policy | O |
| 060 | Host capabilities: audit logs | O |
| 061 | Async: scheduler | O |
| 062 | Async: timers | O |
| 063 | Async: cancellation | O |
| 064 | Async: async I/O | O |
| 065 | Async: backpressure | O |
| 066 | Web/database: HTTP parser | O |
| 067 | Web/database: HTTP server | O |
| 068 | Web/database: FastCGI | O |
| 069 | Web/database: SQL adapters | O |
| 070 | Web/database: request isolation | O |
| 071 | Compatibility: versioned PHP oracle | O |
| 072 | Compatibility: differential fixtures | A |
| 073 | Compatibility: autoloading | O |
| 074 | Compatibility: Composer resolver | O |
| 075 | Compatibility: framework smoke tests | O |
| 076 | Packages/SDK: package manifest | O |
| 077 | Packages/SDK: dependency resolver | O |
| 078 | Packages/SDK: lockfiles | O |
| 079 | Packages/SDK: extension ABI | O |
| 080 | Packages/SDK: SDK examples | O |
| 081 | Tooling: file CLI | O |
| 082 | Tooling: REPL | O |
| 083 | Tooling: debugger | O |
| 084 | Tooling: profiler | O |
| 085 | Tooling: Studio shell | O |
| 086 | Platforms: Windows package | O |
| 087 | Platforms: Linux package | O |
| 088 | Platforms: macOS package | O |
| 089 | Platforms: Android adapter | O |
| 090 | Platforms: iOS adapter | O |
| 091 | Federation: WASM target | O |
| 092 | Federation: wire parity | O |
| 093 | Federation: OmegaMPP contract | O |
| 094 | Federation: Runtimes-OM contract | O |
| 095 | Federation: Orion/CPG/React adapters | O |
| 096 | Release: six edition manifests | O |
| 097 | Release: DE/EN masterclass | O |
| 098 | Release: SBOM/licensing | O |
| 099 | Release: signed artifacts/rollback | O |
| 100 | Release: independent acceptance | O |
