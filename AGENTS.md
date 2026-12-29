# AGENTS.md: rules for every agent and person working in this repository

Read `PLAN.md` first.

## 1. Sources

1. Read only the sources that `PROVENANCE.md` permits. Before you add a source, check its licence and add it.
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
2. FFTW, NFFT3 and every other GPL or LGPL code: do not read, run or copy it.
3. Write the code new from the mathematics. The Rust library depends on `libm` only.
4. Code, comments and documents name no build machine, no development branch and no person other than the
   copyright holder and the authors of cited sources.

## 2. Fixtures

1. `tools/oracle/gen_fixtures.py` makes `tests/fixtures/`. Never type or change a fixture value. A row does not
   change `tests/fixtures/`, `tests/common/` or `tools/oracle/`.
2. When a fixture looks wrong, do not change the test to pass: say so in the answer with the evidence.
3. In a test file write `#[cfg(test)]` before `mod common;` and before each helper function: the lint rules for
   tests then apply to them. The gate does not run the generator. The generator does not call the crate.

## 3. File set of a row

1. A function row edits its module in `src/`, its test in `tests/`, the `mod` and `pub use` lines of
   `src/lib.rs`, `src/float.rs` when it needs one more operation, private helper modules in `src/`, the function list of `README.md` and `CHANGELOG.md`. A row text can name more files.
2. A new file goes in a folder, not in the repository root. At most 30 new files in a row.
3. Start with the failing test.
4. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in `docs/methods/`. A function that is not complete is in `docs/missing-citations.txt` with a reason. Run `python3 -I tools/bibliography.py --write`, then `--check`. The form is in `docs/bibliography/README.md`.

## 4. Quality

1. Lint standard v1 (`tools/lint/`) applies: no `#[allow]`; an exception is `#[expect(..., reason = "...")]` with
   its count in `tools/lint/baseline.txt`. Do not weaken the lint tables.
2. Each public function has a doc comment with its rule, its errors and a tested example.
3. No `unsafe`, no panic, no allocation in `src/`.
4. `tools/gate.sh` must end with `GATE GREEN`. It needs no network.
5. Do not publish, push or tag. Each language is a directory of this repository.
6. Write documents in short, simple sentences (ASD-STE100).
7. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `SPECTRALEST`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 30 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.
8. The Perl dist `perl/` (Math::RiceMath::SpectralEst) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 30 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
9. The C# assembly `csharp/` (RiceMath.SpectralEst) binds the C library with `LibraryImport` and no package; C# rows edit only `csharp/` (`csharp/src/Native.g.cs` and `csharp/src/SpectralEst.g.cs` come from `csharp/tools/gen.py`), add at most 30 new files, keep the C# steps of `tools/gate.sh` green, and keep `dotnet format --verify-no-changes` clean.
10. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 30 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.

11. The Ada crate `ada/` (Alire crate `ricemath_spectral_est`, Ada 2022, generic over `Real`) edits only `ada/` (the document row also `docs/ada.md` and `README.md`), may add up to 8 new files per row (a package is one spec and one body), builds into `target/ada` through `RICEMATH_ADA_BUILD`, keeps every Ada step of `tools/gate.sh` green (the Ada rows after the first do not edit it), and writes a lint exception only as `pragma Annotate (GNATcheck, Exempt_On, "Rule", "reason")` with its closing `Exempt_Off`, or `pragma Warnings (Off, "text", Reason => "reason")`.

12. The folders `kotlin/`, `php/`, `swift/` and `vb/` each have their package, their tests, their page and their own `gate.sh`; a task of one language changes only its folder and its generator in `tools/`.
13. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 30 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The `capi/` crate uses `unsafe` only at the C boundary. Each use needs a `// SAFETY:` comment.

In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal. A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
