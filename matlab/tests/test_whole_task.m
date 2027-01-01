function test_whole_task()
%TEST_WHOLE_TASK  Given generated rows, native wrappers preserve values and errors.
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    lines = strsplit(strtrim(fileread(fullfile(root, 'tests', 'data', 'whole_task.tsv'))), '\n');
    count = 0;
    for single_precision = [false, true]
    for i = 3:numel(lines)
        row = strsplit(lines{i}, '\t');
        values = str2double(strsplit(row{4}, ','));
        if single_precision
            values = single(values);
        end
        args = num2cell(values);
        call = str2func(['ricemath.archgeom.', row{1}]);
        [result, err] = call(args{:});
        if ~strcmp(row{6}, '-')
            assert(~isempty(err), 'expected failure');
            parts = strsplit(row{6}, ':');
            if numel(parts) == 2
                assert(strcmp(err.field, parts{2}), 'wrong error field');
            end
        else
            assert(isempty(err), 'unexpected failure');
            if strcmp(row{1}, 'roof_areas')
                fields = {'plan_area', 'roof_area', 'eave_length', 'ridge_length', 'rake_length', ...
                          'hip_length', 'gable_wall_area', 'rise', 'rafter_length'};
            else
                fields = {'risers', 'riser', 'treads', 'total_run', 'angle', 'nosing_line', ...
                          'step_sum', 'all_ok', 'opening_start'};
                one_args = args;
                one_args{1} = one_args{2};
                one = call(one_args{:});
                assert(~one.has_opening_start && isnan(one.opening_start));
                assert(result.has_opening_start == (result.treads > 0));
                assert(result.all_ok == (result.riser_ok && result.tread_ok && result.step_sum_ok));
            end
            actual = result.(fields{str2double(row{5}) + 1});
            bound = str2double(row{9}) * double(eps(class(values))) * str2double(row{8});
            assert(abs(actual - str2double(row{7})) <= bound, 'oracle bound exceeded');
        end
        count = count + 1;
    end
    end
    assert(count == 2 * (numel(lines) - 2), 'missing whole task rows');
    fprintf('Whole task replay: %d rows\n', count);
end
