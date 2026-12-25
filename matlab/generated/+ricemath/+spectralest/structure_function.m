function [squared, pairs, err] = structure_function(t, y, std_dev, lag_edges, estimator)
%STRUCTURE_FUNCTION Call structure_function of the C library.
%   [squared, pairs] = ricemath.spectralest.structure_function(t, y, std_dev, lag_edges, estimator)
%   [squared, pairs, err] = ricemath.spectralest.structure_function(t, y, std_dev, lag_edges, estimator) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     t - real vector
%     y - real vector
%     std_dev - real vector
%     lag_edges - real vector
%     estimator - nonnegative integer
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
  [squared, pairs, err] = ricemath_spectralest_call(2, 'structure_function', t, y, std_dev, lag_edges, estimator);
else
  [squared, pairs] = ricemath_spectralest_call(2, 'structure_function', t, y, std_dev, lag_edges, estimator);
end
end
