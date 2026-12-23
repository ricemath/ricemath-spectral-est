library(testthat)
library(rmathspectralest)

test_that("Given a window fixture, when called in R, then it matches", {
  expect_equal(cosine_window("hann", "periodic", 4), c(0, 0.5, 1, 0.5))
})

test_that("Given rejected input, when called, then an error leaves R running", {
  expect_error(kaiser(NaN, 4), "beta")
  expect_equal(coherent_gain(c(1, 1)), 1)
})
