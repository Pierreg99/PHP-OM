# Architecture / Architektur

## Wave 01
Strict experimental subset: PHP opening tag, one echo statement, signed integer addition or unescaped quoted text.

Strikte experimentelle Teilmenge: PHP-Starttag, ein echo-Statement, Ganzzahladdition oder einfacher Text.

## Wave 02+
Lexer, parser/AST, PHP value semantics, scopes, arrays, functions, classes, exceptions, extensions, differential tests against PHP; no compatibility claims until measured.

## Platform strategy / Plattformstrategie
- Windows, Linux, macOS: Rust core and native adapters; builds not verified.
- Android: NDK/JNI and platform UI; planned.
- iOS: static core and Swift/Objective-C adapter; planned.
- Web: WASM-compatible pure core where applicable; filesystem, networking and native host operations require separate adapters.

## Integration
The four repositories remain independent. The JSON manifest records the proposed v0 contract, not implemented IPC. Versioned message schemas, limits, authentication and compatibility tests must precede cross-process integration. No default host execution. No external API costs or privileged installers.

## Acceptance gates
1. Compile and execute tests on Linux, Windows and macOS.
2. Add integration fixtures and negative tests.
3. Implement native platform adapters, measure feature parity.
4. Verify package signing and rollback before release.
