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
