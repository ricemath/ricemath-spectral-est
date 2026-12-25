function [out, err] = periodogram(x, rate, window, detrend, scaling)
%PERIODOGRAM Call periodogram of the C library.
%   out = ricemath.spectralest.periodogram(x, rate, window, detrend, scaling)
%   [out, err] = ricemath.spectralest.periodogram(x, rate, window, detrend, scaling) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     x - real vector
%     rate - real number
%     window - real vector
%     detrend - nonnegative integer
%     scaling - nonnegative integer
%
%   Outputs are column vectors; a matrix has one column for each taper or frame;
%   a variance output has the columns real, imaginary and covariance. The buffer
%   sizes follow docs/c-api.md and need no scratch argument.
%
%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,
%   :null_pointer and :internal, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
if nargout > 1
  [out, err] = ricemath_spectralest_call(1, 'periodogram', x, rate, window, detrend, scaling);
else
  out = ricemath_spectralest_call(1, 'periodogram', x, rate, window, detrend, scaling);
end
end
