# Each public function calls the corresponding C entry point. See the help page
# for input rules, units, errors, and examples.
.fail <- function(argument, reason, status = 1L) {
  stop(structure(list(message = paste0(argument, ": ", reason), call = NULL,
                      status = status, argument = argument, reason = reason),
                 class = c("spectralest_error", "error", "condition")))
}
.real <- function(x, name) {
  if (!is.numeric(x) || is.complex(x)) .fail(name, "must be a real numeric array")
  as.double(x)
}
.whole <- function(x, name) {
  if (!is.numeric(x) || is.complex(x) || length(x) != 1L || !is.finite(x) ||
      x < 0 || x > .Machine$integer.max || x != floor(x))
    .fail(name, "must be a nonnegative whole number at most 2147483647")
  as.double(x)
}
.zeros <- function(n, width = 1) numeric(.whole(n * width, "buffer length"))
.pick <- function(x, choices, name) {
  if (!is.character(x) || length(x) != 1 || is.na(x) || !x %in% choices)
    .fail(name, paste("must be one of", paste(choices, collapse = ", ")))
  as.double(match(x, choices) - 1L)
}
.flag <- function(x) {
  if (!is.logical(x) || length(x) != 1L || is.na(x)) .fail("fit_mean", "must be TRUE or FALSE")
  as.double(x)
}
.complex <- function(x, name = "x") {
  if (!is.numeric(x) && !is.complex(x)) .fail(name, "must be a numeric array")
  as.double(rbind(Re(x), Im(x)))
}
.pairs <- function(x) complex(real = x[seq.int(1L, length(x), 2L)],
                             imaginary = x[seq.int(2L, length(x), 2L)])
.values <- function(x) if (length(x)) .pairs(x) else complex()
.variance <- function(x) {
  m <- matrix(x, ncol = 3L, byrow = TRUE)
  colnames(m) <- c("re", "im", "covariance")
  m
}
.call <- function(op, args, precision) {
  .pick(precision, c("double", "single"), "precision")
  if (precision == "single") op <- paste0(op, "_f32")
  args <- lapply(args, as.double)
  r <- tryCatch(.Call(spectralest_call, op, args),
                error = function(e) .fail("input", conditionMessage(e)))
  if (r$status != 0L) .fail(r$argument, r$reason, r$status)
  r
}
.power <- function(r) {
  answer <- r[c("power", "uncertainty_std_dev", "bias", "degrees_of_freedom")]
  answer <- answer[!vapply(answer, is.null, logical(1))]
  names(answer)[names(answer) == "uncertainty_std_dev"] <- "std_dev"
  answer
}

#' Make a cosine-sum window. Invalid names or lengths raise spectralest_error.
#' @examples
#' cosine_window("hann", "periodic", 4)
cosine_window <- function(window, symmetry, length, precision = "double") {
  .call("cosine_window", list(window = .pick(window, c("rectangular", "hann", "hamming",
      "blackman", "blackman_harris", "flat_top"), "window"),
      symmetry = .pick(symmetry, c("symmetric", "periodic"), "symmetry"),
      out = .zeros(length)), precision)$out
}
#' Make a Kaiser window. Invalid beta or length raises spectralest_error.
#' @examples
#' kaiser(0, 4)
kaiser <- function(beta, length, precision = "double") {
  .call("kaiser", list(beta = .real(beta, "beta"), out = .zeros(length)), precision)$out
}
#' Make unit-energy Slepian tapers. Invalid bandwidth or count raises an error.
#' @examples
#' dpss(2.5, 2, 16)
dpss <- function(half_bandwidth, count, length, precision = "double") {
  count <- .whole(count, "count"); n <- .whole(length, "length")
  r <- .call("dpss", list(half_bandwidth = .real(half_bandwidth, "half_bandwidth"),
      count = count, out = .zeros(count * n), ratios = .zeros(count), work = .zeros(3 * n)), precision)
  list(tapers = matrix(r$out, nrow = count, ncol = n, byrow = TRUE), ratios = r$ratios)
}
#' Return the mean window weight. Invalid windows raise spectralest_error.
#' @examples
#' coherent_gain(c(1, 1))
coherent_gain <- function(window, precision = "double") {
  .call("coherent_gain", list(window = .real(window, "window"), result = 0), precision)$result
}
#' Return noise bandwidth in bins. Invalid windows raise spectralest_error.
#' @examples
#' noise_bandwidth(c(1, 1))
noise_bandwidth <- function(window, precision = "double") {
  .call("noise_bandwidth", list(window = .real(window, "window"), result = 0), precision)$result
}
#' Return amplitude and phase with uncertainty. Invalid variance raises an error.
#' @examples
#' polar(3+4i, c(0.25, 0.25, 0))
polar <- function(value, variance, precision = "double") {
  r <- .call("polar", list(value = .complex(value, "value"),
      variance = .real(variance, "variance"), result = numeric(4)), precision)$result
  structure(as.list(r), names = c("amplitude", "amplitude_std_dev", "phase", "phase_std_dev"))
}
#' Estimate a Welch spectrum. Rejected inputs raise spectralest_error.
#' @examples
#' welch(rep(1, 4), 2, rep(1, 4), detrend = "none")
welch <- function(x, rate, window, overlap = 0, detrend = "constant", scaling = "density",
                  std_dev = NULL, precision = "double") {
  x <- .real(x, "x"); window <- .real(window, "window"); bins <- length(window) %/% 2 + 1
  a <- list(x = x, rate = .real(rate, "rate"), window = window, overlap = .whole(overlap, "overlap"),
      detrend = .pick(detrend, c("none", "constant"), "detrend"),
      scaling = .pick(scaling, c("density", "spectrum"), "scaling"), power = .zeros(bins),
      scratch = .zeros(length(x) + 8 * length(window)))
  if (is.null(std_dev)) return(.call("welch", a, precision)$power)
  a <- c(a, list(std_dev = .real(std_dev, "std_dev"), uncertainty_std_dev = .zeros(bins),
                 bias = .zeros(bins), degrees_of_freedom = .zeros(bins)))
  .power(.call("welch_u", a, precision))
}
#' Transform frames into Fourier bins. Invalid hop or arrays raise an error.
#' @examples
#' stft(rep(1, 8), rep(1, 4), 2)
stft <- function(x, window, hop, std_dev = NULL, precision = "double") {
  x <- .real(x, "x"); window <- .real(window, "window"); hop <- .whole(hop, "hop")
  n <- length(window); bins <- n %/% 2 + 1
  frames <- if (n > 0 && hop > 0 && length(x) >= n) 1 + (length(x) - n) %/% hop else 0
  a <- list(x = x, window = window, hop = hop, out = .zeros(frames * bins, 2),
            scratch = .zeros(2 * n, 2), result = 0)
  if (!is.null(std_dev)) a <- c(a, list(std_dev = .real(std_dev, "std_dev"), variance = .zeros(frames * bins, 3)))
  r <- .call(if (is.null(std_dev)) "stft" else "stft_u", a, precision)
  values <- matrix(.values(r$out), nrow = frames, ncol = bins, byrow = TRUE)
  if (is.null(std_dev)) values else list(values = values, variance = .variance(r$variance))
}
#' Invert Fourier frames by overlap-add. Invalid frame shapes raise an error.
#' @examples
#' istft(stft(rep(1, 8), rep(1, 4), 4), rep(1, 4), 4)
istft <- function(x, window, hop, precision = "double") {
  window <- .real(window, "window"); hop <- .whole(hop, "hop")
  if (!is.matrix(x) || ncol(x) != length(window) %/% 2 + 1) .fail("x", "must be a matrix of frames by bins")
  n <- if (nrow(x)) (nrow(x) - 1) * hop + length(window) else 0
  r <- .call("istft", list(x = .complex(as.vector(t(x))), window = window, hop = hop,
      out = .zeros(n), scratch = .zeros(2 * length(window), 2), result = 0), precision)
  r$out[seq_len(r$result)]
}
#' Return the complex analytic signal. Invalid arrays raise spectralest_error.
#' @examples
#' analytic_signal(c(0.5))
analytic_signal <- function(x, std_dev = NULL, precision = "double") {
  x <- .real(x, "x"); n <- length(x)
  a <- list(x = x, out = .zeros(n, 2), scratch = .zeros(if (is.null(std_dev)) 2 * n else 3 * n, 2))
  if (!is.null(std_dev)) a <- c(a, list(std_dev = .real(std_dev, "std_dev"), variance = .zeros(n, 3)))
  r <- .call(if (is.null(std_dev)) "analytic_signal" else "analytic_signal_u", a, precision)
  if (is.null(std_dev)) .values(r$out) else list(values = .values(r$out), variance = .variance(r$variance))
}
.taper <- function(op, x, rate, half_bandwidth, taper_count, weighting, std_dev, precision) {
  x <- .real(x, "x"); n <- length(x); count <- .whole(taper_count, "taper_count"); bins <- n %/% 2 + 1
  a <- list(x = x, rate = .real(rate, "rate"), half_bandwidth = .real(half_bandwidth, "half_bandwidth"),
            taper_count = count, scratch = .zeros(count * (n + 4) + 5 * n))
  key <- if (op == "multitaper_f_test") "f" else "power"
  a[[key]] <- .zeros(bins)
  if (is.null(std_dev)) return(.call(op, a, precision)[[key]])
  a <- c(a, list(std_dev = .real(std_dev, "std_dev"), weighting = weighting,
      uncertainty_std_dev = .zeros(bins), bias = .zeros(bins), degrees_of_freedom = .zeros(bins)))
  .power(.call("multitaper_u", a, precision))
}
#' Estimate multitaper power. Invalid taper parameters raise spectralest_error.
#' @examples
#' multitaper(sin(seq_len(16)), 1, 2.5, 3)
multitaper <- function(x, rate, half_bandwidth, taper_count, weighting = "equal", std_dev = NULL, precision = "double") {
  w <- .pick(weighting, c("equal", "adaptive"), "weighting")
  .taper(if (w == 1) "multitaper_adaptive" else "multitaper", x, rate, half_bandwidth, taper_count, w, std_dev, precision)
}
#' Estimate adaptive multitaper power. Rejected inputs raise spectralest_error.
#' @examples
#' multitaper_adaptive(sin(seq_len(16)), 1, 2.5, 3)
multitaper_adaptive <- function(x, rate, half_bandwidth, taper_count, std_dev = NULL, precision = "double") {
  multitaper(x, rate, half_bandwidth, taper_count, "adaptive", std_dev, precision)
}
#' Test for spectral lines. At least two tapers are required; otherwise an error is raised.
#' @examples
#' multitaper_f_test(sin(seq_len(16)), 1, 2.5, 3)
multitaper_f_test <- function(x, rate, half_bandwidth, taper_count, precision = "double") {
  .taper("multitaper_f_test", x, rate, half_bandwidth, taper_count, 0, NULL, precision)
}
.lomb <- function(op, t, y, frequencies, terms, fit_mean, std_dev, precision) {
  frequencies <- .real(frequencies, "frequencies"); n <- length(frequencies)
  a <- list(t = .real(t, "t"), y = .real(y, "y"), frequencies = frequencies,
      terms = .whole(terms, "terms"), fit_mean = .flag(fit_mean),
      std_dev = if (is.null(std_dev)) 1 else .real(std_dev, "std_dev"), power = .zeros(n))
  if (op == "lomb_scargle_fast") a$scratch <- .zeros(fast_scratch_len(n, terms, fit_mean, precision))
  if (op == "lomb_scargle_u") a <- c(a, list(uncertainty_std_dev = .zeros(n), bias = .zeros(n)))
  r <- .call(op, a, precision)
  if (op == "lomb_scargle_u") .power(r) else r$power
}
#' Estimate normalized power at uneven times. Invalid inputs raise an error.
#' @examples
#' lomb_scargle(0:15, sin(0:15), c(0.1, 0.2))
lomb_scargle <- function(t, y, frequencies, terms = 1, fit_mean = TRUE, std_dev = NULL, precision = "double") {
  .lomb(if (is.null(std_dev)) "lomb_scargle" else "lomb_scargle_u", t, y, frequencies, terms, fit_mean, std_dev, precision)
}
#' Estimate power on an even frequency grid. Invalid grids raise an error.
#' @examples
#' lomb_scargle_fast(0:15, sin(0:15), c(0.1, 0.2, 0.3))
lomb_scargle_fast <- function(t, y, frequencies, terms = 1, fit_mean = TRUE, std_dev = NULL, precision = "double") {
  .lomb("lomb_scargle_fast", t, y, frequencies, terms, fit_mean, std_dev, precision)
}
#' Return the fast method's work size. Invalid counts raise spectralest_error.
#' @examples
#' fast_scratch_len(10)
fast_scratch_len <- function(count, terms = 1, fit_mean = TRUE, precision = "double") {
  .call("fast_scratch_len", list(count = .whole(count, "count"), terms = .whole(terms, "terms"),
      fit_mean = .flag(fit_mean), result = 0), precision)$result
}
#' Return false alarm probability. Invalid power or sample count raises an error.
#' @examples
#' false_alarm_probability(0.5, 20)
false_alarm_probability <- function(power, samples, terms = 1, fit_mean = TRUE, precision = "double") {
  .call("false_alarm_probability", list(power = .real(power, "power"), samples = .whole(samples, "samples"),
      terms = .whole(terms, "terms"), fit_mean = .flag(fit_mean), result = 0), precision)$result
}
#' Find a complex tone's frequency. Invalid samples or uncertainties raise an error.
#' @examples
#' tone_frequency(exp(2i * pi * 0.2 * (0:31)))
tone_frequency <- function(x, std_dev = NULL, precision = "double") {
  n <- length(x); a <- list(x = .complex(x), work = .zeros(n, 2), result = .zeros(if (is.null(std_dev)) 1 else 2))
  if (!is.null(std_dev)) {
    if (!is.complex(std_dev)) std_dev <- complex(real = .real(std_dev, "std_dev"), imaginary = std_dev)
    a$std_dev <- .complex(std_dev, "std_dev")
  }
  r <- .call(if (is.null(std_dev)) "tone_frequency" else "tone_frequency_u", a, precision)$result
  if (is.null(std_dev)) r else structure(as.list(r), names = c("frequency", "std_dev"))
}
#' Find the strongest tones. Invalid tone counts raise spectralest_error.
#' @examples
#' naff(exp(2i * pi * 0.2 * (0:31)), 1)
naff <- function(x, count, precision = "double") {
  count <- .whole(count, "count")
  .call("naff", list(x = .complex(x), count = count, out = .zeros(count), work = .zeros(length(x), 2)), precision)$out
}
#' Add blocks to a Welch estimate. Rejected blocks raise spectralest_error.
#' @examples
#' s <- welch_stream(2, rep(1, 4)); s$push(rep(1, 8)); s$finish()
welch_stream <- function(rate, window, overlap = 0, detrend = "constant", scaling = "density", precision = "double") {
  window <- .real(window, "window"); bins <- length(window) %/% 2 + 1
  a <- list(rate = .real(rate, "rate"), window = window, overlap = .whole(overlap, "overlap"),
      detrend = .pick(detrend, c("none", "constant"), "detrend"),
      scaling = .pick(scaling, c("density", "spectrum"), "scaling"), x = numeric(),
      archive = numeric(), used = 0, result = 0, power = .zeros(bins), scratch = .zeros(8 * length(window)))
  state <- .call("welch_new", a, precision)
  list(push = function(block) {
    block <- .real(block, "block")
    next_a <- a
    next_a$x <- block
    next_a$archive <- c(state$archive[seq_len(state$used)], .zeros(length(block)))
    next_a$used <- state$used
    next_a$scratch <- .zeros(length(next_a$archive) + 8 * length(window))
    next_state <- .call("welch_push", next_a, precision)
    a <<- next_a; state <<- next_state
    invisible(NULL)
  }, finish = function() {
    next_a <- a; next_a$x <- numeric(); next_a$archive <- state$archive; next_a$used <- state$used
    .call("welch_finish", next_a, precision)$power
  })
}
.cross_args <- function(x, y, rate, window, overlap, detrend, scaling, precision) {
  x <- .real(x, "x"); y <- .real(y, "y"); window <- .real(window, "window")
  n <- length(window)
  table <- cross_spectrum_scratch_len(n, precision)
  list(x = x, y = y, rate = .real(rate, "rate"), window = window, overlap = .whole(overlap, "overlap"),
       detrend = .pick(detrend, c("none", "constant"), "detrend"),
       scaling = .pick(scaling, c("density", "spectrum"), "scaling"), bins = n %/% 2 + 1,
       scratch = .zeros(table + length(x) + 8 * n + 64), result = 0)
}
.cross_call <- function(op, a, complex_out, precision) {
  bins <- a$bins; a$bins <- NULL
  a$out <- .zeros(bins, if (complex_out) 2 else 1)
  r <- .call(op, a, precision)
  if (complex_out) .values(r$out) else r$out
}
#' Return the scratch length that the cross spectrum functions need for a window length.
#' @examples
#' cross_spectrum_scratch_len(8)
cross_spectrum_scratch_len <- function(n, precision = "double") {
  .call("cross_spectrum_scratch_len", list(n = .whole(n, "n"), result = 0), precision)$result
}
#' Estimate a periodogram of one record. Rejected inputs raise spectralest_error.
#' @examples
#' periodogram(rep(1, 4), 2, rep(1, 4), detrend = "none")
periodogram <- function(x, rate, window, detrend = "constant", scaling = "density", precision = "double") {
  x <- .real(x, "x"); window <- .real(window, "window"); bins <- length(window) %/% 2 + 1
  .call("periodogram", list(x = x, rate = .real(rate, "rate"), window = window,
      detrend = .pick(detrend, c("none", "constant"), "detrend"),
      scaling = .pick(scaling, c("density", "spectrum"), "scaling"), out = .zeros(bins),
      scratch = .zeros(length(x) + 8 * length(window) + 64)), precision)$out
}
#' Estimate the complex cross spectrum of x and y. Rejected inputs raise spectralest_error.
#' @examples
#' cross_spectrum(rep(1, 4), rep(1, 4), 2, rep(1, 4), detrend = "none")
cross_spectrum <- function(x, y, rate, window, overlap = 0, detrend = "constant", scaling = "density",
                           precision = "double") {
  .cross_call("cross_spectrum", .cross_args(x, y, rate, window, overlap, detrend, scaling, precision), TRUE, precision)
}
#' Estimate the H1 transfer function from x to y. Rejected inputs raise spectralest_error.
#' @examples
#' transfer_h1(rep(1, 4), rep(1, 4), 2, rep(1, 4), detrend = "none")
transfer_h1 <- function(x, y, rate, window, overlap = 0, detrend = "constant", scaling = "density",
                        precision = "double") {
  .cross_call("transfer_h1", .cross_args(x, y, rate, window, overlap, detrend, scaling, precision), TRUE, precision)
}
#' Estimate the H2 transfer function from x to y. Rejected inputs raise spectralest_error.
#' @examples
#' transfer_h2(rep(1, 4), rep(1, 4), 2, rep(1, 4), detrend = "none")
transfer_h2 <- function(x, y, rate, window, overlap = 0, detrend = "constant", scaling = "density",
                        precision = "double") {
  .cross_call("transfer_h2", .cross_args(x, y, rate, window, overlap, detrend, scaling, precision), TRUE, precision)
}
#' Estimate the magnitude-squared coherence of x and y. Rejected inputs raise spectralest_error.
#' @examples
#' coherence(rep(1, 8), rep(1, 8), 2, rep(1, 4), detrend = "none")
coherence <- function(x, y, rate, window, overlap = 0, detrend = "constant", scaling = "density",
                      precision = "double") {
  .cross_call("coherence", .cross_args(x, y, rate, window, overlap, detrend, scaling, precision), FALSE, precision)
}
.seed <- function(x) {
  if (!is.numeric(x) || length(x) != 1L || !is.finite(x) || x < 0 || x > 2^53 || x != floor(x))
    .fail("seed", "must be a nonnegative whole number at most 2^53")
  as.double(x)
}
.scalar <- function(x, name) {
  if (!is.numeric(x) || is.complex(x) || length(x) != 1L) .fail(name, "must be one real number")
  as.double(x)
}
.bins <- function(lag_edges) max(length(lag_edges) - 1, 0)
#' Find the excess variance of a light curve, in the unit of y squared. Rejected inputs raise spectralest_error.
#' @examples
#' excess_variance(c(1, 2, 3, 2), rep(0.1, 4))
excess_variance <- function(y, std_dev, precision = "double") {
  r <- .call("excess_variance", list(y = .real(y, "y"), std_dev = .real(std_dev, "std_dev"), out = .zeros(8)), precision)$out
  names(r) <- c("mean", "variance", "noise_variance", "excess_variance", "normalized", "normalized_std_err",
                "fractional_variability", "fractional_variability_std_err")
  r
}
#' Find the squared structure function of the lag bins. Rejected inputs raise spectralest_error.
#' @examples
#' structure_function(0:7, sin(0:7), rep(0.1, 8), c(0, 2, 4, 8))
structure_function <- function(t, y, std_dev, lag_edges, estimator = "root_mean_square", precision = "double") {
  m <- .bins(lag_edges)
  r <- .call("structure_function", list(t = .real(t, "t"), y = .real(y, "y"), std_dev = .real(std_dev, "std_dev"),
      lag_edges = .real(lag_edges, "lag_edges"), estimator = .pick(estimator, c("root_mean_square", "mean_absolute"), "estimator"),
      squared = .zeros(m), pairs = .zeros(m), work = .zeros(3 * m)), precision)
  list(squared = r$squared, pairs = r$pairs)
}
#' Find the correlation of two light curves at each lag, with linear interpolation. Rejected inputs raise spectralest_error.
#' @examples
#' interpolated_cross_correlation(0:7, sin(0:7), 0:7, sin(0:7), c(0, 1), min_pairs = 3)
interpolated_cross_correlation <- function(t_a, a, t_b, b, lags, mode = "both", min_pairs = 3, precision = "double") {
  r <- .call("interpolated_cross_correlation", list(t_a = .real(t_a, "t_a"), a = .real(a, "a"), t_b = .real(t_b, "t_b"),
      b = .real(b, "b"), lags = .real(lags, "lags"), mode = .pick(mode, c("first", "second", "both"), "mode"),
      min_pairs = .whole(min_pairs, "min_pairs"), correlation = .zeros(length(lags)), pairs = .zeros(length(lags))), precision)
  list(correlation = r$correlation, pairs = r$pairs)
}
#' Find the discrete correlation function of two light curves in lag bins. Rejected inputs raise spectralest_error.
#' @examples
#' discrete_correlation(0:7, sin(0:7), rep(0.1, 8), 0:7, sin(0:7), rep(0.1, 8), c(-0.5, 0.5, 2.5))
discrete_correlation <- function(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges, precision = "double") {
  m <- .bins(lag_edges)
  r <- .call("discrete_correlation", list(t_a = .real(t_a, "t_a"), a = .real(a, "a"), std_dev_a = .real(std_dev_a, "std_dev_a"),
      t_b = .real(t_b, "t_b"), b = .real(b, "b"), std_dev_b = .real(std_dev_b, "std_dev_b"),
      lag_edges = .real(lag_edges, "lag_edges"), correlation = .zeros(m), std_err = .zeros(m), pairs = .zeros(m),
      work = .zeros(2 * m)), precision)
  list(correlation = r$correlation, std_err = r$std_err, pairs = r$pairs)
}
#' Find the lower and upper error of a correlation coefficient. Rejected inputs raise spectralest_error.
#' @examples
#' correlation_interval(0.5, 10)
correlation_interval <- function(r, pairs, precision = "double") {
  out <- .call("correlation_interval", list(r = .scalar(r, "r"), pairs = .whole(pairs, "pairs"), out = .zeros(2)), precision)$out
  names(out) <- c("lower_error", "upper_error")
  out
}
.drw_model <- function(op, x, std_dev, tau, precision) {
  .call(op, list(x = .scalar(x, "x"), std_dev = .scalar(std_dev, "std_dev"), tau = .scalar(tau, "tau"), out = .zeros(1)), precision)$out
}
.drw_model_u <- function(op, x, std_dev, tau, std_dev_u, tau_u, precision) {
  out <- .call(op, list(x = .scalar(x, "x"), std_dev = .scalar(std_dev, "std_dev"), tau = .scalar(tau, "tau"),
      std_dev_u = .scalar(std_dev_u, "std_dev_u"), tau_u = .scalar(tau_u, "tau_u"), out = .zeros(2)), precision)$out
  names(out) <- c("value", "std_dev")
  out
}
#' Give the damped random walk covariance at a lag. Rejected inputs raise spectralest_error.
#' @examples
#' drw_covariance(1, 1.5, 2)
drw_covariance <- function(x, std_dev, tau, precision = "double") .drw_model("drw_covariance", x, std_dev, tau, precision)
#' Give the damped random walk structure function (not squared) at a lag.
#' @examples
#' drw_structure_function(1, 1.5, 2)
drw_structure_function <- function(x, std_dev, tau, precision = "double") .drw_model("drw_structure_function", x, std_dev, tau, precision)
#' Give the damped random walk power density at a frequency.
#' @examples
#' drw_power(1, 1.5, 2)
drw_power <- function(x, std_dev, tau, precision = "double") .drw_model("drw_power", x, std_dev, tau, precision)
#' Give the damped random walk covariance with its standard uncertainty.
#' @examples
#' drw_covariance_u(1, 1.5, 2, 0.1, 0.1)
drw_covariance_u <- function(x, std_dev, tau, std_dev_u, tau_u, precision = "double") {
  .drw_model_u("drw_covariance_u", x, std_dev, tau, std_dev_u, tau_u, precision)
}
#' Give the damped random walk structure function with its standard uncertainty.
#' @examples
#' drw_structure_function_u(1, 1.5, 2, 0.1, 0.1)
drw_structure_function_u <- function(x, std_dev, tau, std_dev_u, tau_u, precision = "double") {
  .drw_model_u("drw_structure_function_u", x, std_dev, tau, std_dev_u, tau_u, precision)
}
#' Give the damped random walk power density with its standard uncertainty.
#' @examples
#' drw_power_u(1, 1.5, 2, 0.1, 0.1)
drw_power_u <- function(x, std_dev, tau, std_dev_u, tau_u, precision = "double") {
  .drw_model_u("drw_power_u", x, std_dev, tau, std_dev_u, tau_u, precision)
}
.power_law <- function(op, frequency, amplitude, knee_frequency, slope_low, slope_high, precision) {
  .call(op, list(frequency = .scalar(frequency, "frequency"), amplitude = .scalar(amplitude, "amplitude"),
      knee_frequency = .scalar(knee_frequency, "knee_frequency"), slope_low = .scalar(slope_low, "slope_low"),
      slope_high = .scalar(slope_high, "slope_high"), out = .zeros(1)), precision)$out
}
#' Give a bending power law with an amplitude, a knee frequency and two slopes.
#' @examples
#' bending_power_law(1, 3, 1, 1, 2)
bending_power_law <- function(frequency, amplitude, knee_frequency, slope_low, slope_high, precision = "double") {
  .power_law("bending_power_law", frequency, amplitude, knee_frequency, slope_low, slope_high, precision)
}
#' Give a broken power law with an amplitude, a break frequency and two slopes.
#' @examples
#' broken_power_law(1, 3, 1, 1, 2)
broken_power_law <- function(frequency, amplitude, knee_frequency, slope_low, slope_high, precision = "double") {
  .power_law("broken_power_law", frequency, amplitude, knee_frequency, slope_low, slope_high, precision)
}
.walk <- function(op, amplitude, tau, precision) {
  out <- .call(op, list(amplitude = .scalar(amplitude, "amplitude"), tau = .scalar(tau, "tau"), out = .zeros(2)), precision)$out
  names(out) <- c("std_dev", "tau")
  out
}
#' Make a damped random walk from the driving amplitude and the damping time.
#' @examples
#' drw_from_driving_amplitude(3, 2)
drw_from_driving_amplitude <- function(amplitude, tau, precision = "double") .walk("drw_from_driving_amplitude", amplitude, tau, precision)
#' Make a damped random walk from the structure function at infinite lag and the damping time.
#' @examples
#' drw_from_sf_infinity(3, 2)
drw_from_sf_infinity <- function(amplitude, tau, precision = "double") .walk("drw_from_sf_infinity", amplitude, tau, precision)
#' Give the log-likelihood of a light curve for a damped random walk with a known mean.
#' @examples
#' drw_log_likelihood(0:7, sin(0:7), rep(0.1, 8), 0.5, 1, 2)
drw_log_likelihood <- function(t, y, std_dev, mean, walk_std_dev, tau, precision = "double") {
  .call("drw_log_likelihood", list(t = .real(t, "t"), y = .real(y, "y"), std_dev = .real(std_dev, "std_dev"),
      mean = .scalar(mean, "mean"), walk_std_dev = .scalar(walk_std_dev, "walk_std_dev"), tau = .scalar(tau, "tau"),
      out = .zeros(1)), precision)$out
}
#' Find the best mean of a light curve for a damped random walk, its standard error and the log-likelihood.
#' @examples
#' drw_fit_mean(0:7, sin(0:7), rep(0.1, 8), 1, 2)
drw_fit_mean <- function(t, y, std_dev, walk_std_dev, tau, precision = "double") {
  out <- .call("drw_fit_mean", list(t = .real(t, "t"), y = .real(y, "y"), std_dev = .real(std_dev, "std_dev"),
      walk_std_dev = .scalar(walk_std_dev, "walk_std_dev"), tau = .scalar(tau, "tau"), out = .zeros(3)), precision)$out
  names(out) <- c("mean", "std_err", "log_likelihood")
  out
}
#' Simulate a damped random walk at the times t. The same seed gives the same values.
#' @examples
#' drw_simulate(0:7, rep(0.1, 8), 0.5, 1, 2, 7)
drw_simulate <- function(t, std_dev, mean, walk_std_dev, tau, seed, precision = "double") {
  t <- .real(t, "t")
  .call("drw_simulate", list(t = t, std_dev = .real(std_dev, "std_dev"), mean = .scalar(mean, "mean"),
      walk_std_dev = .scalar(walk_std_dev, "walk_std_dev"), tau = .scalar(tau, "tau"), seed = .seed(seed),
      out = .zeros(length(t))), precision)$out
}
