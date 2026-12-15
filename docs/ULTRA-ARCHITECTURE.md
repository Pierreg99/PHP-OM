# ULTRA architecture / Architektur

Independent source implementation, Rust standard library only. PHP as a behavioral reference (future differential tests), not linked runtime. New explicit modes share an AST and tree evaluator. Legacy execute() remains unchanged for regression stability.

| Module | Scope | Status |
|---|---|---|
| Lexer | tokens and byte spans | MVP authored |
| Parser | grammar and AST | MVP authored |
| Types | checked integers and literal strings | MVP authored |
| Compiler | IR and bytecode | planned |
| VM | verified stack machine | planned |
| JIT | native generation W^X | planned |
| Memory | heap accounting and GC | planned |
| Async | scheduler and cancellation | planned |
| StdLib | portable library | planned |
| Web | HTTP and FastCGI | planned |
| Database | SQL adapters | planned |
| Security | capabilities and limits | partial limits only |
| Packages | resolver and lockfile | planned |
| Composer | compatibility adapter | planned |
| Debug | debugger and profiler | planned |
| Studio | desktop interface | planned |
| SDK | extension contracts | planned |
| Native | desktop/mobile/WASM | planned |
| Bridge | Omega wire and adapters | existing codec only |
| Masterclass | DE/EN curriculum | intro authored |

Six proposed edition profiles: Lite (core), Web (HTTP), Server (async/database), Developer (SDK/Studio), Secure (restrictive capabilities), Ultra (all accepted modules). No edition released.

DE: PHP-Teilmenge und OMEGA-Nativmodus teilen sich einen AST-Interpreter. Compiler, VM, JIT, GC und native Adapter bleiben offen. Keine Betriebssystem- oder Netzwerkaktionen durch Sprachprogramme in Wave 03. Der Wire-Codec ist kein authentifizierter Transport. Integration mit OmegaMPP, Runtimes-OM, Orion, React-OM und CPG erst nach versionierten Verträgen und Tests.
