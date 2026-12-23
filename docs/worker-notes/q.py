p = 'capi/tests/uncertain_measured.rs'
s = open(p).read()
a = s.index('fn target_dir()')
b = s.index('#[test]')
s = s[:a] + '''fn target_dir() -> PathBuf {
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    tmp.parent().expect("target directory").join(profile)
}

''' + s[b:]
s = s.replace('profile.ends_with("release")', '!cfg!(debug_assertions)')
s = s.replace('profile.join("uncertain_measured_c")', 'PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("uncertain_measured_c")')
open(p, 'w').write(s)
