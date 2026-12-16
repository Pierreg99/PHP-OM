# 50 prioritized phases / 50 priorisierte Phasen

Status V = verified for the stated bounded scope; P = partial; A = authored, not tested; C = CI configured, not verified; O = open. No phase accepted without evidence. Sequence is dependency-first; only one bounded wave at a time.

| ID | Deliverable | Status | Acceptance evidence |
|---|---|---|---|
| PH-01 | Core baseline | V | Runnable core baseline demonstration and relevant positive/negative tests at pinned commit |
| PH-02 | Frame codec | V | Runnable frame codec demonstration and relevant positive/negative tests at pinned commit |
| PH-03 | Lexer foundation | V | Runnable lexer foundation demonstration and relevant positive/negative tests at pinned commit |
| PH-04 | Desktop CI | V | Successful Linux/Windows/macOS jobs at same commit |
| PH-05 | Protocol interoperability | V | Runnable protocol interoperability demonstration and relevant positive/negative tests at pinned commit |
| PH-06 | Token spans | V | Runnable token spans demonstration and relevant positive/negative tests at pinned commit |
| PH-07 | Expression parser | V | Runnable expression parser demonstration and relevant positive/negative tests at pinned commit |
| PH-08 | AST | V | Runnable ast demonstration and relevant positive/negative tests at pinned commit |
| PH-09 | Precedence | O | Runnable precedence demonstration and relevant positive/negative tests at pinned commit |
| PH-10 | Integer semantics | O | Runnable integer semantics demonstration and relevant positive/negative tests at pinned commit |
| PH-11 | Float semantics | O | Runnable float semantics demonstration and relevant positive/negative tests at pinned commit |
| PH-12 | String escaping | O | Runnable string escaping demonstration and relevant positive/negative tests at pinned commit |
| PH-13 | Boolean and null | O | Runnable boolean and null demonstration and relevant positive/negative tests at pinned commit |
| PH-14 | Variables | O | Runnable variables demonstration and relevant positive/negative tests at pinned commit |
| PH-15 | Assignment | O | Runnable assignment demonstration and relevant positive/negative tests at pinned commit |
| PH-16 | Arrays | O | Runnable arrays demonstration and relevant positive/negative tests at pinned commit |
| PH-17 | Associative arrays | O | Runnable associative arrays demonstration and relevant positive/negative tests at pinned commit |
| PH-18 | Conditionals | O | Runnable conditionals demonstration and relevant positive/negative tests at pinned commit |
| PH-19 | Loops | O | Runnable loops demonstration and relevant positive/negative tests at pinned commit |
| PH-20 | Functions | O | Runnable functions demonstration and relevant positive/negative tests at pinned commit |
| PH-21 | Scope | O | Runnable scope demonstration and relevant positive/negative tests at pinned commit |
| PH-22 | References | O | Runnable references demonstration and relevant positive/negative tests at pinned commit |
| PH-23 | Classes | O | Runnable classes demonstration and relevant positive/negative tests at pinned commit |
| PH-24 | Inheritance | O | Runnable inheritance demonstration and relevant positive/negative tests at pinned commit |
| PH-25 | Interfaces | O | Runnable interfaces demonstration and relevant positive/negative tests at pinned commit |
| PH-26 | Exceptions | O | Runnable exceptions demonstration and relevant positive/negative tests at pinned commit |
| PH-27 | Namespaces | O | Runnable namespaces demonstration and relevant positive/negative tests at pinned commit |
| PH-28 | Autoloading | O | Runnable autoloading demonstration and relevant positive/negative tests at pinned commit |
| PH-29 | Standard library | O | Runnable standard library demonstration and relevant positive/negative tests at pinned commit |
| PH-30 | Filesystem capability | O | Runnable filesystem capability demonstration and relevant positive/negative tests at pinned commit |
| PH-31 | Network capability | O | Runnable network capability demonstration and relevant positive/negative tests at pinned commit |
| PH-32 | Extension ABI | O | Runnable extension abi demonstration and relevant positive/negative tests at pinned commit |
| PH-33 | Bytecode lowering | O | Runnable bytecode lowering demonstration and relevant positive/negative tests at pinned commit |
| PH-34 | Runtime adapter | O | Runnable runtime adapter demonstration and relevant positive/negative tests at pinned commit |
| PH-35 | Memory accounting | O | Runnable memory accounting demonstration and relevant positive/negative tests at pinned commit |
| PH-36 | Execution limits | O | Runnable execution limits demonstration and relevant positive/negative tests at pinned commit |
| PH-37 | Differential fixtures | O | Runnable differential fixtures demonstration and relevant positive/negative tests at pinned commit |
| PH-38 | PHP compatibility matrix | O | Runnable php compatibility matrix demonstration and relevant positive/negative tests at pinned commit |
| PH-39 | CLI files | O | Runnable cli files demonstration and relevant positive/negative tests at pinned commit |
| PH-40 | REPL | O | Runnable repl demonstration and relevant positive/negative tests at pinned commit |
| PH-41 | FastCGI adapter | O | Runnable fastcgi adapter demonstration and relevant positive/negative tests at pinned commit |
| PH-42 | Studio shell | O | Runnable studio shell demonstration and relevant positive/negative tests at pinned commit |
| PH-43 | Debugger | O | Runnable debugger demonstration and relevant positive/negative tests at pinned commit |
| PH-44 | Package resolver | O | Runnable package resolver demonstration and relevant positive/negative tests at pinned commit |
| PH-45 | Windows package | O | Runnable windows package demonstration and relevant positive/negative tests at pinned commit |
| PH-46 | Linux package | O | Runnable linux package demonstration and relevant positive/negative tests at pinned commit |
| PH-47 | macOS package | O | Runnable macos package demonstration and relevant positive/negative tests at pinned commit |
| PH-48 | Mobile adapters | O | Runnable mobile adapters demonstration and relevant positive/negative tests at pinned commit |
| PH-49 | WASM build | O | Runnable wasm build demonstration and relevant positive/negative tests at pinned commit |
| PH-50 | Release acceptance | O | Runnable release acceptance demonstration and relevant positive/negative tests at pinned commit |

Wave 03 evidence: run 49785162444, 28 Linux Rust tests; 3/3 desktop ABI jobs; 12/12 directed HELLO pairs in Runtime run 49785184817. V for bounded core baseline, frame, CI, HELLO interoperability, lexer/token spans/AST/parser subset only; full production/security/native coverage not implied. Wave 04 new SDK pending.
