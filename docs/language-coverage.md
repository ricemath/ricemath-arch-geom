# Which functions each language has

Each language package gives the same functions as the C header. A function that a language
cannot have is in the table below with the reason. A function that is not yet written is in
`tools/language_gaps/LANGUAGE.txt`, with one sorted function name per line. Each list
only becomes shorter; a language with no gaps has no file. The table also records combined results excluded by the language coverage tests.

| language | function | reason |
| --- | --- | --- |
| csharp | roof_areas | It gives a record of several results; the single functions that it joins are in this language. See csharp/README.md, Not callable. |
| csharp | stair_design | It gives a record of several results; the single functions that it joins are in this language. See csharp/README.md, Not callable. |
| excel-xll | roof_areas | It gives a record of several results; the single functions that it joins are in this language. See excel-xll/tests/replay.c, xll_exempt. |
| excel-xll | stair_design | It gives a record of several results; the single functions that it joins are in this language. See excel-xll/tests/replay.c, xll_exempt. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the
base does not have the file, `git rm` it), then run the same command. Never join
both sides: this brings back lines of finished functions.
