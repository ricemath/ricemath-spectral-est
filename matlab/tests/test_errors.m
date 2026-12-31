function test_errors()
    % TEST_ERRORS Octave test blocks: the two output forms for a C status.
    %   The fixture rows hold only success rows (status 0), so each error here comes from an
    %   invalid input. One output throws; two outputs never throw and give err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % One output form: the error has the identifier of the kind name and the detail text.
%! try
%!   ricemath.spectralest.polar(0, 0, 0, 0, 0);
%!   assert(false);
%! catch caught
%!   assert(caught.identifier, 'ricemath:spectralest:invalid_input');
%!   assert(~isempty(strfind(caught.message, ': ')));
%! end

%!test
%! % Two output form: no throw, r is [], err holds status, kind and detail fields.
%! [r, err] = ricemath.spectralest.polar(0, 0, 0, 0, 0);
%! assert(isempty(r));
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid_input');
%! assert(ischar(err.message) && ~isempty(err.message));
%! assert(ischar(err.argument) && ischar(err.reason));
%! assert(~isempty(err.reason));

%!test
%! % Success in the two output form: err is [].
%! [r, err] = ricemath.spectralest.polar(3, 4, 0.25, 0.25, 0);
%! assert(isempty(err));
%! assert(r.amplitude, 5);

%!test
%! % A negative count is an invalid input in both forms.
%! [n, err] = ricemath.spectralest.fast_scratch_len(-1, 1, 1);
%! assert(isempty(n));
%! assert(err.kind_name, 'invalid_input');
%! try
%!   ricemath.spectralest.fast_scratch_len(-1, 1, 1);
%!   assert(false);
%! catch caught
%!   assert(caught.identifier, 'ricemath:spectralest:invalid_input');
%! end

%!test
%! % The message of the error struct matches the message of the thrown error.
%! [~, err] = ricemath.spectralest.polar(0, 0, 0, 0, 0);
%! try
%!   ricemath.spectralest.polar(0, 0, 0, 0, 0);
%! catch caught
%!   assert(~isempty(strfind(caught.message, err.message)));
%! end
