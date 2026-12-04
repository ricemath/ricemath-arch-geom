function archive = build_pkg(out_dir, mex_file)
%BUILD_PKG  Stage a binary Octave package entirely under out_dir.
%   archive = build_pkg(out_dir, mex_file) uses a gateway built for this host.
%   The returned tar.gz can be passed to pkg install -local.
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    assert(isfile(mex_file), 'the MEX file must exist');
    [~, name, extension] = fileparts(mex_file);
    assert(strcmp(name, 'ricemath_archgeom_mex') && strcmp(extension, ['.', mexext()]), ...
           'the MEX file must be ricemath_archgeom_mex for this Octave');
    out_dir = make_absolute_filename(out_dir);
    assert(~strcmp(out_dir, root) && ~strncmp(out_dir, [root, filesep], numel(root) + 1), ...
           'output directory must be outside the repository');
    parent = out_dir;
    while ~isfolder(parent)
        parent = fileparts(parent);
    end
    parent = canonicalize_file_name(parent);
    assert(~strcmp(parent, root) && ~strncmp(parent, [root, filesep], numel(root) + 1), ...
           'output directory must be outside the repository');
    if ~isfolder(out_dir)
        mkdir(out_dir);
    end
    [ok, attributes] = fileattrib(out_dir);
    assert(ok ~= 0, 'cannot resolve output directory');
    out_dir = attributes.Name;
    assert(~strcmp(out_dir, root) && ~strncmp(out_dir, [root, filesep], numel(root) + 1), ...
           'output directory must be outside the repository');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    core_version = regexp(cargo, '\nversion = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, core_version{1}), 'package and core versions differ');
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = ['ricemath-archgeom-', version{1}];
    folder = fullfile(stage, package);
    inst = fullfile(folder, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(folder, 'gateway-source'));
    copyfile(fullfile(root, 'matlab', 'src', 'ricemath_archgeom_call.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), folder);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(folder, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), folder);
    copyfile(fullfile(root, 'LICENSE-APACHE'), folder);
    old_path = path();
    restore = onCleanup(@() path(old_path));
    addpath(fileparts(mex_file));
    names = ricemath_archgeom_mex('functions');
    index = fopen(fullfile(folder, 'INDEX'), 'w');
    assert(index >= 0, 'cannot write package INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-archgeom >> Architectural geometry\nGeometry\n');
    for i = 1:numel(names)
        fprintf(index, '  ricemath.archgeom.%s\n', names{i});
    end
    fprintf(index, '  ricemath.archgeom.version\n');
    clear close_index;
    archive = fullfile(out_dir, [package, '.tar.gz']);
    tar(archive, {package}, stage);
end
