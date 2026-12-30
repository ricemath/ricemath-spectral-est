function test_shapes()
    % TEST_SHAPES Octave test blocks of the wrappers with slice and buffer arguments.
    %   Run with test('test_shapes'). Expected bits come from one run of the Rust core
    %   (wasm/examples/fixture_results.rs, rows kaiser:46, cosine_window:35, dpss:78,
    %   dpss_ratios:79 and analytic_signal:118).
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function bits = rm_bits(x)
%!  b = typecast(double(x(:)), 'uint8');
%!  b = reshape(b, 8, []);
%!  bits = lower(reshape(dec2hex(b(end:-1:1, :), 2)', 16, []).');
%!endfunction

%!function check_id(f, id)
%!  try
%!    f();
%!    error('no error');
%!  catch err
%!    assert(err.identifier, id);
%!  end
%!endfunction

%!test
%! % kaiser beta 5, n 5 (Rust bits, row kaiser:46); output is a column.
%! k = ricemath.spectralest.kaiser(5, 5);
%! assert(size(k), [5 1]);
%! % The route allows 8 eps against the oracle, so compare values, not bits.
%! want = hex2num(['3fa2cbc5236c9fa0'; '3fe1b0f631cc9787'; '3ff0000000000000'; ...
%!                 '3fe1b0f631cc9787'; '3fa2cbc5236c9fa0']);
%! assert(k, want, 8 * eps * abs(want));

%!test
%! % Hann (1), symmetric (0), n 5 (Rust bits, row cosine_window:35).
%! w = ricemath.spectralest.cosine_window(1, 0, 5);
%! assert(rm_bits(w), ['0000000000000000'; '3fe0000000000000'; '3ff0000000000000'; ...
%!                     '3fe0000000000000'; '0000000000000000']);

%!test
%! % dpss half bandwidth 2.5, 4 tapers, n 16 (Rust bits, rows dpss:78, dpss_ratios:79).
%! [t, r] = ricemath.spectralest.dpss(2.5, 4, 16);
%! assert(size(t), [16 4]);
%! assert(rm_bits(t(1)), '3f7d02c6b5c18ed5');
%! assert(rm_bits(r), ['3feffffcac720fd0'; '3fefff2110c9996f'; ...
%!                     '3fefe776e59aa929'; '3fee9ff8bde79aa4']);

%!test
%! % analytic_signal of one value 0.46875 (Rust bits, row analytic_signal:118).
%! a = ricemath.spectralest.analytic_signal(0.46875);
%! assert(size(a), [1 1]);
%! assert(rm_bits(real(a)), '3fde000000000000');
%! assert(rm_bits(imag(a)), '0000000000000000');

%!test
%! % Scalar window results are real numbers.
%! g = ricemath.spectralest.coherent_gain([1 1 1 1]);
%! assert(abs(g - 1) < 1e-12);
%! assert(abs(ricemath.spectralest.noise_bandwidth([1 1 1 1]) - 1) < 1e-12);

%!test
%! % welch of a constant input with a rectangular taper: column vector result.
%! p = ricemath.spectralest.welch(ones(1, 8), 1, ones(1, 4), 0, 0, 0);
%! assert(size(p), [3 1]);

%!test
%! % An empty slice is allowed where Rust allows it: the error is the C status,
%! % not a gateway fault.
%! check_id(@() ricemath.spectralest.analytic_signal([]), ...
%!          'ricemath:spectralest:invalid_input');

%!test
%! % A bad length: n of zero for kaiser.
%! check_id(@() ricemath.spectralest.kaiser(5, 0), 'ricemath:spectralest:length');

%!test
%! check_id(@() ricemath.spectralest.welch([1 2 3], 1, [1 2 3 4 5], 0, 0, 0), ...
%!          'ricemath:spectralest:length');
%! check_id(@() ricemath.spectralest.stft([1 2 3 4], [1 2 3 4 5 6], 1), ...
%!          'ricemath:spectralest:length');
%! check_id(@() ricemath.spectralest.lomb_scargle([1 2 3], [1 2], [1 1 1], 0.1, 1, 1), ...
%!          'ricemath:spectralest:length');
