function test_docs()
%TEST_DOCS  Keep the documented source, output and API equal to the binding.
    [passed, total] = test(mfilename('fullpath'));
    assert(total > 0 && passed == total, 'documentation tests failed');
end

%!function check_lines(actual, expected, label)
%! a = strsplit(actual, '\n', 'collapsedelimiters', false);
%! e = strsplit(expected, '\n', 'collapsedelimiters', false);
%! for i = 1:max(numel(a), numel(e))
%!     assert(i <= numel(a) && i <= numel(e), '%s line %d missing', label, i);
%!     assert(strcmp(a{i}, e{i}), '%s line %d differs: expected "%s", got "%s"', ...
%!            label, i, e{i}, a{i});
%! end
%!endfunction

%!function check_document(doc, script)
%! block = regexp(doc, '## Example\n[\s\S]*?```matlab\n([\s\S]*?)```', 'tokens', 'once');
%! assert(~isempty(block), 'missing example source');
%! check_lines(script, block{1}, 'example source');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! block = regexp(doc, [marker, '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
%! assert(~isempty(block), 'missing expected output');
%! actual = evalc(script);
%! check_lines(actual, block{1}, 'example output');
%! names = ricemath_archgeom_mex('functions');
%! for i = 1:numel(names)
%!     assert(~isempty(strfind(doc, ['`ricemath.archgeom.', names{i}, '('])), ...
%!            'undocumented function %s', names{i});
%! end
%!endfunction

%!test
%! % Given the example, running it must match both document blocks exactly.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! check_document(doc, script);

%!test
%! % Given a changed output line, report that line as a documentation failure.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! at = strfind(doc, marker);
%! prefix = doc(1:at + numel(marker) - 1);
%! tail = doc(at + numel(marker):end);
%! tail = regexprep(tail, '(```text\n)[^\n]*', '$1changed output', 'once');
%! try
%!     check_document([prefix, tail], script);
%!     error('test:missing', 'changed output was accepted');
%! catch err
%!     assert(~isempty(strfind(err.message, 'example output line 1 differs')));
%! end
