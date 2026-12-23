path = 'capi/src/uncertain_abi.rs'
text = open(path).read()
macros = open('/tmp/macros.rs').read()
i = text.index('\nmeasured! {')
text = text[:i] + macros + text[i:]
open(path, 'w').write(text)
