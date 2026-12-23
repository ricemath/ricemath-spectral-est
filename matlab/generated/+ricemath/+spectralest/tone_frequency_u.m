function [result, err] = tone_frequency_u(x, std_dev)
%TONE_FREQUENCY_U Call tone_frequency_u of the C library.
%   result = ricemath.spectralest.tone_frequency_u(x, std_dev)
%   [result, err] = ricemath.spectralest.tone_frequency_u(x, std_dev) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     x - complex vector
%     std_dev - complex vector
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
  [result, err] = ricemath_spectralest_call(1, 'tone_frequency_u', x, std_dev);
else
  result = ricemath_spectralest_call(1, 'tone_frequency_u', x, std_dev);
end
end
