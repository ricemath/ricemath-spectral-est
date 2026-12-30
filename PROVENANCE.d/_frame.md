# Provenance

The code is written new from the mathematics. No upstream code is ported.

## Methods

Harris 1978, Welch 1967, Thomson 1982, Percival and Walden 1993, Lomb 1976, Scargle 1982, Zechmeister and Kuerster 2009, Laskar 1990, as recalled (`read: none`). scipy (BSD-3-Clause): documentation, and called by the generator. astropy (BSD-3-Clause): documentation only.

`read: none` means that no text of the source was read for the seed.

## Not permitted

FFTW, NFFT3 and every other GPL or LGPL code: do not read, run or copy it.

## Tools

| Tool | Licence | Use |
|---|---|---|
| Python standard library | PSF-2.0 | the fixture generator and the gate checks |
| mpmath | BSD-3-Clause | called by the fixture generator |
| numpy | BSD-3-Clause | called by the fixture generator |
| scipy | BSD-3-Clause | called by the fixture generator |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-23 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://arxiv.org/pdf/1604.05858 | 2026-12-24 | 2f0eb53f8fa9ffe9a279a732bb4e00b952056cfc8409ae66ef317d4d0703e0b9 | not kept: docs/sources/arxiv-1604.05858.pdf |
<!-- parts -->

## Papers

| Document | Terms | What is used |
|---|---|---|
| Kozlowski 2016, "Revisiting stochastic variability of AGNs with structure functions", arXiv:1604.05858 (`https://arxiv.org/abs/1604.05858`, `read: direct`) | arXiv e-print, non-exclusive licence or more open: read and cite, do not republish | Eq. 7 and Eq. 9: the noise-corrected structure function `SF_true^2 = SF_obs^2 - 2 s_n^2`, `SF_obs = rms[y(t) - y(t+dt)]`. Used by `lightcurve::structure_function`. The file is not in the published package (`exclude` in `Cargo.toml`). |
| Kelly, Bechtold & Siemiginowska 2009, "Are the variations in quasar optical flux driven by thermal fluctuations?", arXiv:0903.5315 (`https://arxiv.org/abs/0903.5315`, `read: direct`) | arXiv e-print, non-exclusive licence or more open: read and cite, do not republish | Eq. 1 and 2: the CAR(1) process, its covariance and its power spectrum; Eq. 6 to 12: the likelihood recursion. Used by module `drw`. The file is not in the published package (`exclude` in `Cargo.toml`). |
| Kozlowski 2016, Section 2.6 (same file as above, `read: direct`) | as above | `SF_inf = sqrt(2) sigma` and the exact simulation step. Used by `drw_simulate` and `DampedRandomWalk::from_sf_infinity`. |

The functions `interpolated_cross_correlation` and `discrete_correlation` are derived from the definitions (`read: none`, `locator: missing`). The papers astro-ph/0307420 (Vaughan et al. 2003) and 1302.1508 (Alexander 2013) are not yet fetched: `excess_variance` and `correlation_interval` wait for them.
| https://arxiv.org/pdf/astro-ph/0307420 | 2026-12-24 | 37f87de46c9eb4a8978b2f66afb1810cd0da34e82fd798eb5cd8f106dc68b5d3 | not kept: docs/sources/arxiv-astro-ph-0307420.pdf |
| https://arxiv.org/pdf/1302.1508 | 2026-12-24 | e92b168148e7e1bf2cb240ecb4de1e7be2f82eaf448aca77d301ddb064014901 | not kept: docs/sources/arxiv-1302.1508.pdf |
| https://arxiv.org/pdf/0903.5315 | 2026-12-24 | fa5acaea685aa5169095108af771deaaedcbdc720e10ce4fc8026477253dce51 | not kept: docs/sources/arxiv-0903.5315.pdf |

The functions `bending_power_law`, `broken_power_law`, `drw_fit_mean` and the generator of `drw_simulate` are derived from their definitions (`read: none`, `locator: missing`). Zu, Kochanek, Kozlowski & Udalski 2013 (arXiv:1202.3783) is not fetched yet: no equation of it is used. The same covariance and power are in Kelly et al. 2009, and `SF^2 = 2 (C(0) - C(lag))` follows from the definition.

## Owner decision of 2026-12-25 about sources

Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. A paid standard (ISO, IEC, ASTM and others), a draft or a copy of one is not read and not used. The register of works and functions is in `docs/bibliography/`; the formula of a function is published in the work that its entry names. No function of this crate has a paid standard as its only source.

## Microsoft Excel C API reference

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.
