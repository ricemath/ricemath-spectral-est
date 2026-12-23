function [out, ratios, err] = dpss(half_bandwidth, count, n)
%DPSS Call dpss of the C library.
%   [out, ratios] = ricemath.spectralest.dpss(half_bandwidth, count, n)
%   [out, ratios, err] = ricemath.spectralest.dpss(half_bandwidth, count, n) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     half_bandwidth - real number
%     count - nonnegative integer
%     n - nonnegative integer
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
  [out, ratios, err] = ricemath_spectralest_call(2, 'dpss', half_bandwidth, count, n);
else
  [out, ratios] = ricemath_spectralest_call(2, 'dpss', half_bandwidth, count, n);
end
end
