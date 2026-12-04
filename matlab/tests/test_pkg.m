function test_pkg()
%TEST_PKG  Build and load the package with isolated Octave package state.
    [passed, total] = test(mfilename('fullpath'));
    assert(total > 0 && passed == total, 'package tests failed');
end

%!function restore_package(local_list, prefix, archprefix, old_path, work)
%! % Restoring an absent registry would create a user file; leave it untouched.
%! if isfile(local_list)
%!     pkg('local_list', local_list);
%! end
%! pkg('prefix', prefix, archprefix);
%! path(old_path);
%! clear ricemath_archgeom_mex ricemath_archgeom_call;
%! if isfolder(work)
%!     rmdir(work, 's');
%! end
%!endfunction

%!test
%! % Given a MEX gateway, install/load from a temporary prefix without source paths.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! old_path = path();
%! work = tempname();
%! mkdir(work);
%! local_list = pkg('local_list');
%! [prefix, archprefix] = pkg('prefix');
%! cleanup = onCleanup(@() restore_package(local_list, prefix, archprefix, old_path, work));
%! % Octave's installer changes directory, so keep source paths absolute until removal.
%! entries = strsplit(old_path, pathsep());
%! entries = cellfun(@make_absolute_filename, entries, 'UniformOutput', false);
%! path(strjoin(entries, pathsep()));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! archive = build_pkg(fullfile(work, 'output'), which('ricemath_archgeom_mex'));
%! assert(isfile(archive));
%! contents = fullfile(work, 'contents');
%! untar(archive, contents);
%! package = fullfile(contents, 'ricemath-archgeom-0.1.0');
%! assert(strcmp(fileread(fullfile(package, 'LICENSE-MIT')), ...
%!               fileread(fullfile(root, 'LICENSE-MIT'))));
%! assert(strcmp(fileread(fullfile(package, 'LICENSE-APACHE')), ...
%!               fileread(fullfile(root, 'LICENSE-APACHE'))));
%! index = fileread(fullfile(package, 'INDEX'));
%! names = ricemath_archgeom_mex('functions');
%! for i = 1:numel(names)
%!     assert(~isempty(strfind(index, ['ricemath.archgeom.', names{i}, sprintf('\n')])));
%! end
%! assert(isfile(fullfile(package, 'gateway-source', 'mex_core.c')));
%! assert(isfile(fullfile(package, 'inst', 'ricemath_archgeom_call.m')));
%! pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! pkg('install', '-local', archive);
%! rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
%!         fileparts(which('ricemath_archgeom_mex')));
%! clear ricemath_archgeom_mex ricemath_archgeom_call;
%! pkg('load', 'ricemath-archgeom');
%! installed = which('ricemath_archgeom_mex');
%! assert(strncmp(installed, work, numel(work)), 'gateway is not from temporary package');
%! assert(ricemath.archgeom.rafter_length(3, 0) == 3);
%! assert(isa(ricemath.archgeom.rafter_length(single(3), single(0)), 'single'));
%! assert(strcmp(ricemath.archgeom.version(), '0.1.0'));
%! pkg('unload', 'ricemath-archgeom');
%! pkg('uninstall', '-local', 'ricemath-archgeom');
%! clear cleanup;

%!test
%! % Given an in-tree destination, reject it before making any directory.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! old_path = path();
%! cleanup = onCleanup(@() path(old_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! destination = tempname(fullfile(root, 'matlab', 'pkg'));
%! try
%!     build_pkg(destination, which('ricemath_archgeom_mex'));
%!     error('test:missing', 'in-tree output was accepted');
%! catch err
%!     assert(~isempty(strfind(err.message, 'outside the repository')));
%! end
%! assert(~isfolder(destination), 'package build wrote into the tree');
