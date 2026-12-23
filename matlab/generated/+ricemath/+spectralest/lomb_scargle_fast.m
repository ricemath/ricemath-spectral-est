function [power, err] = lomb_scargle_fast(t, y, std_dev, frequencies, terms, fit_mean)
%LOMB_SCARGLE_FAST Call lomb_scargle_fast of the C library.
%   power = ricemath.spectralest.lomb_scargle_fast(t, y, std_dev, frequencies, terms, fit_mean)
%   [power, err] = ricemath.spectralest.lomb_scargle_fast(t, y, std_dev, frequencies, terms, fit_mean) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     t - real vector
%     y - real vector
%     std_dev - real vector
%     frequencies - real vector
%     terms - nonnegative integer
%     fit_mean - nonnegative integer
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
  [power, err] = ricemath_spectralest_call(1, 'lomb_scargle_fast', t, y, std_dev, frequencies, terms, fit_mean);
else
  power = ricemath_spectralest_call(1, 'lomb_scargle_fast', t, y, std_dev, frequencies, terms, fit_mean);
end
end
