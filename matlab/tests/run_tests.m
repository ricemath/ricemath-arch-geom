function run_tests()
%RUN_TESTS  Run Octave binding tests and the complete native fixture replay.
    started = tic;
    test_whole_task();
    test_errors();
    test_shapes();
    test_docs();
    test_uncertain();
    test_polygon_tools();
    test_pkg();
    [passed, total] = test(which('test_replay'));
    assert(total > 0 && passed == total, 'replay environment tests failed');
    test_replay();
    seconds = toc(started);
    fprintf('Octave tests: %.3f seconds\n', seconds);
    assert(seconds < 60, 'Octave tests must finish in under one minute');
end
