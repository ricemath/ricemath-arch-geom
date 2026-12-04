function test_shapes()
%TEST_SHAPES  Slice bindings preserve native precision and validate lengths.
end

%!test
%! v = [0, 0, 4, 0, 4, 3, 0, 3];
%! p = ricemath.archgeom.polygon_props(v);
%! assert(isequal(num2hex([p.area, p.signed_area, p.perimeter, p.cx, p.cy]), ...
%!     num2hex([12, 12, 14, 2, 1.5])));
%! assert(isequal(num2hex(ricemath.archgeom.polygon_volume_under_plane(v, 2, 0, 0)), ...
%!     num2hex(24)));
%! p = ricemath.archgeom.polygon_with_holes_props(v, {});
%! assert(isequal(num2hex(p.area), num2hex(12)));
%! assert(isequal(num2hex(ricemath.archgeom.grid_volume([2, 2, 2, 2], 2, 1, 1, 0)), ...
%!     num2hex(2)));
%! assert(isequal(num2hex(ricemath.archgeom.truncated_prism_volume([0, 0, 4, 0, 0, 3], [2, 2, 2])), ...
%!     num2hex(12)));

%!test
%! try
%!     ricemath.archgeom.polygon_props([0, 0, 1]);
%!     error('test:missing_error', 'expected a size error');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:archgeom:size'));
%! end
