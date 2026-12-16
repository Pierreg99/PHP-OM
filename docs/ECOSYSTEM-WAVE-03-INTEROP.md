# Wave 03 reconciliation: exported ABI and wire probe

Base 3b88c9b12de7db2317a590017506b2bc8bf08ff3. Original PR #1 merged before this mission. Existing project-specific implementation preserved (PHP AST/parser and token spans; Runtime bytecode verifier and encoder). Wave 02 CI successful on Linux, Windows, macOS (original job steps inspected). Latest historical project CI also successful.

New: isolated cdylib wrapper around existing ABI version function, C header, bounded binary stdin/stdout probe, Python standard-library dynamic symbol and negative frame regression. No pointers, network, shell, or privileged execution in wrapper. Test execution pending on new PR; local rustc/cargo unavailable. Cross-repository producer/consumer orchestration in Runtimes-OM. Native full IPC/auth, Android/iOS/WASM, installer and full platform acceptance remain open. No merge or paid service requested.

DE: Quellcode erweitert, Abnahme nur nach tatsächlichem CI-Nachweis. Phase 05/ABI partiell; alte Roadmap nicht pauschal abgehakt.
