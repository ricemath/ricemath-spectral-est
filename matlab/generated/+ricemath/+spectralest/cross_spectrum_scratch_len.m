function [result, err] = cross_spectrum_scratch_len(n)
%CROSS_SPECTRUM_SCRATCH_LEN Call cross_spectrum_scratch_len of the C library.
%   result = ricemath.spectralest.cross_spectrum_scratch_len(n)
%   [result, err] = ricemath.spectralest.cross_spectrum_scratch_len(n) gives the C status in
%   err and does not throw for a C status (err is [] on success).
%
%   Inputs are real arrays. Scalars broadcast; other inputs have one size.
%   A single input calls the f32 export and gives single.
%     n - real number
%
%   Output: result.
%
%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,
%   :null_pointer and :internal, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
if nargout > 1
  [result, err] = ricemath_spectralest_call(1, 'cross_spectrum_scratch_len', n);
else
  result = ricemath_spectralest_call(1, 'cross_spectrum_scratch_len', n);
end
end
