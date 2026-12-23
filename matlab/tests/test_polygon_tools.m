function test_polygon_tools()
%TEST_POLYGON_TOOLS  Replay the polygon-tool reference files through the public wrappers.
%   The files are tests/data/polygon_tools/*.tsv, read in place, at the bound of the Rust test.
    [passed, total] = test(mfilename('fullpath'));
    assert(total > 0 && passed == total, 'polygon tool tests failed');
    rows = 0;
    names = {'polygon_clip_half_plane', 'polygon_clip_convex', 'polygon_offset', 'polygon_triangulate'};
    for n = 1:numel(names)
        for cls = {'double', 'single'}
            rows = rows + replay_file(names{n}, cls{1});
        end
    end
    assert(rows > 0);
    fprintf('Polygon tool replay: %d rows\n', rows);
end

function rows = replay_file(name, cls)
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    lines = strsplit(strtrim(fileread(fullfile(root, 'tests', 'data', 'polygon_tools', [name, '.tsv']))), '\n');
    rows = 0;
    for k = 1:numel(lines)
        if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8)
            continue
        end
        f = strsplit(lines{k}, '\t', 'collapsedelimiters', false);
        parts = strsplit(f{4}, ';', 'collapsedelimiters', false);
        rings = cellfun(@(t) cast(str2double(strsplit(t, ',')), cls), parts, 'UniformOutput', false);
        values = run_function(name, rings, cls);
        got = double(values(str2double(f{5}) + 1));
        oracle = str2double(f{7});
        coarse = str2double(f{10});
        eps_cls = double(eps(cast(1, cls)));
        bound = str2double(f{9}) * eps_cls * str2double(f{8});
        assert(abs(got - oracle) <= bound, 'O differs: %s', lines{k});
        assert(abs(got - coarse) <= bound + abs(oracle - coarse), 'X differs: %s', lines{k});
        rows = rows + 1;
    end
end

function values = run_function(name, rings, cls)
    v = rings{1};
    switch name
        case 'polygon_clip_half_plane'
            out = ricemath.archgeom.polygon_clip_half_plane(v, rings{2}(1:2), rings{2}(3:4));
            values = [numel(out) / 2, out];
        case 'polygon_clip_convex'
            out = ricemath.archgeom.polygon_clip_convex(v, rings{2});
            values = [numel(out) / 2, out];
        case 'polygon_offset'
            p = cast(str2double(strsplit(strjoin(arrayfun(@(x) sprintf('%.17g', x), rings{2}, 'UniformOutput', false), ','), ',')), cls);
            out = ricemath.archgeom.polygon_offset(v(1:end), p(1), p(2));
            values = [numel(out) / 2, out];
        otherwise
            tri = ricemath.archgeom.polygon_triangulate(v);
            total = cast(0, cls);
            for t = 1:size(tri, 1)
                x = v(2 * tri(t, :) - 1);
                y = v(2 * tri(t, :));
                total = total + abs((x(2) - x(1)) * (y(3) - y(1)) - (x(3) - x(1)) * (y(2) - y(1))) / 2;
            end
            values = [size(tri, 1), total];
    end
end

%!test
%! % Given a zero-length line, when clipping, then invalid_input is raised.
%! try
%!     ricemath.archgeom.polygon_clip_half_plane([0 0 4 0 4 4 0 4], [1 1], [1 1]);
%!     error('test:missing', 'expected an error');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:archgeom:invalid_input'));
%! end

%!test
%! % Given an odd count of coordinates or a one-point line, then a size error is raised.
%! try
%!     ricemath.archgeom.polygon_triangulate([0 0 4 0 4]);
%!     error('test:missing', 'expected an error');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:archgeom:size'));
%! end

%!test
%! % Given a unit square offset by 1 with miter limit 2, the result is the 3-by-3 square, in both classes.
%! for cls = {'double', 'single'}
%!     f = @(x) cast(x, cls{1});
%!     out = ricemath.archgeom.polygon_offset(f([0 0 4 0 4 4 0 4]), f(1), f(2));
%!     assert(strcmp(class(out), cls{1}));
%!     assert(isequal(out, f([-1 -1 5 -1 5 5 -1 5])));
%! end
