function [out, result, err] = cross_spectrum(x, y, rate, window, overlap, detrend, scaling)
%CROSS_SPECTRUM Call cross_spectrum of the C library.
%   [out, result] = ricemath.spectralest.cross_spectrum(x, y, rate, window, overlap, detrend, scaling)
%   [out, result, err] = ricemath.spectralest.cross_spectrum(x, y, rate, window, overlap, detrend, scaling) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     x - real vector
%     y - real vector
%     rate - real number
%     window - real vector
%     overlap - nonnegative integer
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
if nargout > 2
  [out, result, err] = ricemath_spectralest_call(2, 'cross_spectrum', x, y, rate, window, overlap, detrend, scaling);
else
  [out, result] = ricemath_spectralest_call(2, 'cross_spectrum', x, y, rate, window, overlap, detrend, scaling);
end
end
