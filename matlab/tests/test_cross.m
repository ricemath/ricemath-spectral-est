function test_cross()
    % TEST_CROSS Octave test blocks: the cross spectrum, light-curve and walk functions.
    %   Given the rows of tests/fixtures/cross.tsv and drw.tsv, when each function runs,
    %   then it agrees within the tolerance of the Rust tests. Invalid inputs give the
    %   error identifiers of the gateway.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function rows = rm_rows(file, name)
%!  here = fileparts(which('test_cross'));
%!  text = fileread(fullfile(here, '..', '..', 'tests', 'fixtures', file));
%!  lines = strsplit(text, "\n");
%!  rows = {};
%!  for k = 3:numel(lines)
%!    if strncmp(lines{k}, [name "\t"], numel(name) + 1)
%!      rows{end + 1} = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%!    end
%!  end
%!  assert(~isempty(rows));
%!endfunction

%!function v = rm_list(text)
%!  v = str2double(strsplit(text, ',')).';
%!  v = v(~isnan(v));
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
%! % Given cross.tsv, when the cross spectrum, H1 and H2 run, then they match the reference.
%! names = {'cross', 'h1', 'h2'};
%! funcs = {@(varargin) ricemath.spectralest.cross_spectrum(varargin{:}), @(varargin) ...
%!     ricemath.spectralest.transfer_h1(varargin{:}), @(varargin) ...
%!         ricemath.spectralest.transfer_h2(varargin{:})};
%! for f = 1:3
%!   rows = rm_rows('cross.tsv', names{f});
%!   for r = 1:numel(rows)
%!     a = strsplit(rows{r}{2}, ';');
%!     n = str2double(a{2});
%!     if strcmp(a{4}, 'hann'), w = 1; else w = 0; end
%!     window = ricemath.spectralest.cosine_window(w, 1, n);
%!     detrend = double(~strcmp(a{5}, 'none'));
%!     scaling = double(~strcmp(a{6}, 'density'));
%!     [out, segments] = funcs{f}(rm_list(a{7}), rm_list(a{8}), str2double(a{1}), window, ...
%!         str2double(a{3}), detrend, scaling);
%!     parts = strsplit(rows{r}{4}, '|');
%!     want = rm_list(parts{1}) + 1i * rm_list(parts{2});
%!     scale = str2double(rows{r}{5});
%!     assert(segments >= 1);
%!     keep = (f == 1) | (want ~= 0);
%!     assert(abs(out(keep) - want(keep)) <= 1e-10 * scale);
%!   end
%! end

%!test
%! % Given cross.tsv, when coherence runs, then each bin is in 0 to 1 and matches the reference.
%! rows = rm_rows('cross.tsv', 'coherence');
%! for r = 1:numel(rows)
%!   a = strsplit(rows{r}{2}, ';');
%!   n = str2double(a{2});
%!   window = ricemath.spectralest.cosine_window(double(strcmp(a{4}, 'hann')), 1, n);
%!   [out, segments] = ricemath.spectralest.coherence(rm_list(a{7}), rm_list(a{8}), ...
%!       str2double(a{1}), window, ...
%!     str2double(a{3}), double(~strcmp(a{5}, 'none')), double(~strcmp(a{6}, 'density')));
%!   want = rm_list(rows{r}{4});
%!   assert(segments >= 2);
%!   assert(all(out >= 0 & out <= 1));
%!   keep = want ~= 0;
%!   assert(abs(out(keep) - want(keep)) <= 1e-10);
%! end

%!test
%! % Given one record, when the periodogram runs, then it is the Welch power with one segment.
%! w = ricemath.spectralest.cosine_window(1, 1, 8);
%! x = sin(0.7 * (0:7)) + 0.1 * (0:7);
%! p = ricemath.spectralest.periodogram(x, 1, w, 1, 0);
%! q = ricemath.spectralest.welch(x, 1, w, 0, 1, 0);
%! assert(abs(p - q) <= 1e-12);

%!test
%! % Given drw.tsv, when the likelihood, the mean fit and the model functions run, then they match.
%! rows = rm_rows('drw.tsv', 'log_likelihood');
%! for r = 1:numel(rows)
%!   a = strsplit(rows{r}{2}, ';');
%!   got = ricemath.spectralest.drw_log_likelihood(rm_list(a{1}), rm_list(a{2}), rm_list(a{3}), ...
%!     str2double(a{4}), str2double(a{5}), str2double(a{6}));
%!   want = str2double(rows{r}{4});
%!   assert(abs(got - want) <= 1e-11 * max(1, abs(want)));
%! end
%! rows = rm_rows('drw.tsv', 'covariance');
%! for r = 1:numel(rows)
%!   a = strsplit(rows{r}{2}, ';');
%!   got = ricemath.spectralest.drw_covariance(str2double(a{1}), str2double(a{2}), ...
%!       str2double(a{3}));
%!   assert(abs(got - str2double(rows{r}{4})) <= 1e-14 * max(1, abs(got)));
%! end
%! rows = rm_rows('drw.tsv', 'structure_function');
%! for r = 1:numel(rows)
%!   a = strsplit(rows{r}{2}, ';');
%!   got = ricemath.spectralest.drw_structure_function(str2double(a{1}), str2double(a{2}), ...
%!       str2double(a{3}));
%!   assert(abs(got - str2double(rows{r}{4})) <= 1e-14 * max(1, abs(got)));
%! end
%! rows = rm_rows('drw.tsv', 'power');
%! for r = 1:numel(rows)
%!   a = strsplit(rows{r}{2}, ';');
%!   got = ricemath.spectralest.drw_power(str2double(a{1}), str2double(a{2}), str2double(a{3}));
%!   assert(abs(got - str2double(rows{r}{4})) <= 1e-14 * max(1, abs(got)));
%! end
%! rows = rm_rows('drw.tsv', 'fit_mean');
%! for r = 1:numel(rows)
%!   a = strsplit(rows{r}{2}, ';');
%!   got = ricemath.spectralest.drw_fit_mean(rm_list(a{1}), rm_list(a{2}), rm_list(a{3}), ...
%!       str2double(a{4}), str2double(a{5}));
%!   want = rm_list(rows{r}{4});
%!   assert(abs(got - want) <= 1e-10 * max(1, abs(want)));
%! end
%! rows = rm_rows('drw.tsv', 'simulate');
%! for r = 1:numel(rows)
%!   a = strsplit(rows{r}{2}, ';');
%!   got = ricemath.spectralest.drw_simulate(rm_list(a{1}), rm_list(a{2}), str2double(a{3}), ...
%!       str2double(a{4}), str2double(a{5}), str2double(a{6}));
%!   want = rm_list(rows{r}{4});
%!   assert(abs(got - want) <= 1e-12 * max(1, abs(want)));
%! end

%!test
%! % Given identities of light curves, when each function runs, then it gives the known value.
%! t = (0:15) + 0.01 * sin(0:15);
%! y = 2 + sin(0.7 * (0:15));
%! sd = 0.1 * ones(1, 16);
%! ev = ricemath.spectralest.excess_variance(y, sd);
%! assert(size(ev), [8 1]);
%! assert(abs(ev(3) - 0.01) <= 1e-12);
%! assert(abs(ev(4) - (ev(2) - ev(3))) <= 1e-12);
%! [sq, pairs] = ricemath.spectralest.structure_function(t, y, sd, [0 2 4 6], 0);
%! assert(size(sq), [3 1]);
%! assert(all(pairs > 0));
%! [cc, cp] = ricemath.spectralest.interpolated_cross_correlation(t, y, t, y, [0 0.5], 2, 3);
%! assert(abs(cc(1) - 1) <= 1e-12);
%! [dc, de, dp] = ricemath.spectralest.discrete_correlation(t, y, sd, t, y, sd, [-0.5 0.5 2.5]);
%! assert(dc(1) > 0.9);
%! ci = ricemath.spectralest.correlation_interval(0.5, 10);
%! assert(all(ci > 0));
%! w = ricemath.spectralest.drw_from_driving_amplitude(3, 2);
%! assert(abs(w(1) - 3) <= 1e-12);
%! v = ricemath.spectralest.drw_from_sf_infinity(3, 2);
%! assert(v(1) > 0);
%! assert(ricemath.spectralest.bending_power_law(1, 3, 1, 1, 2) > 0);
%! assert(ricemath.spectralest.broken_power_law(1, 3, 1, 1, 2) > 0);
%! v = ricemath.spectralest.drw_covariance_u(1, 1, 2, 0.1, 0.1);
%! assert(v(1) > 0);
%! v = ricemath.spectralest.drw_structure_function_u(1, 1, 2, 0.1, 0.1);
%! assert(v(1) > 0);
%! v = ricemath.spectralest.drw_power_u(1, 1, 2, 0.1, 0.1);
%! assert(v(1) > 0);

%!test
%! % Given an invalid input, when a new function runs, then the gateway gives the C error
%! % identifier.
%! check_id(@() ricemath.spectralest.excess_variance(1, 0.1), 'ricemath:spectralest:invalid_input');
%! check_id(@() ricemath.spectralest.correlation_interval(1.5, 10), ...
%!     'ricemath:spectralest:invalid_input');
%! check_id(@() ricemath.spectralest.drw_covariance(1, -1, 2), ...
%!     'ricemath:spectralest:invalid_input');
%! check_id(@() ricemath.spectralest.coherence(zeros(1, 16), zeros(1, 16), -1, ones(1, 8), 0, ...
%!     1, 0), 'ricemath:spectralest:invalid_input');

%!test
%! % Given the C header, when the function list is read, then each C function is bound or is in
%! % the exception list.
%! % The stream functions keep a state between calls, and the gateway keeps none.
%! exceptions = {'welch_new', 'welch_push', 'welch_finish'};
%! here = fileparts(which('test_cross'));
%! header = fileread(fullfile(here, '..', '..', 'capi', 'include', 'ricemath_spectral_est.h'));
%! found = regexp(header, 'rm_spectralest_(\w+)\(rm_\w+ a, rm_detail', 'tokens');
%! names = ricemath_spectralest_call('functions');
%! count = 0;
%! for k = 1:numel(found)
%!   name = found{k}{1};
%!   if numel(name) > 4 && strcmp(name(end-3:end), '_f32'), continue; end
%!   % The forms of this language come with its own task.
%!   if ~isempty(regexp(name, '_(ratio|i64)$', 'once'))
%!     base = regexprep(name, '_(ratio|i64)$', '');
%!     if ~isempty(strfind(header, ['rm_spectralest_' base '('])), continue; end
%!   end
%!   if any(strcmp(name, exceptions)), continue; end
%!   assert(any(strcmp(name, names)), ['not in matlab/: ' name]);
%!   count = count + 1;
%! end
%! assert(count > 40);
