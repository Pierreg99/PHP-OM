# Wave 03 evidence / Nachweise

Parent: 8d2e8658dec57511d3013e09b9b340cb14bb125c; draft PR #1. CI run [49444568614](https://github.com/Pierreg99/PHP-OM/actions/runs/49444568614) completed successfully; Linux, Windows and macOS build/test steps succeeded. Linux job 152202258953 log explicitly records 8 passed, 0 failed. This is baseline evidence, not proof for Wave 03.

Wave 03 authored: separate PHP-subset and OMEGA entrypoints, byte-spanned tokens, parser/AST, checked integer arithmetic, single-quoted UTF-8 text with limited escapes, variables, expression-return functions, isolated scope, execution limits, 10 additional test functions. Existing legacy execute and lexer/wire tests retained. New local compiler unavailable; new tests NOT_RUN at authoring. Verify new commit through existing bounded CI. No merge or release.

Limits: 64 KiB source/output, 512 tokens, depth 32, 10,000 evaluation steps. These are not OS sandbox guarantees. No floats, full PHP coercion, double quotes/interpolation, comments, loops, arrays, objects, host APIs, bytecode, JIT or native builds. Identifiers ASCII; UTF-8 strings are not PHP byte-string parity. Integer overflow deliberately fails, not PHP promotion. No claims of Composer/framework compatibility.

DE: Neue Tests sind geschrieben, noch nicht abgenommen. Vorherige acht Tests sind am Baseline-Commit nachgewiesen. Keine externen kostenpflichtigen Dienste angefordert. Kein Merge.
