% Example of ricemath.spectralest: four calls and one error.
%
% Copyright (c) 2026 Kevin J. Rice
r = ricemath.spectralest.polar(3, 4, 0.25, 0.25, 0);
fprintf('amplitude %.12g, phase %.12g\n', r.amplitude, r.phase);
s = ricemath.spectralest.polar(single(3), single(4), 0.25, 0.25, 0);
fprintf('single amplitude %.12g, class %s\n', s.amplitude, class(s.amplitude));
n = ricemath.spectralest.fast_scratch_len(64, 1, 1);
fprintf('scratch length is a positive whole number: %d\n', n > 0 && n == floor(n));
p = ricemath.spectralest.false_alarm_probability(0.5, 100, 1, 1);
fprintf('false alarm probability is in 0 to 1: %d\n', p >= 0 && p <= 1);
[~, err] = ricemath.spectralest.polar(0, 0, 0, 0, 0);
fprintf('error status %d, kind %s\n', err.status, err.kind_name);
