function test_pkg()
%TEST_PKG  Build and load the package with isolated Octave package state.
    [passed, total] = test(mfilename('fullpath'));
    assert(total > 0 && passed == total, 'package tests failed');
end

%!function restore_package(local_list, prefix, archprefix, old_path, work)
%! if isfile(local_list)
%!     pkg('local_list', local_list);
%! end
%! pkg('prefix', prefix, archprefix);
%! path(old_path);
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
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! archive = build_pkg(fullfile(work, 'output'), which('ricemath_archgeom_mex'));
%! assert(isfile(archive));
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
%! assert(strcmp(ricemath.archgeom.version(), '0.1.0'));
%! pkg('unload', 'ricemath-archgeom');
%! pkg('uninstall', '-local', 'ricemath-archgeom');
%! clear cleanup;
