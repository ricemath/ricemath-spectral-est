function [result, err] = false_alarm_probability(power, samples, terms, fit_mean)
%FALSE_ALARM_PROBABILITY False alarm probability of a normalized Lomb-Scargle power.
%   result = ricemath.spectralest.false_alarm_probability(power, samples, terms, fit_mean)
%   [result, err] = ricemath.spectralest.false_alarm_probability(power, samples, terms, fit_mean) gives the C status in
%   err and does not throw for a C status (err is [] on success).
%
%   Inputs are real arrays. Scalars broadcast; other inputs have one size.
%   A single input calls the f32 export and gives single.
%     power - normalized power, dimensionless
%     samples - number of samples, a nonnegative integer
%     terms - number of harmonic terms, a nonnegative integer
%     fit_mean - 0 or 1: fit a mean term
%
%   Output: probability, dimensionless.
%
%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,
%   :null_pointer and :internal, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
if nargout > 1
  [result, err] = ricemath_spectralest_call(1, 'false_alarm_probability', power, samples, terms, fit_mean);
else
  result = ricemath_spectralest_call(1, 'false_alarm_probability', power, samples, terms, fit_mean);
end
end
