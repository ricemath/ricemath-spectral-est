function [out, variance, err] = analytic_signal_u(x, std_dev)
%ANALYTIC_SIGNAL_U Call analytic_signal_u of the C library.
%   [out, variance] = ricemath.spectralest.analytic_signal_u(x, std_dev)
%   [out, variance, err] = ricemath.spectralest.analytic_signal_u(x, std_dev) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     x - real vector
%     std_dev - real vector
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
  [out, variance, err] = ricemath_spectralest_call(2, 'analytic_signal_u', x, std_dev);
else
  [out, variance] = ricemath_spectralest_call(2, 'analytic_signal_u', x, std_dev);
end
end
