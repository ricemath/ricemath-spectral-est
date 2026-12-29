Check the XLL implementation and fixture replay against the packet.
Run focused harness checks before the full project gate.
Keep changes within the named XLL files, except this required work record.
The base has four UDFs and no replay. The CodeGraph index is empty; use the named files directly.
- 2026-12-29T17:56:55Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-d85ddd0a2e194a66bcb582d6526dd3cf.md, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
- 2026-12-29T17:57:56Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-d85ddd0a2e194a66bcb582d6526dd3cf.md, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
- 2026-12-29T17:58:57Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-d85ddd0a2e194a66bcb582d6526dd3cf.md, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
All 49 wrappers are written. Initial link used incomplete native libraries; use Rust native-static-libs output next.
Strict syntax checks pass. The first full gate stops at lint exception counts; preserve existing exception forms and adjust replay integration.
The focused harness passes 334 checks and registers all 49 UDFs. Fixture replay and independent numeric cases are next.
- 2026-12-29T18:03:02Z launcher: no commit for 60 s; 519 s elapsed. Files changed so far: docs/worker-notes/demand-d85ddd0a2e194a66bcb582d6526dd3cf.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c, tools/lint/baseline.txt.
Replay now parses the results protocol and calls registered exports through exact typed pointers. Next run checks all fixture bits.
- 2026-12-29T18:06:05Z launcher: no commit for 60 s; 702 s elapsed. Files changed so far: docs/worker-notes/demand-d85ddd0a2e194a66bcb582d6526dd3cf.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c, tools/lint/baseline.txt.
Direct C comparisons expose ISTFT and periodogram input-layout requirements and a Welch uncertainty scratch-size error. Fix these before rerunning.
Fixed one-sided STFT and ISTFT dimensions and Welch uncertainty scratch allocation. Direct C cases cover all 49 public UDFs.
All 49 direct cases and 160 replay rows pass. Rerun the gate with npm_config_cache in target because the default cache is read-only.
Added protocol, integer-boundary, enum, matrix-order and result-size edge checks. Compact setup statements keep the row within its line limit.
Fixed analyzer ownership checks in parser boundary tests. The UDF list now has one macro line per function, as requested.
The 49 numeric cases and protocol edge tests pass under Wine. The gate continues through the language packages with its writable npm cache.
The row changes only the four named XLL files, the R5(c) suppression baseline, and this required record. The specified base also lacks inherited part-1 files outside XLL.
Negative checks pass: a missing results file, a missing Kaiser registration, and a one-bit result change all fail as required. Warm-prefix harness runtime is 1.6 seconds.
The gate reaches Go but its default staticcheck cache is read-only. Rerun with XDG_CACHE_HOME and npm_config_cache in /tmp; no gate edit is needed.
Final XLL source passes the strict GCC build and all 813 harness checks. Clang-tidy and cppcheck report no XLL findings.
- 2026-12-29T18:15:46Z launcher: no commit for 60 s; 1282 s elapsed. Files changed so far: docs/worker-notes/demand-d85ddd0a2e194a66bcb582d6526dd3cf.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c, tools/lint/baseline.txt.
Removed extra limits on scalar scratch counts and hops. Added checked ISTFT coverage and preserved C overflow status in fast Lomb-Scargle sizing. New boundary cases compare them with C.
A boundary edit crossed a compact function boundary. Strict compilation caught it; both affected Lomb wrappers were replaced with explicit bodies before validation resumed.
The repaired wrappers compile again. The full gate continues through existing language checks; no source changes outside the authorized exception are needed.
The final harness passes 822 checks, registers 49 functions, and processes 160 R rows with zero differences; 18 rows name unregistered fixture aliases. Go lint and race tests now pass in the full gate.
- 2026-12-29T18:21:26Z launcher: no commit for 60 s; 1622 s elapsed. Files changed so far: docs/worker-notes/demand-d85ddd0a2e194a66bcb582d6526dd3cf.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c, tools/lint/baseline.txt.
Registration help now states result units for every UDF. All C lint checks pass; the full gate has passed Ada and is running the remaining language packages.
The full gate has passed Kotlin, PHP, Swift and Visual Basic. Its final XLL build passes -Werror; XLL lint and Wine replay are the remaining steps.
COMPLETE: XDG_CACHE_HOME=/tmp/spectralest-xll-cache npm_config_cache=/tmp/spectralest-xll-npm-cache bash tools/gate.sh exits 0 and ends GATE GREEN. The harness passes 822 checks with 49 registrations; 160 R rows contain 142 registered rows and 18 unregistered aliases, with zero differences.
The final whitespace check passes. Criterion 5 cannot pass literally against the supplied base: it includes inherited AGENTS.md, PROVENANCE.md, docs/excel-xll.md and tools/gate.sh changes, plus the permitted R5(c) baseline exception and required worker record. No inherited changes were reverted.
