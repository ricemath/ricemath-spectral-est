# Bibliography register

Every public function shows where its method comes from and how it works inside. The statement must be true, so a gap stays visible until it is closed.

Owner decision of 2026-12-25: use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. A paid standard (ISO, IEC, ASTM and others), a draft or a copy of one is not read and not used. Each formula and number traces to a source that was read. The formula is published in a paper; the paper does not make the work public domain. No function of this crate has a paid standard as its only source.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`; `of` for same-as.
  - `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`.
  - `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`.
  - `kind` is `published`, `textbook`, `derived`, `definition`, `algorithm`, `constants` or `same-as` (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the names at the start. It only gets shorter.
- `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each function's rustdoc, the `**Sources:**` line of each section of `docs/pages/functions.md` and the counts in `README.md` are written by `python3 -I tools/bibliography.py --write`. Do not edit them by hand.

## A function is complete when

- it is `definition` or `derived`, with the definition, or a full derivation from stated starting equations, in its section; or
- it has another kind and one ref with a role of formula, algorithm, constants or range, a locator, and `read` direct or via; or
- it is `same-as` a complete function.

Fitted coefficients cannot be derived. A work that nobody read has `read = "none"` and `locator = "missing"`; its function stays in the gap list unless a full derivation makes it `derived`.

## The check

`python3 -I tools/bibliography.py --check` fails, with the name and what to write, when: a public function has no entry and is not in the gap list; a complete function is in the gap list; a gap name is not in `first-gaps.txt`; a name is not in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no locator; a spec citation with `work:` reads more than the register; or a written file differs from what `--write` gives. `tools/gate.sh` runs it. The tests are in `tests/bibliography/`.
