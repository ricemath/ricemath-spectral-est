function [out, variance, result, err] = stft_u(x, std_dev, window, hop)
%STFT_U Call stft_u of the C library.
%   [out, variance, result] = ricemath.spectralest.stft_u(x, std_dev, window, hop)
%   [out, variance, result, err] = ricemath.spectralest.stft_u(x, std_dev, window, hop) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     x - real vector
%     std_dev - real vector
%     window - real vector
%     hop - nonnegative integer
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
  [out, variance, result, err] = ricemath_spectralest_call(3, 'stft_u', x, std_dev, window, hop);
else
  [out, variance, result] = ricemath_spectralest_call(3, 'stft_u', x, std_dev, window, hop);
end
end
