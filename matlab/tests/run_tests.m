function failures = run_tests()
    % RUN_TESTS Run the test blocks of every matlab/tests/test_*.m file.
    %   failures = run_tests() returns the number of failed blocks.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [n, nmax] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, n, nmax);
        failures = failures + (nmax - n);
    end
end
