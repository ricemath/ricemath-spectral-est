function test_replay()
    % TEST_REPLAY Octave test blocks: replay of the fixture results of the Rust core.
    %   The file named by RICEMATH_SPECTRAL_EST_RESULTS holds one R line for each fixture row
    %   (format: wasm/examples/fixture_results.rs). Each row runs through the public wrappers
    %   and must give the same status, result bits and detail field as the Rust core.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function path = rm_results_path()
%!  path = getenv('RICEMATH_SPECTRAL_EST_RESULTS');
%!  if isempty(path)
%!    error('RICEMATH_SPECTRAL_EST_RESULTS is not set: it names the fixture results file');
%!  end
%!endfunction

%!function text = rm_hex(x)
%!  parts = typecast(double(x(:)), 'uint32');
%!  text = cell(1, numel(x));
%!  for k = 1:numel(x)
%!    text{k} = sprintf('%08x%08x', parts(2 * k), parts(2 * k - 1));
%!  end
%!endfunction

%!function x = rm_dbl(text)
%!  x = typecast(uint32([hex2dec(text(9:16)), hex2dec(text(1:8))]), 'double');
%!endfunction

%!function items = rm_args(field)
%!  % Items: text, integer (as double) or vector (n then elements) or double.
%!  tok = strsplit(field, ',');
%!  items = {};
%!  k = 1;
%!  while k <= numel(tok)
%!    t = tok{k};
%!    if t(1) == 't'
%!      items{end + 1} = char(hex2dec(reshape(t(2:end), 2, []).')).';
%!    elseif t(1) == 'i'
%!      items{end + 1} = str2double(t(2:end));
%!    elseif t(1) == 'n' && numel(t) < 16
%!      n = str2double(t(2:end));
%!      v = zeros(n, 1);
%!      for j = 1:n
%!        v(j) = rm_dbl(tok{k + j});
%!      end
%!      items{end + 1} = v;
%!      k = k + n;
%!    else
%!      items{end + 1} = rm_dbl(t);
%!    end
%!    k = k + 1;
%!  end
%!endfunction

%!function code = rm_code(name)
%!  names = {'rectangular', 'hann', 'hamming', 'blackman', 'blackman_harris', 'flat_top'};
%!  code = find(strcmp(names, name)) - 1;
%!  if isempty(code)
%!    error('unknown window name %s', name);
%!  end
%!endfunction

%!function x = rm_tone_input(a, fixture_value)
%!  % The input of the tone row: the Rust program builds it from the fixture frequency.
%!  n = a{1};
%!  ph = 2 * pi * (fixture_value * (0:n - 1).' + a{3});
%!  x = a{2} * (cos(ph) + 1i * sin(ph));
%!endfunction

%!function value = rm_fixture_value(case_line)
%!  lines = strsplit(fileread(fullfile('tests', 'fixtures', 'values.tsv')), "\n");
%!  cols = strsplit(lines{case_line}, "\t", 'CollapseDelimiters', false);
%!  value = str2double(cols{4});
%!endfunction

%!function [vals, err] = rm_call(name, a, case_line)
%!  % Run one fixture function through the wrappers; vals is the flat list of doubles.
%!  err = [];
%!  switch name
%!    case 'cosine_window'
%!      [r, err] = ricemath.spectralest.cosine_window(rm_code(a{1}), double(strcmp(a{2}, ...
%!          'periodic')), a{3});
%!    case 'kaiser'
%!      [r, err] = ricemath.spectralest.kaiser(a{1}, a{2});
%!    case {'dpss', 'dpss_ratios'}
%!      [r, q, err] = ricemath.spectralest.dpss(a{2}, a{3}, a{1});
%!      if strcmp(name, 'dpss_ratios')
%!        r = q;
%!      end
%!    case 'welch'
%!      w = ricemath.spectralest.cosine_window(rm_code(a{4}), 1, a{2});
%!      [r, err] = ricemath.spectralest.welch(a{7}, a{1}, w, str2double(a{3}), ...
%!          double(~strcmp(a{5}, 'none')), ...
%!                         double(~strcmp(a{6}, 'density')));
%!    case 'stft'
%!      w = ricemath.spectralest.cosine_window(1, 1, a{1});
%!      [r, ~, err] = ricemath.spectralest.stft(a{3}, w, a{2});
%!    case 'analytic_signal'
%!      [r, err] = ricemath.spectralest.analytic_signal(a{1});
%!    case 'multitaper'
%!      [r, err] = ricemath.spectralest.multitaper(a{4}, a{1}, a{2}, a{3});
%!    case 'multitaper_adaptive'
%!      [r, err] = ricemath.spectralest.multitaper_adaptive(a{4}, a{1}, a{2}, a{3});
%!    case 'multitaper_f_test'
%!      [r, err] = ricemath.spectralest.multitaper_f_test(a{4}, a{1}, a{2}, a{3});
%!    case 'lomb_scargle'
%!      [r, err] = ricemath.spectralest.lomb_scargle(a{3}, a{4}, a{5}, a{6}, a{1}, a{2});
%!    case 'tone'
%!      [r, err] = ricemath.spectralest.tone_frequency(rm_tone_input(a, ...
%!          rm_fixture_value(case_line)));
%!    case 'polar'
%!      [r, err] = ricemath.spectralest.polar(a{1}, a{2}, a{3}, a{4}, a{5});
%!      if isempty(err)
%!        r = [r.amplitude, r.amplitude_std_dev, r.phase, r.phase_std_dev];
%!      end
%!    otherwise
%!      error('no wrapper mapping for fixture function %s', name);
%!  end
%!  if ~isempty(err)
%!    vals = [];
%!  elseif ~isreal(r) || any(strcmp(name, {'analytic_signal', 'stft'}))
%!    % Octave drops a zero imaginary part, so these complex outputs always give pairs.
%!    vals = reshape([real(r(:)).'; imag(r(:)).'], 1, []);
%!  else
%!    vals = r(:).';
%!  end
%!endfunction

%!function names = rm_unreplayed()
%!  % Bound functions that no fixture row names (the list fails the test when it changes).
%!  names = {'analytic_signal_u', 'coherent_gain', 'false_alarm_probability', ...
%!           'fast_scratch_len', 'istft', 'lomb_scargle_fast', 'lomb_scargle_u', ...
%!           'multitaper_u', 'naff', 'noise_bandwidth', 'stft_u', 'tone_frequency_u', ...
%!           'welch_u', ...
%!           'bending_power_law', 'broken_power_law', 'coherence', 'correlation_interval', ...
%!           'cross_spectrum', 'cross_spectrum_scratch_len', 'discrete_correlation', ...
%!           'drw_covariance', 'drw_covariance_u', 'drw_fit_mean', 'drw_from_driving_amplitude', ...
%!           'drw_from_sf_infinity', 'drw_log_likelihood', 'drw_power', 'drw_power_u', ...
%!           'drw_simulate', 'drw_structure_function', 'drw_structure_function_u', ...
%!           'excess_variance', 'interpolated_cross_correlation', 'periodogram', ...
%!           'structure_function', 'transfer_h1', 'transfer_h2'};
%!  % The last 24 names have no row in the fixture results file. test_cross.m replays them from
%!  % cross.tsv and drw.tsv.
%!endfunction

%!test
%! % Given the variable unset, when the path is read, then the error names the variable.
%! old = getenv('RICEMATH_SPECTRAL_EST_RESULTS');
%! setenv('RICEMATH_SPECTRAL_EST_RESULTS', '');
%! try
%!   rm_results_path();
%!   failed = false;
%! catch caught
%!   failed = ~isempty(strfind(caught.message, 'RICEMATH_SPECTRAL_EST_RESULTS'));
%! end
%! setenv('RICEMATH_SPECTRAL_EST_RESULTS', old);
%! assert(failed);

%!test
%! % Given the results file, when every R line runs through the wrappers, then status, bits
%! % and detail agree with the Rust core.
%! lines = strsplit(strtrim(fileread(rm_results_path())), "\n");
%! total = 0;
%! seen = {};
%! diffs = {};
%! finish = '';
%! t0 = tic();
%! for k = 1:numel(lines)
%!   if strncmp(lines{k}, 'END', 3)
%!     finish = strtrim(lines{k}(4:end));
%!     continue
%!   elseif lines{k}(1) ~= 'R'
%!     continue
%!   end
%!   f = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%!   total = total + 1;
%!   id = strsplit(f{4}, ':');
%!   name = id{1};
%!   seen{end + 1} = name;
%!   [vals, err] = rm_call(name, rm_args(f{5}), str2double(id{2}));
%!   status = str2double(f{7});
%!   got_status = 0;
%!   got_detail = '-';
%!   if ~isempty(err)
%!     got_status = err.status;
%!     got_detail = 'reason';
%!     if ~isempty(err.argument)
%!       got_detail = 'argument';
%!     end
%!   end
%!   got = strjoin(rm_hex(vals), ',');
%!   if isempty(vals)
%!     got = '-';
%!   end
%!   if got_status ~= status || ~strcmp(got_detail, f{8}) || ~strcmp(got, f{6})
%!     diffs{end + 1} = sprintf(['line %d, function %s, status %d/%d, detail %s/%s, got %.50s, ' ...
%!         'want %.50s'], k, name, got_status, status, got_detail, f{8}, got, f{6});
%!   end
%! end
%! printf('replayed %d R lines, %d differences, %.1f s\n', total, numel(diffs), toc(t0));
%! for k = 1:min(10, numel(diffs))
%!   printf('difference: %s\n', diffs{k});
%! end
%! assert(total > 0 && total == str2double(finish), 'R line count differs from END');
%! assert(numel(diffs), 0);
%! % every bound function has a line, or is in the pinned list of unreplayed names
%! bound = ricemath_spectralest_call('functions');
%! seen(strcmp(seen, 'tone')) = {'tone_frequency'};
%! seen(strcmp(seen, 'dpss_ratios')) = {'dpss'};
%! replayed = unique(seen);
%! assert(all(ismember(replayed, bound)));
%! missing = sort(bound(~ismember(bound, replayed)));
%! assert(missing(:).', sort(rm_unreplayed()));
