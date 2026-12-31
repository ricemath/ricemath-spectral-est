# AGENTS.md: rules for every agent and person working in this repository

Read `PLAN.md` first.

## 1. Sources

1. Read only the sources that `PROVENANCE.md` permits. Before you add a source, check its licence and add it.
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
2. FFTW, NFFT3 and every other GPL or LGPL code: do not read, run or copy it.
3. Write the code new from the mathematics. The Rust library depends on `libm` only, and may also depend on the shared number crate (alias `num_core`), the checked copy in vendor/generated/num-core/.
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
4. `tools/gate.sh` must end with `GATE GREEN`. It needs no network. A missing tool stops it with `MISSING TOOL: name`; a step never says SKIPPED for a tool.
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

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
`src/generated/` and the list to `docs/number-forms/MODULE.tsv`. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
`docs/number-forms.tsv` exists.
