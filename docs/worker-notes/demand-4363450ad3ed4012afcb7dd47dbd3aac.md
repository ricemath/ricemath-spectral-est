Plan: model swift on kotlin (tools/gen_kotlin.py, kotlin/gate.sh): gen_swift.py, Package.swift, XCTest, gate, page.
- 2026-12-28T00:17:48Z launcher: no commit for 60 s; 96 s elapsed. Files changed so far: docs/worker-notes/demand-4363450ad3ed4012afcb7dd47dbd3aac.md.
- 2026-12-28T00:18:50Z launcher: no commit for 61 s; 158 s elapsed. Files changed so far: docs/worker-notes/demand-4363450ad3ed4012afcb7dd47dbd3aac.md.
- gen_swift.py design: parse header structs; per-function size table from Java sizing; generic Complex<T>; outputs one value or struct. welch_new/push/finish go to not-in-this-package.tsv.
- gen_swift.py + Package + lib build OK (warnings-as-errors). next: tests, gate.sh, page
- 2026-12-28T00:23:41Z launcher: no commit for 62 s; 448 s elapsed. Files changed so far: docs/worker-notes/demand-4363450ad3ed4012afcb7dd47dbd3aac.md, swift/Package.swift, swift/Sources/CRiceMathSpectralEst/module.modulemap, swift/Sources/RiceMathSpectralEst/Functions.swift, swift/Sources/RiceMathSpectralEst/FunctionsF32.swift, swift/Sources/RiceMathSpectralEst/Native.swift, swift/Sources/RiceMathSpectralEst/Outputs.swift, swift/Sources/RiceMathSpectralEst/Types.swift, swift/Sources/RiceMathSpectralEstExample/main.swift, swift/not-in-this-package.tsv, swift/tests/RiceMathSpectralEstTests/T.swift, tools/gen_swift.py.
- page, ruff clean; running gate
- gate green, SKIPPED path ok; final
