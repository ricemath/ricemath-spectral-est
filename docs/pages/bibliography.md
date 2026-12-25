# Bibliography

Each work of the register, the functions that use it, and whether its text was read. This page is written by `tools/bibliography.py --write`; do not edit it by hand.

## alexander2013

Alexander, T. (2013). *Improved AGN light curve analysis with the z-transformed discrete correlation function*. URL: https://arxiv.org/abs/1302.1508 Publication data checked: title page of docs/sources/arxiv-1302.1508.pdf.

- `correlation_interval`: Alexander 2013, Eq. 5 to 8 (formula; read directly)


## edelson1988

Edelson, R. A., Krolik, J. H. (1988). *The discrete correlation function: a new method for analyzing unevenly sampled variability data*. The Astrophysical Journal. Publication data checked: no.

- `discrete_correlation`: Edelson and Krolik 1988 (see-also; not read)


## gaskell1987

Gaskell, C. M., Peterson, B. M. (1987). *The accuracy of cross-correlation estimates of quasar emission-line region sizes*. The Astrophysical Journal Supplement Series. Publication data checked: no.

- `interpolated_cross_correlation`: Gaskell and Peterson 1987 (see-also; not read)


## harris1978

Harris, F. J. (1978). *On the use of windows for harmonic analysis with the discrete Fourier transform*. Proceedings of the IEEE. Publication data checked: no.

- `cosine_window`: Harris 1978 (constants; not read)
- `kaiser`: Harris 1978 (formula; not read)
- `welch`: Harris 1978 (see-also; not read)


## kelly2009

Kelly, B. C., Bechtold, J., Siemiginowska, A. (2009). *Are the variations in quasar optical flux driven by thermal fluctuations?*. URL: https://arxiv.org/abs/0903.5315 Publication data checked: title page of docs/sources/arxiv-0903.5315.pdf.

- `DampedRandomWalk::from_driving_amplitude`: Kelly et al. 2009, Eq. 1 and 2 (formula; read directly)
- `drw_covariance`: Kelly et al. 2009, Eq. 1 (formula; read directly)
- `drw_fit_mean`: Kelly et al. 2009, Eq. 6 to 12 (see-also; read directly)
- `drw_log_likelihood`: Kelly et al. 2009, Eq. 6 to 12 (algorithm; read directly)
- `drw_power`: Kelly et al. 2009, Eq. 2 (formula; read directly)
- `drw_structure_function`: Kelly et al. 2009, Eq. 1 (formula; read directly)


## kozlowski2016

Kozlowski, S. (2016). *Revisiting stochastic variability of AGNs with structure functions*. URL: https://arxiv.org/abs/1604.05858 Publication data checked: title page of docs/sources/arxiv-1604.05858.pdf.

- `DampedRandomWalk::from_sf_infinity`: Kozlowski 2016, Section 2.6 (formula; read directly)
- `drw_simulate`: Kozlowski 2016, Section 2.6 (see-also; read directly)
- `drw_structure_function`: Kozlowski 2016, Section 2.6 (see-also; read directly)
- `structure_function`: Kozlowski 2016, Eq. 7 and Eq. 9 (formula; read directly)


## laskar1990

Laskar, J. (1990). *The chaotic motion of the solar system: a numerical estimate of the size of the chaotic zones*. Icarus. Publication data checked: no.

- `naff`: Laskar 1990 (algorithm; not read)
- `tone_frequency`: Laskar 1990 (algorithm; not read)


## lomb1976

Lomb, N. R. (1976). *Least-squares frequency analysis of unequally spaced data*. Astrophysics and Space Science. Publication data checked: no.

- `lomb_scargle`: Lomb 1976 (formula; not read)


## percival1993

Percival, D. B., Walden, A. T. (1993). *Spectral Analysis for Physical Applications*. Cambridge University Press. DOI: 10.1017/cbo9780511622762 Publication data checked: Crossref register, 2026-12-25.

- `dpss`: Percival and Walden 1993 (algorithm; not read)
- `multitaper`: Percival and Walden 1993 (algorithm; not read)


## scargle1982

Scargle, J. D. (1982). *Studies in astronomical time series analysis. II. Statistical aspects of spectral analysis of unevenly spaced data*. The Astrophysical Journal. Publication data checked: no.

- `lomb_scargle`: Scargle 1982 (see-also; not read)


## thomson1982

Thomson, D. J. (1982). *Spectrum estimation and harmonic analysis*. Proceedings of the IEEE. Publication data checked: no.

- `dpss`: Thomson 1982 (see-also; not read)
- `multitaper`: Thomson 1982 (formula; not read)
- `multitaper_adaptive`: Thomson 1982 (formula; not read)
- `multitaper_f_test`: Thomson 1982 (formula; not read)


## vaughan2003

Vaughan, S., Edelson, R., Warwick, R. S., Uttley, P. (2003). *On characterising the variability properties of X-ray light curves from active galaxies*. URL: https://arxiv.org/abs/astro-ph/0307420 Publication data checked: title page of docs/sources/arxiv-astro-ph-0307420.pdf.

- `excess_variance`: Vaughan et al. 2003, Eq. 6, 8, 9, 10, 11 and B2 (formula; read directly)


## welch1967

Welch, P. D. (1967). *The use of fast Fourier transform for the estimation of power spectra: a method based on time averaging over short, modified periodograms*. IEEE Transactions on Audio and Electroacoustics. Publication data checked: no.

- `Welch::finish`: Welch 1967 (algorithm; not read)
- `Welch::new`: Welch 1967 (algorithm; not read)
- `Welch::push`: Welch 1967 (algorithm; not read)
- `cross_spectrum`: Welch 1967 (see-also; not read)
- `welch`: Welch 1967 (algorithm; not read)


## zechmeister2009

Zechmeister, M., Kuerster, M. (2009). *The generalised Lomb-Scargle periodogram*. Astronomy and Astrophysics. Publication data checked: no.

- `lomb_scargle`: Zechmeister and Kuerster 2009 (algorithm; not read)
- `lomb_scargle_fast`: Zechmeister and Kuerster 2009 (algorithm; not read)


## Functions with a gap

- `Welch::finish`: Welch 1967 was not read
- `Welch::new`: Welch 1967 was not read
- `Welch::push`: Welch 1967 was not read
- `analytic_signal`: no source was read; the construction is written in the section only
- `analytic_signal_u`: same as `analytic_signal`, which has a gap
- `cosine_window`: Harris 1978 was not read; the coefficients have no source that was read
- `discrete_correlation`: Edelson and Krolik 1988 was not read; the procedure is defined in the section only
- `dpss`: Percival and Walden 1993 and Thomson 1982 were not read
- `drw_fit_mean`: no full derivation of the generalized least-squares mean is written, and no source was read
- `drw_simulate`: the `SplitMix64` generator and the Box-Muller step have no source that was read
- `false_alarm_probability`: no source was read and no full derivation is written
- `interpolated_cross_correlation`: Gaskell and Peterson 1987 was not read; the procedure is defined in the section only
- `istft`: no source was read; the weighted overlap-add is written in the section only
- `kaiser`: Harris 1978 was not read; no source for the Bessel function series was read
- `lomb_scargle`: Lomb 1976, Scargle 1982 and Zechmeister and Kuerster 2009 were not read
- `lomb_scargle_fast`: Zechmeister and Kuerster 2009 was not read; the spreading method has no source that was read
- `lomb_scargle_u`: same as `lomb_scargle`, which has a gap
- `multitaper`: Thomson 1982 and Percival and Walden 1993 were not read
- `multitaper_adaptive`: Thomson 1982 was not read
- `multitaper_f_test`: Thomson 1982 was not read
- `multitaper_u`: same as `multitaper`, which has a gap
- `naff`: Laskar 1990 was not read
- `tone_frequency`: Laskar 1990 was not read
- `tone_frequency_u`: same as `tone_frequency`, which has a gap
- `welch`: Welch 1967 and Harris 1978 were not read
- `welch_u`: same as `welch`, which has a gap
