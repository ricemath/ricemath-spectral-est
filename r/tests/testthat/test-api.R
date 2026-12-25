# Given the repository fixtures, when R calls the C API, then the results agree.
fixtures <- read.delim(file.path(Sys.getenv("RICEMATH_SPECTRAL_EST_ROOT"), "tests/fixtures/values.tsv"),
                       skip = 1, quote = "", comment.char = "", stringsAsFactors = FALSE)
rows <- function(name) fixtures[fixtures$function. == name, , drop = FALSE]
nums <- function(x) as.double(strsplit(x, ",", fixed = TRUE)[[1]])
check_rows <- function(name, run, factor = 256) {
  cases <- rows(name)
  expect_gt(nrow(cases), 0)
  for (j in seq_len(nrow(cases))) {
    row <- cases[j, ]
    args <- strsplit(row$args, ";", fixed = TRUE)[[1]]
    got <- run(args, nums(row$value))
    want <- nums(row$value)
    expect_length(got, length(want))
    expect_lte(max(abs(got - want)), factor * .Machine$double.eps * if (is.na(row$scale)) 1 else as.double(row$scale))
  }
}

test_that("Given window and taper fixtures, when called, then results agree", {
  check_rows("cosine_window", function(a, v) cosine_window(a[1], a[2], as.double(a[3])))
  check_rows("kaiser", function(a, v) kaiser(as.double(a[1]), as.double(a[2])))
  check_rows("dpss", function(a, v) as.vector(t(dpss(as.double(a[2]), as.double(a[3]), as.double(a[1]))$tapers)))
  check_rows("dpss_ratios", function(a, v) dpss(as.double(a[2]), as.double(a[3]), as.double(a[1]))$ratios)
  check_rows("polar", function(a, v) unlist(polar(complex(real = as.double(a[1]), imaginary = as.double(a[2])), as.double(a[3:5]))), 4096)
})

test_that("Given spectrum and frame fixtures, when called, then results agree", {
  check_rows("welch", function(a, v) {
    w <- cosine_window(a[4], "periodic", as.double(a[2]))
    got <- welch(nums(a[7]), as.double(a[1]), w, as.double(a[3]), a[5], a[6])
    c(v[seq_along(got)], got)
  })
  check_rows("stft", function(a, v) {
    w <- cosine_window("hann", "periodic", as.double(a[1]))
    flat(as.vector(t(stft(nums(a[3]), w, as.double(a[2])))))
  })
  check_rows("analytic_signal", function(a, v) flat(analytic_signal(nums(a[1]))))
  for (name in c("multitaper", "multitaper_adaptive", "multitaper_f_test")) {
    check_rows(name, function(a, v) get(name)(nums(a[4]), as.double(a[1]), as.double(a[2]), as.double(a[3])))
  }
  check_rows("lomb_scargle", function(a, v) lomb_scargle(nums(a[3]), nums(a[4]), nums(a[6]),
      as.double(a[1]), a[2] == "1", nums(a[5]))$power)
  cases <- rows("tone")
  expect_gt(nrow(cases), 0)
  for (j in seq_len(nrow(cases))) {
    a <- strsplit(cases$args[j], ";", fixed = TRUE)[[1]]
    frequency <- as.double(cases$value[j])
    x <- as.double(a[2]) * exp(2i * pi * (frequency * (0:(as.integer(a[1]) - 1)) + as.double(a[3])))
    expect_equal(tone_frequency(x), frequency, tolerance = 1e-10)
    expect_equal(naff(x, 1), tone_frequency(x), tolerance = 0)
  }
})

test_that("Given rejected inputs, when called, then errors are catchable and R continues", {
  for (precision in c("double", "single")) {
    for (bad in list(-1, NaN, Inf, c(1, 2, 3))) {
      err <- tryCatch(welch(sin(1:16), 2, rep(1, 8), std_dev = bad, precision = precision), error = identity)
      expect_s3_class(err, "spectralest_error")
      expect_equal(err$argument, "std_dev")
      expect_true(nzchar(err$reason))
      expect_gt(err$status, 0)
    }
    expect_error(kaiser(NaN, 4, precision), "beta")
    expect_error(cosine_window("bad", "periodic", 4, precision), "window")
    expect_error(welch(1:8, 1, numeric(), precision = precision))
    expect_error(stft(1:8, rep(1, 4), 0, precision = precision))
    expect_error(naff(rep(0i, 8), 0, precision), "count")
    expect_error(analytic_signal(1:8, -0.5, precision), "std_dev")
    expect_error(tone_frequency(rep(1+0i, 8), -1, precision), "std_dev")
    expect_error(polar(1i, c(1, 2), precision), "variance")
    expect_error(fast_scratch_len(-1, precision = precision), "count")
    expect_error(fast_scratch_len(1.5, precision = precision), "count")
    expect_error(lomb_scargle(1:4, 1:4, 0.1, fit_mean = NA, precision = precision), "fit_mean")
    expect_equal(coherent_gain(c(1, 1), precision), 1)
  }
})

test_that("Given independent sample errors, when transforms run, then values are unchanged", {
  x <- sin(0.7 * (0:31)) + 0.1 * (0:31); w <- rep(1, 8)
  for (precision in c("double", "single")) {
    expect_equal(welch(x, 2, w, std_dev = 0, precision = precision)$power, welch(x, 2, w, precision = precision), tolerance = 0)
    expect_true(all(welch(x, 2, w, std_dev = 0, precision = precision)$std_dev == 0))
    expect_equal(stft(x, w, 4, 0, precision)$values, stft(x, w, 4, precision = precision), tolerance = 0)
    expect_true(all(stft(x, w, 4, 0, precision)$variance == 0))
    expect_equal(analytic_signal(x, 0, precision)$values, analytic_signal(x, precision = precision), tolerance = 0)
    expect_true(all(analytic_signal(x, 0, precision)$variance == 0))
    expect_equal(istft(stft(x, w, 4, precision = precision), w, 4, precision), x, tolerance = if (precision == "double") 1e-12 else 1e-5)
    s <- welch_stream(2, w, 4, precision = precision)
    s$push(x[1:10]); s$push(numeric()); s$push(x[11:32])
    expect_equal(s$finish(), welch(x, 2, w, 4, precision = precision), tolerance = 0)
    expect_equal(s$finish(), s$finish(), tolerance = 0)
    expect_error(s$push("bad"))
    expect_equal(s$finish(), welch(x, 2, w, 4, precision = precision), tolerance = 0)
  }
})

test_that("Given a light curve or walk call with bad input, when called, then R reports a condition", {
  for (p in c("double", "single")) {
    expect_error(excess_variance(1, 0.1, p), class = "spectralest_error")
    expect_error(correlation_interval(1.5, 10, p), class = "spectralest_error")
    expect_error(structure_function(0:3, 0:3, rep(0.1, 4), 1, precision = p), class = "spectralest_error")
    expect_error(drw_covariance(1, -1, 2, p), class = "spectralest_error")
    expect_error(drw_simulate(0:3, rep(0.1, 4), 0, 1, 2, -1, p), class = "spectralest_error")
  }
  expect_equal(drw_simulate(0:7, rep(0.1, 8), 0.5, 1, 2, 7), drw_simulate(0:7, rep(0.1, 8), 0.5, 1, 2, 7), tolerance = 0)
})

test_that("Given malformed scalar arguments, when called, then R reports a condition", {
  for (p in c("double", "single")) {
    expect_error(kaiser(c(1, 2), 4, p), class = "spectralest_error")
    expect_error(welch(1:8, c(1, 2), rep(1, 4), precision = p), class = "spectralest_error")
    expect_error(polar(c(1i, 2i), c(0, 0, 0), p), class = "spectralest_error")
    expect_error(coherent_gain("bad", p), class = "spectralest_error")
  }
})
