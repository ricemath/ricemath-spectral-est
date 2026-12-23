function [result, err] = coherent_gain(window)
%COHERENT_GAIN Call coherent_gain of the C library.
%   result = ricemath.spectralest.coherent_gain(window)
%   [result, err] = ricemath.spectralest.coherent_gain(window) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     window - real vector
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
  [result, err] = ricemath_spectralest_call(1, 'coherent_gain', window);
else
  result = ricemath_spectralest_call(1, 'coherent_gain', window);
end
end
