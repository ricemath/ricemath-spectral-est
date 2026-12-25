function [correlation, pairs, err] = interpolated_cross_correlation(t_a, a, t_b, b, lags, mode, min_pairs)
%INTERPOLATED_CROSS_CORRELATION Call interpolated_cross_correlation of the C library.
%   [correlation, pairs] = ricemath.spectralest.interpolated_cross_correlation(t_a, a, t_b, b, lags, mode, min_pairs)
%   [correlation, pairs, err] = ricemath.spectralest.interpolated_cross_correlation(t_a, a, t_b, b, lags, mode, min_pairs) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     t_a - real vector
%     a - real vector
%     t_b - real vector
%     b - real vector
%     lags - real vector
%     mode - nonnegative integer
%     min_pairs - nonnegative integer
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
  [correlation, pairs, err] = ricemath_spectralest_call(2, 'interpolated_cross_correlation', t_a, a, t_b, b, lags, mode, min_pairs);
else
  [correlation, pairs] = ricemath_spectralest_call(2, 'interpolated_cross_correlation', t_a, a, t_b, b, lags, mode, min_pairs);
end
end
