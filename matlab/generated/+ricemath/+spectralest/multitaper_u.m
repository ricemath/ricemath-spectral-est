function [power, uncertainty_std_dev, bias, degrees_of_freedom, err] = multitaper_u(x, std_dev, rate, half_bandwidth, taper_count, weighting)
%MULTITAPER_U Call multitaper_u of the C library.
%   [power, uncertainty_std_dev, bias, degrees_of_freedom] = ricemath.spectralest.multitaper_u(x, std_dev, rate, half_bandwidth, taper_count, weighting)
%   [power, uncertainty_std_dev, bias, degrees_of_freedom, err] = ricemath.spectralest.multitaper_u(x, std_dev, rate, half_bandwidth, taper_count, weighting) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     x - real vector
%     std_dev - real vector
%     rate - real number
%     half_bandwidth - real number
%     taper_count - nonnegative integer
%     weighting - nonnegative integer
%
%   Outputs are column vectors; a matrix has one column for each taper or frame;
%   a variance output has the columns real, imaginary and covariance. The buffer
%   sizes follow docs/c-api.md and need no scratch argument.
%
%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,
%   :null_pointer and :internal, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
if nargout > 4
  [power, uncertainty_std_dev, bias, degrees_of_freedom, err] = ricemath_spectralest_call(4, 'multitaper_u', x, std_dev, rate, half_bandwidth, taper_count, weighting);
else
  [power, uncertainty_std_dev, bias, degrees_of_freedom] = ricemath_spectralest_call(4, 'multitaper_u', x, std_dev, rate, half_bandwidth, taper_count, weighting);
end
end
