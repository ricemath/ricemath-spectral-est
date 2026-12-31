function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package tarball ricemath-spectralest-<version>.tar.gz.
    %   archive = build_pkg(out_dir, mex_file) copies the sources, the generated wrappers,
    %   the MEX file, DESCRIPTION, INDEX and the licence files into a staging folder under
    %   out_dir and writes the tarball in out_dir. It never writes into the source tree.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    desc = fileread(fullfile(here, 'DESCRIPTION'));
    tok = regexp(desc, 'Version:\s*(\S+)', 'tokens', 'once');
    pkg_name = ['ricemath-spectralest-' tok{1}];
    stage = fullfile(out_dir, pkg_name);
    inst = fullfile(stage, 'inst');
    [~, ~] = mkdir(out_dir);
    mkdir(stage);
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    write_index(fullfile(stage, 'INDEX'), inst);
    archive = fullfile(out_dir, [pkg_name '.tar.gz']);
    tar_name = fullfile(out_dir, [pkg_name '.tar']);
    tar(tar_name, pkg_name, out_dir);
    gzip(tar_name, out_dir);
    delete(tar_name);
end

function write_index(index_file, inst)
    % WRITE_INDEX Write the INDEX file from the function list of the MEX file.
    addpath(inst);
    cleaner = onCleanup(@() rmpath(inst));
    names = ricemath_spectralest_call('functions');
    fid = fopen(index_file, 'w');
    fprintf(fid, 'ricemath-spectralest>Spectral estimation\nricemath.spectralest\n');
    fprintf(fid, ' %s\n', names{:});
    fclose(fid);
    clear cleaner;
end
