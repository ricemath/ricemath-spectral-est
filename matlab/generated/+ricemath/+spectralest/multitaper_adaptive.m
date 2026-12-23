function power = multitaper_adaptive(x, rate, half_bandwidth, taper_count)
%MULTITAPER_ADAPTIVE Call multitaper_adaptive of the C library.
%   power = ricemath.spectralest.multitaper_adaptive(x, rate, half_bandwidth, taper_count)
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     x - real vector
%     rate - real number
%     half_bandwidth - real number
%     taper_count - nonnegative integer
%
%   Outputs are column vectors; a matrix has one column for each taper or frame;
%   a variance output has the columns real, imaginary and covariance. The buffer
%   sizes follow docs/c-api.md and need no scratch argument.
%
%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,
%   :null_pointer and :internal, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
power = ricemath_spectralest_call('multitaper_adaptive', x, rate, half_bandwidth, taper_count);
end
