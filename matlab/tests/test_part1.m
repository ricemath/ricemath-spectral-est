function test_part1()
    % TEST_PART1 Octave test blocks of the MEX gateway (part 1).
    %   Run with test('test_part1'). Expected bits come from one run of the Rust core
    %   (wasm/examples/fixture_results.rs, row polar:151).
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function bits = rm_bits(x)
%!  bits = lower(dec2hex(typecast(x, 'uint64'), 16));
%!endfunction

%!test
%! % polar: value 3+4i, variance 0.25, 0.25, covariance 0 (Rust bits).
%! r = ricemath.spectralest.polar(3, 4, 0.25, 0.25, 0);
%! assert(rm_bits(r.amplitude), '4014000000000000');
%! assert(rm_bits(r.amplitude_std_dev), '3fe0000000000000');

%!test
%! r = ricemath.spectralest.polar(3, 4, 0.25, 0.25, 0);
%! assert(rm_bits(r.phase), lower('3FEDAC670561BB4F'));
%! assert(rm_bits(r.phase_std_dev), lower('3FB999999999999A'));

%!test
%! % false_alarm_probability: the result is a probability in 0 to 1.
%! p = ricemath.spectralest.false_alarm_probability(0.5, 100, 1, 1);
%! assert(isa(p, 'double') && p >= 0 && p <= 1);
%! q = ricemath.spectralest.false_alarm_probability(single(0.5), 100, 1, 1);
%! assert(isa(q, 'single'));
%! assert(abs(double(q) - p) < 1e-4);

%!test
%! % fast_scratch_len gives a count, as a whole number.
%! n = ricemath.spectralest.fast_scratch_len(64, 1, 1);
%! assert(n > 0 && n == floor(n));

%!test
%! % Broadcast: the input shape is kept.
%! r = ricemath.spectralest.polar([3 3; 3 3], 4, 0.25, 0.25, 0);
%! assert(size(r.amplitude), [2 2]);
%! assert(all(r.amplitude(:) == 5));
%! n = ricemath.spectralest.fast_scratch_len([8; 16; 32], 1, 1);
%! assert(size(n), [3 1]);

%!test
%! % single in gives single out, with the f32 export.
%! r = ricemath.spectralest.polar(single(3), single(4), 0.25, 0.25, 0);
%! assert(class(r.amplitude), 'single');
%! assert(r.amplitude, single(5));

%!test
%! % A negative count is an invalid input.
%! try
%!   ricemath.spectralest.fast_scratch_len(-1, 1, 1);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:spectralest:invalid_input');
%! end

%!test
%! % A C status gives the identifier of the kind name (zero value is rejected).
%! try
%!   ricemath.spectralest.polar(0, 0, 0, 0, 0);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:spectralest:invalid_input');
%! end

%!test
%! % Inputs of different sizes are an error.
%! try
%!   ricemath.spectralest.polar([1 2], [1 2 3], 0.25, 0.25, 0);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:spectralest:invalid_input');
%! end

%!test
%! % The version equals the version of Cargo.toml.
%! text = fileread(fullfile('Cargo.toml'));
%! tok = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.spectralest.version(), tok{1});

%!test
%! % Every bound function has a wrapper.
%! names = ricemath_spectralest_call('functions');
%! assert(numel(names) >= 3);
%! for k = 1:numel(names)
%!   assert(is_function_handle(str2func(['ricemath.spectralest.' names{k}])));
%! end
