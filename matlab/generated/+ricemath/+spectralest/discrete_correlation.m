function [correlation, std_err, pairs, err] = discrete_correlation(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges)
%DISCRETE_CORRELATION Call discrete_correlation of the C library.
%   [correlation, std_err, pairs] = ricemath.spectralest.discrete_correlation(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges)
%   [correlation, std_err, pairs, err] = ricemath.spectralest.discrete_correlation(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     t_a - real vector
%     a - real vector
%     std_dev_a - real vector
%     t_b - real vector
%     b - real vector
%     std_dev_b - real vector
%     lag_edges - real vector
%
%   Outputs are column vectors; a matrix has one column for each taper or frame;
%   a variance output has the columns real, imaginary and covariance. The buffer
%   sizes follow docs/c-api.md and need no scratch argument.
%
%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,
%   :null_pointer and :internal, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
if nargout > 3
  [correlation, std_err, pairs, err] = ricemath_spectralest_call(3, 'discrete_correlation', t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges);
else
  [correlation, std_err, pairs] = ricemath_spectralest_call(3, 'discrete_correlation', t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges);
end
end
