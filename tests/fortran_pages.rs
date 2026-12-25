//! The Fortran page examples for stair, framing, shade and polygon calls print the text of the page.
//! Each test compiles the Fortran module and one example with gfortran against the static C library.

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
mod page_examples {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    type Res<T> = Result<T, Box<dyn core::error::Error>>;

    fn library() -> Res<PathBuf> {
        let profile = if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        };
        let lib = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("..")
            .join(profile)
            .join("libricemath_arch_geom_capi.a");
        if !lib.is_file() {
            let mut build = Command::new(env!("CARGO"));
            build.args(["build", "--offline", "-p", "ricemath-arch-geom-capi"]);
            if !cfg!(debug_assertions) {
                build.arg("--release");
            }
            assert!(build.status()?.success(), "capi build");
        }
        Ok(lib)
    }

    fn run(name: &str, example: &str) -> Res<String> {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fortran_page_{name}"));
        fs::create_dir_all(&dir)?;
        let exe = dir.join("program");
        let built = Command::new("gfortran")
            .args(["-std=f2018", "-Wall", "-Wextra", "-Werror", "-J"])
            .arg(&dir)
            .args(["fortran/src/ricemath_archgeom.f90", example])
            .arg(library()?)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()?;
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        let ran = Command::new(&exe).output()?;
        assert!(ran.status.success(), "the example stopped with an error");
        Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
    }

    fn expected(page: &str, example: &str) -> Res<String> {
        let marker = format!("<!-- expected output of {example} -->\n```text\n");
        let rest = page.split(&marker).nth(1).ok_or("no marker")?;
        Ok(rest.split("```").next().ok_or("no end")?.to_string())
    }

    fn check(name: &str, example: &str) -> Res<()> {
        if !crate::tool_present::tool_present("gfortran", "--version") {
            return Ok(());
        }
        let page = fs::read_to_string("fortran/README.md")?;
        assert_eq!(run(name, example)?, expected(&page, example)?);
        Ok(())
    }

    #[test]
    fn stair_framing_example_matches_page() -> Res<()> {
        // Given the nine stair, framing and shade calls, when the example runs, then it prints the page text.
        check("stair", "fortran/example/stair_framing.f90")
    }

    #[test]
    fn polygon_example_matches_page() -> Res<()> {
        // Given the four polygon calls, when the example runs, then it prints the page text.
        check("polygon", "fortran/example/polygon.f90")
    }
}
