function test_docs()
    % TEST_DOCS Octave test blocks: docs/matlab.md matches matlab/examples/example.m.
    %   Run with test('test_docs'). The MEX file and the wrappers must be on the path.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function text = rm_doc()
%!  root = fileparts(fileparts(fileparts(which('test_docs'))));
%!  text = fileread(fullfile(root, 'docs', 'matlab.md'));
%!endfunction

%!function text = rm_example_file()
%!  root = fileparts(fileparts(fileparts(which('test_docs'))));
%!  text = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%!endfunction

%!function block = rm_block_after(doc, marker, lang)
%!  pos = strfind(doc, marker);
%!  assert(~isempty(pos), ['marker missing: ' marker]);
%!  rest = doc(pos(1) + numel(marker):end);
%!  tok = regexp(rest, ['```' lang '\n(.*?)```'], 'tokens', 'once');
%!  assert(~isempty(tok), ['no ' lang ' block after the marker']);
%!  block = tok{1};
%!endfunction

%!test
%! % The output of the example equals the text block after the marker, line by line.
%! doc = rm_doc();
%! expected = strsplit(strtrim(rm_block_after(doc, ['<!-- expected output of ', ...
%!     'matlab/examples/example.m -->'], 'text')), "\n");
%! out = evalc('example');
%! got = strsplit(strtrim(out), "\n");
%! assert(numel(got), numel(expected));
%! for k = 1:numel(expected)
%!   assert(got{k}, expected{k}, sprintf('docs/matlab.md output line %d differs: "%s"', k, ...
%!       expected{k}));
%! end

%!test
%! % The matlab block after the Example heading equals the script.
%! doc = rm_doc();
%! block = rm_block_after(doc, '## Example', 'matlab');
%! assert(strtrim(block), strtrim(rm_example_file()));

%!test
%! % The document names every function of the function list.
%! doc = rm_doc();
%! names = ricemath_spectralest_call('functions');
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(doc, ['`' names{k} '`'])), ['not in docs/matlab.md: ' names{k}]);
%! end
