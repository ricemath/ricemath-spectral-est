function test_pkg()
    % TEST_PKG Octave test blocks: build the package, install it in a temporary prefix.
    %   Run with test('test_pkg'). The MEX file must be on the path.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function rm_cleanup(work, old_prefix, old_arch, old_list)
%!  pkg('prefix', old_prefix, old_arch);
%!  pkg('local_list', old_list);
%!  if exist(work, 'dir') == 7
%!    state = confirm_recursive_rmdir(false);
%!    rmdir(work, 's');
%!    confirm_recursive_rmdir(state);
%!  end
%!endfunction

%!test
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! mex_file = which('ricemath_spectralest_mex');
%! assert(~isempty(mex_file), 'the MEX file is not on the path');
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! work = tempname();
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! cleaner = onCleanup(@() rm_cleanup(work, old_prefix, old_arch, old_list));
%! archive = build_pkg(fullfile(work, 'out'), mex_file);
%! assert(exist(archive, 'file') == 2);
%! prefix = fullfile(work, 'prefix');
%! mkdir(prefix);
%! pkg('prefix', prefix, prefix);
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! pkg('install', '-local', archive);
%! pkg('load', 'ricemath-spectralest');
%! r = ricemath.spectralest.polar(3, 4, 0.25, 0.25, 0);
%! assert(r.amplitude, 5);
%! pkg('unload', 'ricemath-spectralest');
%! pkg('uninstall', 'ricemath-spectralest');
%! % Nothing is written into the source tree.
%! assert(exist(fullfile(root, 'ricemath-spectralest-0.1.0'), 'dir') == 0);
