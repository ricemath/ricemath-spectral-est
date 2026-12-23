function result = false_alarm_probability(power, samples, terms, fit_mean)
%FALSE_ALARM_PROBABILITY False alarm probability of a normalized Lomb-Scargle power.
%   result = ricemath.spectralest.false_alarm_probability(power, samples, terms, fit_mean)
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
result = ricemath_spectralest_call('false_alarm_probability', power, samples, terms, fit_mean);
end
