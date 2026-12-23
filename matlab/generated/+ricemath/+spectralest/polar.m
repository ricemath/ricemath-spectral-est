function [result, err] = polar(value_re, value_im, variance_re, variance_im, variance_covariance)
%POLAR Amplitude and phase, with standard uncertainties, of a complex value.
%   result = ricemath.spectralest.polar(value_re, value_im, variance_re, variance_im, variance_covariance)
%   [result, err] = ricemath.spectralest.polar(value_re, value_im, variance_re, variance_im, variance_covariance) gives the C status in
%   err and does not throw for a C status (err is [] on success).
%
%   Inputs are real arrays. Scalars broadcast; other inputs have one size.
%   A single input calls the f32 export and gives single.
%     value_re - real part of the value, sample units
%     value_im - imaginary part of the value, sample units
%     variance_re - variance of the real part, sample units squared
%     variance_im - variance of the imaginary part, sample units squared
%     variance_covariance - covariance of real and imaginary part, sample units squared
%
%   Output: struct with amplitude (sample units), amplitude_std_dev, phase (radians), phase_std_dev.
%
%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,
%   :null_pointer and :internal, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
if nargout > 1
  [result, err] = ricemath_spectralest_call(1, 'polar', value_re, value_im, variance_re, variance_im, variance_covariance);
else
  result = ricemath_spectralest_call(1, 'polar', value_re, value_im, variance_re, variance_im, variance_covariance);
end
end
