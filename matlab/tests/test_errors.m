function test_errors()
%TEST_ERRORS  Both output forms preserve C status and Rust error text.
    [passed, total] = test(mfilename('fullpath'));
    assert(total > 0 && passed == total, 'error form tests failed');
end

%!test
%! % Given invalid input, two outputs return the detail without throwing.
%! for cls = {'double', 'single'}
%!     f = @(x) cast(x, cls{1});
%!     [r, err] = ricemath.archgeom.rafter_length(f(2), f(-1));
%!     assert(isempty(r));
%!     assert(err.status == 513);
%!     assert(strcmp(err.kind_name, 'invalid_input'));
%!     assert(strcmp(err.field, 'pitch'));
%!     assert(strcmp(err.reason, 'must be finite and not negative'));
%!     assert(strcmp(err.message, 'invalid input pitch: must be finite and not negative'));
%!     assert(isequal(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'; 'field'; 'reason'})));
%!     try
%!         ricemath.archgeom.rafter_length(f(2), f(-1));
%!         error('test:missing', 'missing error');
%!     catch thrown
%!         assert(strcmp(thrown.identifier, 'ricemath:archgeom:invalid_input'));
%!         assert(~isempty(strfind(thrown.message, err.message)));
%!     end
%!     [r, err] = ricemath.archgeom.rafter_length(f(2), f(0));
%!     assert(r == f(2) && isempty(err));
%! end

%!test
%! % Given overflow (the other fixture error kind), both forms agree.
%! for cls = {'double', 'single'}
%!     f = @(x) cast(x, cls{1});
%!     [r, err] = ricemath.archgeom.rafter_length(realmax(cls{1}), f(2));
%!     assert(isempty(r) && err.status == 2);
%!     assert(strcmp(err.kind_name, 'not_finite'));
%!     assert(isempty(err.field) && isempty(err.reason));
%!     assert(strcmp(err.message, 'the result is not finite in the type'));
%!     try
%!         ricemath.archgeom.rafter_length(realmax(cls{1}), f(2));
%!         error('test:missing', 'missing error');
%!     catch thrown
%!         assert(strcmp(thrown.identifier, 'ricemath:archgeom:not_finite'));
%!         assert(~isempty(strfind(thrown.message, err.message)));
%!     end
%! end

%!test
%! % Given a broadcast failure after a valid element, discard the whole result.
%! [r, err] = ricemath.archgeom.rafter_length([2, 3], [0, -1]);
%! assert(isempty(r) && err.status == 513 && strcmp(err.field, 'pitch'));

%!test
%! % Given a limit struct field error, both forms retain the core field name.
%! for cls = {'double', 'single'}
%!     f = @(x) cast(x, cls{1});
%!     args = num2cell(f([2, 3, 4, 1, 1, 4, 1, 10]));
%!     [r, err] = ricemath.archgeom.stair_check(args{:});
%!     assert(isempty(r) && err.status == 769);
%!     assert(strcmp(err.field, 'riser_max'));
%!     assert(strcmp(err.message, ['invalid input ', err.field, ': ', err.reason]));
%!     try
%!         ricemath.archgeom.stair_check(args{:});
%!         error('test:missing', 'missing error');
%!     catch thrown
%!         assert(strcmp(thrown.identifier, 'ricemath:archgeom:invalid_input'));
%!         assert(~isempty(strfind(thrown.message, err.message)));
%!     end
%! end
