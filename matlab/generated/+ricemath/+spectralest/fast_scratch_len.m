function [result, err] = fast_scratch_len(count, terms, fit_mean)
%FAST_SCRATCH_LEN Number of doubles that the fast Lomb-Scargle scratch buffer needs.
%   result = ricemath.spectralest.fast_scratch_len(count, terms, fit_mean)
%   [result, err] = ricemath.spectralest.fast_scratch_len(count, terms, fit_mean) gives the C status in
%   err and does not throw for a C status (err is [] on success).
%
%   Inputs are real arrays. Scalars broadcast; other inputs have one size.
%   A single input calls the f32 export and gives single.
%     count - number of frequencies, a nonnegative integer
%     terms - number of harmonic terms, a nonnegative integer
%     fit_mean - 0 or 1: fit a mean term
%
%   Output: number of doubles (a count).
%
%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,
%   :null_pointer and :internal, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
if nargout > 1
  [result, err] = ricemath_spectralest_call(1, 'fast_scratch_len', count, terms, fit_mean);
else
  result = ricemath_spectralest_call(1, 'fast_scratch_len', count, terms, fit_mean);
end
end
