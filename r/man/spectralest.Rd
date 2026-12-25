\name{spectralest}
\alias{spectralest}
\alias{cosine_window}
\alias{kaiser}
\alias{dpss}
\alias{coherent_gain}
\alias{noise_bandwidth}
\alias{polar}
\alias{welch}
\alias{stft}
\alias{istft}
\alias{analytic_signal}
\alias{multitaper}
\alias{multitaper_adaptive}
\alias{multitaper_f_test}
\alias{lomb_scargle}
\alias{lomb_scargle_fast}
\alias{fast_scratch_len}
\alias{false_alarm_probability}
\alias{tone_frequency}
\alias{naff}
\alias{welch_stream}
\alias{excess_variance}
\alias{structure_function}
\alias{interpolated_cross_correlation}
\alias{discrete_correlation}
\alias{correlation_interval}
\alias{drw_covariance}
\alias{drw_structure_function}
\alias{drw_power}
\alias{drw_covariance_u}
\alias{drw_structure_function_u}
\alias{drw_power_u}
\alias{bending_power_law}
\alias{broken_power_law}
\alias{drw_from_driving_amplitude}
\alias{drw_from_sf_infinity}
\alias{drw_log_likelihood}
\alias{drw_fit_mean}
\alias{drw_simulate}
\title{Spectrum estimates with measurement uncertainty}
\description{Calls the ricemath spectral estimation C library.}
\usage{
cosine_window(window, symmetry, length, precision = "double")
kaiser(beta, length, precision = "double")
dpss(half_bandwidth, count, length, precision = "double")
coherent_gain(window, precision = "double")
noise_bandwidth(window, precision = "double")
polar(value, variance, precision = "double")
welch(x, rate, window, overlap = 0, detrend = "constant", scaling = "density", std_dev = NULL, precision = "double")
stft(x, window, hop, std_dev = NULL, precision = "double")
istft(x, window, hop, precision = "double")
analytic_signal(x, std_dev = NULL, precision = "double")
multitaper(x, rate, half_bandwidth, taper_count, weighting = "equal", std_dev = NULL, precision = "double")
multitaper_adaptive(x, rate, half_bandwidth, taper_count, std_dev = NULL, precision = "double")
multitaper_f_test(x, rate, half_bandwidth, taper_count, precision = "double")
lomb_scargle(t, y, frequencies, terms = 1, fit_mean = TRUE, std_dev = NULL, precision = "double")
lomb_scargle_fast(t, y, frequencies, terms = 1, fit_mean = TRUE, std_dev = NULL, precision = "double")
fast_scratch_len(count, terms = 1, fit_mean = TRUE, precision = "double")
false_alarm_probability(power, samples, terms = 1, fit_mean = TRUE, precision = "double")
tone_frequency(x, std_dev = NULL, precision = "double")
naff(x, count, precision = "double")
welch_stream(rate, window, overlap = 0, detrend = "constant", scaling = "density", precision = "double")
excess_variance(y, std_dev, precision = "double")
structure_function(t, y, std_dev, lag_edges, estimator = "root_mean_square", precision = "double")
interpolated_cross_correlation(t_a, a, t_b, b, lags, mode = "both", min_pairs = 3, precision = "double")
discrete_correlation(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges, precision = "double")
correlation_interval(r, pairs, precision = "double")
drw_covariance(x, std_dev, tau, precision = "double")
drw_structure_function(x, std_dev, tau, precision = "double")
drw_power(x, std_dev, tau, precision = "double")
drw_covariance_u(x, std_dev, tau, std_dev_u, tau_u, precision = "double")
drw_structure_function_u(x, std_dev, tau, std_dev_u, tau_u, precision = "double")
drw_power_u(x, std_dev, tau, std_dev_u, tau_u, precision = "double")
bending_power_law(frequency, amplitude, knee_frequency, slope_low, slope_high, precision = "double")
broken_power_law(frequency, amplitude, knee_frequency, slope_low, slope_high, precision = "double")
drw_from_driving_amplitude(amplitude, tau, precision = "double")
drw_from_sf_infinity(amplitude, tau, precision = "double")
drw_log_likelihood(t, y, std_dev, mean, walk_std_dev, tau, precision = "double")
drw_fit_mean(t, y, std_dev, walk_std_dev, tau, precision = "double")
drw_simulate(t, std_dev, mean, walk_std_dev, tau, seed, precision = "double")
}
\arguments{
\item{lag_edges}{Edges of the lag bins in the time unit, at least 2, strictly increasing.}
\item{lags}{Lags in the time unit.}
\item{estimator}{The string root_mean_square or mean_absolute.}
\item{mode}{Which curve to interpolate: first, second or both.}
\item{min_pairs}{The least number of pairs for a lag, 3 or more.}
\item{t_a, a, std_dev_a, t_b, b, std_dev_b}{Times, values and errors of the first and the second light curve.}
\item{r}{A correlation coefficient, finite, with an absolute value below 1.}
\item{pairs}{The number of pairs, 4 or more.}
\item{tau}{The damping time of a damped random walk, in the time unit.}
\item{std_dev_u, tau_u}{Standard uncertainties of std_dev and tau.}
\item{frequency, amplitude, knee_frequency, slope_low, slope_high}{Power law inputs.}
\item{mean}{The mean of a damped random walk.}
\item{walk_std_dev}{The long-term standard deviation of a damped random walk.}
\item{seed}{A whole number from 0 to 2^53 that starts the generator.}
\item{window}{Window name for cosine_window; otherwise numeric window weights.}
\item{symmetry}{The string symmetric or periodic.}
\item{length}{Number of window or taper samples.}
\item{precision}{The string double or single, for the f64 or f32 C entry point.}
\item{beta}{Kaiser shape, finite and nonnegative.}
\item{half_bandwidth}{Time-half-bandwidth product, with no unit.}
\item{count}{Number of tapers, tones, or frequencies.}
\item{value}{One complex value in sample units.}
\item{variance}{Real variance, imaginary variance, and covariance in squared sample units.}
\item{x}{Numeric samples, complex samples for tone functions, or a frame matrix for istft.}
\item{rate}{Samples per unit of time.}
\item{overlap}{Overlap in samples.}
\item{detrend}{The string none or constant.}
\item{scaling}{The string density or spectrum.}
\item{std_dev}{Optional numeric standard uncertainties in sample units, one or one per sample. Tone uncertainties may be complex. Lomb-Scargle requires positive values.}
\item{hop}{Frame step in samples.}
\item{taper_count}{Number of Slepian tapers.}
\item{weighting}{The string equal or adaptive.}
\item{t}{Sample times.}
\item{y}{Real samples at t.}
\item{frequencies}{Frequencies in reciprocal time units.}
\item{terms}{Harmonic count from one to four.}
\item{fit_mean}{Logical flag for fitting a mean.}
\item{power}{Normalized Lomb-Scargle power.}
\item{samples}{Number of samples.}
}
\value{Numeric vectors for windows, powers, frequencies, and inverse frames; complex vectors for analytic signals; frame matrices for stft; lists for tapers, polar values, and uncertainty results. A stream has push and finish functions. Phase is in radians. Tone frequency is in cycles per sample. Power density is in squared sample units per frequency unit.}
\details{Rejected inputs raise a catchable spectralest_error condition with status, argument, and reason. Independent sample errors are required. Complex variance matrices have columns re, im, and covariance. The rows follow output values in frame order. Stream state retains samples and grows with the record.}
\examples{
cosine_window("hann", "periodic", 4)
kaiser(0, 4)
dpss(2.5, 2, 16)
coherent_gain(c(1, 1))
noise_bandwidth(c(1, 1))
polar(3+4i, c(0.25, 0.25, 0))
welch(rep(1, 4), 2, rep(1, 4), detrend = "none")
stft(rep(1, 8), rep(1, 4), 2)
istft(stft(rep(1, 8), rep(1, 4), 4), rep(1, 4), 4)
analytic_signal(c(0.5))
multitaper(sin(seq_len(16)), 1, 2.5, 3)
multitaper_adaptive(sin(seq_len(16)), 1, 2.5, 3)
multitaper_f_test(sin(seq_len(16)), 1, 2.5, 3)
lomb_scargle(0:15, sin(0:15), c(0.1, 0.2))
lomb_scargle_fast(0:15, sin(0:15), c(0.1, 0.2, 0.3))
fast_scratch_len(10)
false_alarm_probability(0.5, 20)
tone_frequency(exp(2i * pi * 0.2 * (0:31)))
naff(exp(2i * pi * 0.2 * (0:31)), 1)
s <- welch_stream(2, rep(1, 4)); s$push(rep(1, 8)); s$finish()
excess_variance(c(1, 2, 3, 2), rep(0.1, 4))
structure_function(0:7, sin(0:7), rep(0.1, 8), c(0, 2, 4, 8))
interpolated_cross_correlation(0:7, sin(0:7), 0:7, sin(0:7), c(0, 1))
discrete_correlation(0:7, sin(0:7), rep(0.1, 8), 0:7, sin(0:7), rep(0.1, 8), c(-0.5, 0.5, 2.5))
correlation_interval(0.5, 10)
drw_covariance(1, 1.5, 2)
drw_structure_function(1, 1.5, 2)
drw_power(1, 1.5, 2)
drw_covariance_u(1, 1.5, 2, 0.1, 0.1)
drw_structure_function_u(1, 1.5, 2, 0.1, 0.1)
drw_power_u(1, 1.5, 2, 0.1, 0.1)
bending_power_law(1, 3, 1, 1, 2)
broken_power_law(1, 3, 1, 1, 2)
drw_from_driving_amplitude(3, 2)
drw_from_sf_infinity(3, 2)
drw_log_likelihood(0:7, sin(0:7), rep(0.1, 8), 0.5, 1, 2)
drw_fit_mean(0:7, sin(0:7), rep(0.1, 8), 1, 2)
drw_simulate(0:7, rep(0.1, 8), 0.5, 1, 2, 7)
}
