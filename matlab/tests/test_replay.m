function test_replay()
%TEST_REPLAY  Replay every native R record through the public wrappers.
    path = getenv('RICEMATH_ARCH_GEOM_RESULTS');
    assert(~isempty(path), 'RICEMATH_ARCH_GEOM_RESULTS must name the native results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    ending = regexp(lines{end}, '^END (\d+)$', 'tokens', 'once');
    assert(~isempty(ending), 'missing END count');
    names = ricemath_archgeom_mex('functions');
    % The native records number the scalar and slice functions only; test_polygon_tools covers the buffer functions.
    names = names(~(strcmp(names, 'roof_areas') | strcmp(names, 'stair_design') | strncmp(names, 'polygon_clip_', 13) | strcmp(names, 'polygon_offset') | strcmp(names, 'polygon_triangulate')));
    seen = false(2, numel(names));
    differences = 0;
    counts = [0, 0];
    for line = 1:numel(lines) - 1
        fields = strsplit(lines{line}, '\t', 'collapsedelimiters', false);
        assert(numel(fields) == 8 && strcmp(fields{1}, 'R'), 'invalid R record');
        precision = find(strcmp(fields{2}, {'f64', 'f32'}));
        id = str2double(fields{3}) + 1;
        assert(isscalar(precision) && id >= 1 && id <= numel(names) && id == fix(id));
        name = names{id};
        seen(precision, id) = true;
        counts(precision) = counts(precision) + 1;
        if any(strcmp(name, {'polygon_clip_convex', 'polygon_clip_half_plane', 'polygon_offset', 'polygon_triangulate'}))
            continue  % Buffer records have no numbered form here; test_polygon_tools replays the reference files.
        end
        [equal, actual] = replay_record(name, precision, fields);
        if ~equal
            differences = differences + 1;
            if differences <= 10
                fprintf(2, 'replay difference: line %d, function %s: %s\n', line, name, actual);
            end
        end
    end
    fprintf('Octave replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), differences);
    assert(sum(counts) == str2double(ending{1}), 'END count differs');
    % The polygon tools have no numbered fixture records: test_polygon_tools covers them.
    seen(:, strncmp(names, 'polygon_clip_', 13) | strcmp(names, 'polygon_offset') | strcmp(names, 'polygon_triangulate')) = true;
    assert(all(seen(:)), 'a bound function has no fixture line in both precisions');
    assert(differences == 0, 'native fixture replay differs');
end

function [equal, actual] = replay_record(name, precision, fields)
%REPLAY_RECORD  Compare statuses, all result bits, and the core detail field.
    values = unpack_bits(fields{5});
    if precision == 2
        values = single(values);
    end
    args = wrapper_arguments(name, values);
    call = str2func(['ricemath.archgeom.', name]);
    [result, err] = call(args{:});
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        if ~isempty(err.field)
            field = err.field;
        end
    end
    if isstruct(result) && isfield(result, 'all_ok')
        all_ok = result.all_ok;
        result = rmfield(result, 'all_ok');
        assert(all_ok == all(cell2mat(struct2cell(result))), 'all_ok differs');
    end
    if strcmp(name, 'hip_roof_framing') && isstruct(result)
        result = [result.kind; result.count; result.length];
    elseif strcmp(name, 'window_grid_shade') && isstruct(result)
        result = [result.cells, result.total];
    elseif isstruct(result)
        result = cell2mat(struct2cell(result));
    end
    expected_status = str2double(fields{7});
    % Numbered calls omit C slice lengths before holes and grid scalars.
    if expected_status >= 512 && ...
            (strcmp(name, 'grid_volume') || strcmp(name, 'polygon_with_holes_props'))
        expected_status = expected_status + 256;
    end
    if expected_status >= 256 && strcmp(name, 'overhang_fins_shade')
        positions = [0 0 0 0 1 2 3 4 5];
        expected_status = mod(expected_status, 256) + 256 * (positions(floor(expected_status / 256)) + 1);
    elseif expected_status >= 256 && strcmp(name, 'window_grid_shade')
        positions = [0 0 0 0 1 2 2 2 2 2 2 3 4];
        expected_status = mod(expected_status, 256) + 256 * (positions(floor(expected_status / 256)) + 1);
    end
    actual = sprintf('expected %d/%s/%s; got %d/%s/%s', ...
                     expected_status, fields{8}, fields{6}, status, field, pack_bits(result));
    equal = status == expected_status && strcmp(field, fields{8}) && ...
            strcmp(pack_bits(result), fields{6});
end

function args = wrapper_arguments(name, v)
%WRAPPER_ARGUMENTS  Decode the numbered-call representation into public inputs.
    switch name
        case 'polygon_props'
            args = {v};
        case 'polygon_volume_under_plane'
            args = [{v(4:end)}, num2cell(v(1:3))];
        case 'polygon_with_holes_props'
            rings = {};
            while ~isempty(v)
                n = 2 * double(v(1));
                rings{end + 1} = v(2:n + 1);
                v = v(n + 2:end);
            end
            args = {rings{1}, rings(2:end)};
        case 'grid_volume'
            args = [{v(5:end)}, num2cell(v(1:4))];
        case 'truncated_prism_volume'
            args = {v(1:6), v(7:9)};
        otherwise
            args = num2cell(v);
    end
end

function values = unpack_bits(text)
%UNPACK_BITS  A dash means no values, including on error records.
    if strcmp(text, '-')
        values = [];
    else
        values = hex2num(char(strsplit(text, ',')))';
    end
end

function text = pack_bits(values)
%PACK_BITS  Native records encode widened f32 results as f64 bits too.
    if isempty(values)
        text = '-';
    else
        text = strjoin(cellstr(num2hex(double(values(:)))), ',');
    end
end

%!test
%! % Given no results environment variable, fail with its name and restore it.
%! previous = getenv('RICEMATH_ARCH_GEOM_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_ARCH_GEOM_RESULTS', '');
%!     try
%!         test_replay();
%!         error('test:missing', 'expected missing variable error');
%!     catch err
%!         assert(~isempty(strfind(err.message, 'RICEMATH_ARCH_GEOM_RESULTS')));
%!     end
%! unwind_protect_cleanup
%!     setenv('RICEMATH_ARCH_GEOM_RESULTS', previous);
%! end_unwind_protect
