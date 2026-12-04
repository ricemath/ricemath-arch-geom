function test_shapes()
%TEST_SHAPES  Slice bindings preserve native precision and validate lengths.
%   Call test_shapes after building the MEX gateway and adding its folder and
%   matlab/generated to the path. Octave also supports test on this file.
    [passed, total] = test(mfilename('fullpath'));
    assert(total > 0 && passed == total, 'shape binding tests failed');
end

%!function check_bits(actual, expected, precision)
%! assert(strcmp(class(actual), precision));
%! assert(isequal(num2hex(actual(:)), num2hex(cast(expected(:), precision))));
%!endfunction

%!function check_error(call, identifier)
%! try
%!     call();
%!     error('test:missing_error', 'expected an error');
%! catch err
%!     assert(strcmp(err.identifier, ['ricemath:archgeom:', identifier]));
%! end
%!endfunction

%!test
%! % Expected values from one native Rust run through the C ABI in f64 and f32.
%! % All values below are exactly representable; num2hex compares every result bit.
%! for precision = {'double', 'single'}
%!     cls = precision{1};
%!     f = @(x) cast(x, cls);
%!     v = f([0, 0, 4, 0, 4, 3, 0, 3]);
%!     hole = f([1, 1, 3, 1, 3, 2, 1, 2]);
%!     p = ricemath.archgeom.polygon_props(v);
%!     check_bits([p.area, p.signed_area, p.perimeter, p.cx, p.cy], [12, 12, 14, 2, 1.5], cls);
%!     p = ricemath.archgeom.polygon_props(v');
%!     check_bits(p.area, 12, cls);
%!     check_bits(ricemath.archgeom.polygon_volume_under_plane(v, f(2), f(0), f(0)), 24, cls);
%!     p = ricemath.archgeom.polygon_with_holes_props(v, {hole'});
%!     check_bits([p.area, p.signed_area, p.perimeter, p.cx, p.cy], [10, 10, 20, 2, 1.5], cls);
%!     p = ricemath.archgeom.polygon_with_holes_props(v, {});
%!     check_bits([p.area, p.signed_area, p.perimeter, p.cx, p.cy], [12, 12, 14, 2, 1.5], cls);
%!     check_bits(ricemath.archgeom.grid_volume(f([2; 2; 2; 2]), f(2), f(1), f(1), f(0)), 2, cls);
%!     check_bits(ricemath.archgeom.truncated_prism_volume(f([0, 0, 4, 0, 0, 3]), f([2, 2, 2])), 12, cls);
%! end

%!test
%! % Native Rust C ABI run (f64 and f32): sloped plane 31.5, grid -0.5, prism 10.
%! % Given signed nonuniform heights, preserve datum and both plane gradients.
%! for precision = {'double', 'single'}
%!     cls = precision{1};
%!     f = @(x) cast(x, cls);
%!     v = f([0, 0, 4, 0, 4, 3, 0, 3]);
%!     check_bits(ricemath.archgeom.polygon_volume_under_plane(v, f(2), f(0.5), f(-0.25)), 31.5, cls);
%!     check_bits(ricemath.archgeom.grid_volume(f([1, 2, 4, 3, 5, 8]), f(3), f(0.5), f(2), f(4)), -0.5, cls);
%!     check_bits(ricemath.archgeom.truncated_prism_volume(f([0; 0; 4; 0; 0; 3]), f([-1; 2; 4])), 10, cls);
%!     p = ricemath.archgeom.polygon_props(f([0, 3, 4, 3, 4, 0, 0, 0]));
%!     check_bits([p.area, p.signed_area, p.perimeter, p.cx, p.cy], [12, -12, 14, 2, 1.5], cls);
%! end

%!test
%! v = [0, 0, 4, 0, 4, 3, 0, 3];
%! check_error(@() ricemath.archgeom.polygon_props([0, 0, 1]), 'size');
%! check_error(@() ricemath.archgeom.polygon_volume_under_plane([0, 0, 1], 2, 0, 0), 'size');
%! check_error(@() ricemath.archgeom.polygon_with_holes_props(v, {[0, 0, 1]}), 'size');
%! check_error(@() ricemath.archgeom.grid_volume([2, 2, 2], 2, 1, 1, 0), 'invalid_input');
%! check_error(@() ricemath.archgeom.truncated_prism_volume(v, [2, 2, 2]), 'size');
%! check_error(@() ricemath.archgeom.truncated_prism_volume(v(1:6), [2, 2]), 'size');
%! check_error(@() ricemath.archgeom.polygon_props([]), 'invalid_input');
%! check_error(@() ricemath.archgeom.grid_volume([], 2, 1, 1, 0), 'invalid_input');
%! check_error(@() ricemath.archgeom.polygon_with_holes_props(v, {[]}), 'invalid_input');
%! check_error(@() ricemath.archgeom.polygon_with_holes_props(v, repmat({v}, 65, 1)), 'size');
%! check_error(@() ricemath.archgeom.polygon_with_holes_props(v, {single(v)}), 'invalid_input');
%! check_error(@() ricemath.archgeom.polygon_props(reshape(v, 2, 4)), 'size');
%! check_error(@() ricemath.archgeom.polygon_props(complex(v, ones(size(v)))), 'invalid_input');
%! check_error(@() ricemath.archgeom.polygon_props(sparse(v)), 'invalid_input');
%! check_error(@() ricemath.archgeom.polygon_props(int32(v)), 'invalid_input');
%! check_error(@() ricemath.archgeom.polygon_props([NaN, v(2:end)]), 'invalid_input');
%! check_error(@() ricemath.archgeom.grid_volume(v, Inf, 1, 1, 0), 'invalid_input');
%! check_error(@() ricemath.archgeom.grid_volume(v, 2.5, 1, 1, 0), 'invalid_input');
%! check_error(@() ricemath.archgeom.grid_volume(v, -1, 1, 1, 0), 'invalid_input');
%! check_error(@() ricemath.archgeom.grid_volume(v, 2^64, 1, 1, 0), 'invalid_input');
%! check_error(@() ricemath.archgeom.polygon_volume_under_plane(v, [1, 2], 0, 0), 'size');

%!test
%! % Given vector slices, reject mixed precision and invalid nonvector scalars.
%! for precision = {'double', 'single'}
%!     f = @(x) cast(x, precision{1});
%!     v = f([0, 0, 4, 0, 4, 3, 0, 3]);
%!     check_error(@() ricemath.archgeom.polygon_with_holes_props(v, {v, f([0, 1, 2])}), 'size');
%!     check_error(@() ricemath.archgeom.polygon_with_holes_props(v, cell(2, 2)), 'size');
%!     check_error(@() ricemath.archgeom.grid_volume(v, f([]), f(1), f(1), f(0)), 'size');
%!     check_error(@() ricemath.archgeom.grid_volume(v, f(0), f(1), f(1), f(0)), 'invalid_input');
%! end
%! check_error(@() ricemath.archgeom.polygon_volume_under_plane(v, 2, 0, 0), 'invalid_input');

%!test
%! % Given generated wrappers, scalar broadcasting must remain independent of slices.
%! assert(isempty(ricemath.archgeom.rafter_length([], 0)));
%! check_error(@() ricemath.archgeom.rafter_length([1, 2], [1; 2]), 'size');

%!test
%! % Generated scalar wrappers still broadcast and pack structured results.
%! assert(isequal(ricemath.archgeom.rafter_length([3; 4], 0), [3; 4]));
%! assert(isa(ricemath.archgeom.rafter_length(single([3, 4]), single(0)), 'single'));
%! assert(ischar(ricemath.archgeom.version()));
%! p = ricemath.archgeom.stair_check(2, 3, 1, 4, 1, 4, 1, 10);
%! assert(p.all_ok == 1);
%! assert(ricemath.archgeom.finite_overhang_shade(1, 0, 0, 2, 2, 2, 0, 0) == 0);

%!test
%! % Given empty matrices or N-D arrays, slice calls still require vector shapes.
%! v = [0, 0, 4, 0, 4, 3, 0, 3];
%! for precision = {'double', 'single'}
%!     f = @(x) cast(x, precision{1});
%!     bad = f(zeros(2, 0));
%!     check_error(@() ricemath.archgeom.polygon_props(bad), 'size');
%!     check_error(@() ricemath.archgeom.polygon_volume_under_plane(bad, f(2), f(0), f(0)), 'size');
%!     check_error(@() ricemath.archgeom.polygon_with_holes_props(f(v), {bad}), 'size');
%!     check_error(@() ricemath.archgeom.grid_volume(bad, f(2), f(1), f(1), f(0)), 'size');
%!     check_error(@() ricemath.archgeom.polygon_props(f(zeros(1, 0, 2))), 'size');
%!     check_error(@() ricemath.archgeom.polygon_with_holes_props(f(v), cell(2, 0)), 'size');
%!     for empty = {[], zeros(0, 1), zeros(1, 0)}
%!         check_error(@() ricemath.archgeom.polygon_props(f(empty{1})), 'invalid_input');
%!         p = ricemath.archgeom.polygon_with_holes_props(f(v), cell(size(empty{1})));
%!         check_bits(p.area, 12, precision{1});
%!     end
%! end
