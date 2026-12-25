function test_uncertain()
%TEST_UNCERTAIN  Scalar struct inputs with value and std_dev through the MEX gateway.
    reference_replay();
    plain_unchanged();
    input_errors();
    limit_warning();
    independent_sum();
    outputs_without_deviation();
    single_class();
    truncated_prism_arrays();
end

function m = measured(value, deviation)
    m = struct('value', value, 'std_dev', deviation);
end

function reference_replay()
    lines = strsplit(strtrim(fileread('tests/data/uncertain_reference.tsv')), '\n');
    rows = 0;
    for k = 1:numel(lines)
        if isempty(lines{k}) || lines{k}(1) == '#'
            continue
        end
        f = strsplit(lines{k}, '\t', 'collapsedelimiters', false);
        v = str2double(strsplit(f{2}, ','));
        s = str2double(strsplit(f{3}, ','));
        g = str2double(strsplit(f{6}, ','));
        fn = str2func(['ricemath.archgeom.' f{1}]);
        args = cell(1, numel(v));
        for i = 1:numel(v)
            args{i} = measured(v(i), s(i));
        end
        r = fn(args{:});
        plain = num2cell(v);
        p = fn(plain{:});
        assert(isequal(num2hex(r.value), num2hex(p)), ['value bits differ: ' f{1}]);
        assert(abs(r.std_dev - str2double(f{5})) <= 1e-12 * abs(str2double(f{5})) + 1e-300);
        assert(max(abs(r.gradient - g)) <= 1e-12 * max(abs(g)) + 1e-300);
        % A mix of plain numbers and measured inputs gives the same value bits.
        if numel(v) > 1
            args{1} = v(1);
            mixed = fn(args{:});
            assert(isequal(num2hex(mixed.value), num2hex(p)));
        end
        rows = rows + 1;
    end
    assert(rows > 0, 'no reference rows');
end

function plain_unchanged()
    r = ricemath.archgeom.pitch_angle(1, 2);
    assert(isnumeric(r) && isscalar(r) && ~isstruct(r));
    e = ricemath.archgeom.hip_valley(3, 0.5, 0.75);
    assert(isstruct(e) && ~isfield(e, 'std_dev'));
    try
        ricemath.archgeom.pitch_angle('a', 2);
        error('no error');
    catch err
        assert(strcmp(err.message, 'ricemath_archgeom_mex: arguments must be real full double or single arrays'));
    end
end

function input_errors()
    bad = {-1, Inf, NaN};
    for k = 1:numel(bad)
        [~, err] = ricemath.archgeom.pitch_angle(measured(1, bad{k}), 2);
        assert(~isempty(strfind(err.message, 'std_dev')), 'bad std_dev must name std_dev');
    end
    caught = false;
    try
        ricemath.archgeom.pitch_angle([measured(1, 1), measured(1, 1)], 2);
    catch err
        caught = ~isempty(strfind(err.message, 'scalar struct'));
    end
    assert(caught, 'a struct array must name the scalar struct rule');
    [~, err] = ricemath.archgeom.pitch_angle(measured(1, 0.1), measured(-2, 0.1));
    assert(~isempty(err), 'a nominal input outside its range is an error');
end

function limit_warning()
    lastwarn('');
    ricemath.archgeom.pitch_from_angle(measured(1.55, 0.05));
    [message, id] = lastwarn();
    assert(strcmp(id, 'ricemath:archgeom:near_limit'));
    assert(~isempty(strfind(message, 'angle')), 'the warning names the input');
end

function independent_sum()
    r = ricemath.archgeom.rafter_length(measured(12, 0.1), measured(0.75, 0.01));
    expected = sqrt(sum((r.gradient .* [0.1, 0.01]) .^ 2));
    assert(abs(r.std_dev - expected) <= 1e-14 * expected);
end

function outputs_without_deviation()
    r = ricemath.archgeom.hip_valley(measured(3, 0), measured(0.5, 0), measured(0.75, 0));
    names = fieldnames(r.std_dev);
    for k = 1:numel(names)
        assert(r.std_dev.(names{k}) == 0);
    end
    assert(isstruct(r.unavailable));
end

function single_class()
    r = ricemath.archgeom.pitch_angle(single(1), measured(single(2), single(0.1)));
    assert(strcmp(class(r.value), 'single') && strcmp(class(r.gradient), 'single'));
end

function truncated_prism_arrays()
%TRUNCATED_PRISM_ARRAYS  The array form takes struct arrays with value and std_dev.
    f = @ricemath.archgeom.truncated_prism_volume;
    pts = struct('value', {0, 0, 2, 0, 0, 2}, 'std_dev', 0.01);
    hts = struct('value', {1, 2, 3}, 'std_dev', 0.01);
    r = f(pts, hts);
    plain = f([0, 0, 2, 0, 0, 2], [1, 2, 3]);
    assert(isequal(num2hex(r.value), num2hex(plain)));
    assert(numel(r.gradient) == 9 && r.std_dev > 0);
    mixed = f([0, 0, 2, 0, 0, 2], hts);
    assert(isequal(num2hex(mixed.value), num2hex(plain)));
    bad = struct('value', {0, 0, 1, 1, 2, 2}, 'std_dev', 0.01);
    try
        f(bad, hts);
        error('test:none', 'no error');
    catch e
        assert(strcmp(e.identifier, 'ricemath:archgeom:invalid_input'), e.identifier);
    end
end
