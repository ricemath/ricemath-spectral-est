# This oracle is a separate C executable. It does not call the R bridge.
reference <- read.delim(file.path(Sys.getenv("RICEMATH_SPECTRAL_EST_ROOT"), "target/r-oracle.tsv"),
                        header = FALSE, quote = "", stringsAsFactors = FALSE)
expect_c <- function(op, fields, precision) {
  suffix <- if (precision == "single") "_f32" else ""
  for (name in names(fields)) {
    row <- reference[reference$V1 == paste0(op, suffix) & reference$V2 == name, ]
    expect_equal(nrow(row), 1)
    want <- as.double(strsplit(row$V3, ",", fixed = TRUE)[[1]])
    expect_equal(as.double(fields[[name]]), want, tolerance = if (precision == "double") 1e-11 else 2e-5,
                 info = paste(op, name, precision))
  }
}
power_fields <- function(r) {
  names(r)[names(r) == "std_dev"] <- "uncertainty_std_dev"
  r
}

test_that("Given each header export, when called from R, then it agrees with direct C", {
  j <- 0:15; x <- sin(0.7 * j) + 0.1 * j; w <- rep(1, 8)
  t <- j + 0.01 * sin(j); f <- 0.1 + 0.1 * (0:2)
  z <- complex(real = cos(2 * pi * 0.2 * j), imaginary = sin(2 * pi * 0.2 * j))
  covered <- character()
  for (p in c("double", "single")) {
    check <- function(op, fields) {
      expect_c(op, fields, p)
      covered <<- c(covered, paste0(op, if (p == "single") "_f32" else ""))
    }
    check("cosine_window", list(out = cosine_window("hann", "periodic", 8, p)))
    check("kaiser", list(out = kaiser(2, 8, p)))
    d <- dpss(2.5, 2, 16, p)
    check("dpss", list(out = as.vector(t(d$tapers)), ratios = d$ratios))
    check("coherent_gain", list(result = coherent_gain(w, p)))
    check("noise_bandwidth", list(result = noise_bandwidth(w, p)))
    check("polar", list(result = unlist(polar(3+4i, c(0.25, 0.25, 0), p))))
    check("welch", list(power = welch(x, 2, w, 4, precision = p)))
    check("welch_u", power_fields(welch(x, 2, w, 4, std_dev = 0.1, precision = p)))
    check("stft", list(out = flat(as.vector(t(stft(x, w, 2, precision = p)))), result = 5))
    s <- stft(x, w, 2, 0.1, p)
    check("stft_u", list(out = flat(as.vector(t(s$values))), variance = as.vector(t(s$variance)), result = nrow(s$values)))
    inverse <- matrix(c(8+0i, rep(0i, 4)), nrow = 1)
    back <- istft(inverse, w, 2, p)
    check("istft", list(out = back, result = length(back)))
    check("analytic_signal", list(out = flat(analytic_signal(x, precision = p))))
    a <- analytic_signal(x, 0.1, p)
    check("analytic_signal_u", list(out = flat(a$values), variance = as.vector(t(a$variance))))
    check("multitaper", list(power = multitaper(x, 2, 2.5, 3, precision = p)))
    check("multitaper_adaptive", list(power = multitaper_adaptive(x, 2, 2.5, 3, precision = p)))
    check("multitaper_f_test", list(f = multitaper_f_test(x, 2, 2.5, 3, p)))
    check("multitaper_u", power_fields(multitaper(x, 2, 2.5, 3, "adaptive", 0.1, p)))
    check("lomb_scargle", list(power = lomb_scargle(t, x, f, precision = p)))
    check("lomb_scargle_fast", list(power = lomb_scargle_fast(t, x, f, std_dev = 0.1, precision = p)))
    check("lomb_scargle_u", power_fields(lomb_scargle(t, x, f, std_dev = 0.1, precision = p)))
    check("fast_scratch_len", list(result = fast_scratch_len(3, precision = p)))
    check("false_alarm_probability", list(result = false_alarm_probability(0.5, 16, precision = p)))
    check("tone_frequency", list(result = tone_frequency(z, precision = p)))
    check("tone_frequency_u", list(result = unlist(tone_frequency(z, 0.01+0.02i, p))))
    check("naff", list(out = naff(z, 1, p)))
    stream <- welch_stream(2, w, 4, precision = p)
    check("welch_new", list(used = 0, result = 0, power = numeric(5)))
    stream$push(x)
    # Push retains all 16 samples. Finish returns the estimate of that record.
    check("welch_push", list(used = length(x)))
    check("welch_finish", list(power = stream$finish()))
    xc <- sin(0.7 * (0:7)) + 0.1 * (0:7); w8 <- rep(1, 8)
    check("periodogram", list(out = periodogram(xc, 2, w8, precision = p)))
    check("cross_spectrum", list(out = flat(cross_spectrum(xc, xc, 2, w8, 4, precision = p)), result = 1))
    check("transfer_h1", list(out = flat(transfer_h1(xc, xc, 2, w8, 4, precision = p)), result = 1))
    check("transfer_h2", list(out = flat(transfer_h2(xc, xc, 2, w8, 4, precision = p)), result = 1))
    check("coherence", list(out = coherence(x, x, 2, w8, 4, precision = p), result = 3))
    check("cross_spectrum_scratch_len", list(result = cross_spectrum_scratch_len(8, p)))
  }
  header <- readLines(file.path(Sys.getenv("RICEMATH_SPECTRAL_EST_ROOT"), "capi/include/ricemath_spectral_est.h"))
  declarations <- grep("^int32_t rm_spectralest_", header, value = TRUE)
  exports <- sub("^int32_t rm_spectralest_([a-z0-9_]+).*", "\\1", declarations)
  expect_setequal(covered, exports)
})
