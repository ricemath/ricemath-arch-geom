# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it into the platform wheel of pyrmarchgeom."""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-arch-geom-capi"
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE")


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_arch_geom_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_arch_geom_capi.dylib"
    return "libricemath_arch_geom_capi.so"


def release_folder() -> Path:
    """Return the cargo output folder, `target/<triple>/release` when a target is set."""
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    triple = os.environ.get("CARGO_BUILD_TARGET")
    return target / triple / "release" if triple else target / "release"


def copy_licences() -> None:
    """Copy the licence files of the repository root next to this file (PEP 639 paths)."""
    for name in LICENCES:
        source = ROOT / name
        if source.is_file():
            shutil.copyfile(source, HERE / name)


class BuildWithLibrary(build_py):
    """Run cargo, then copy the C library into the build copy of `pyrmarchgeom/_lib/`."""

    def run(self) -> None:
        """Build the Python files and the C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH: the wheel needs the Rust C library"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, "build", "--release", "--locked", "--manifest-path", manifest, "-p", CRATE]
        )
        library = release_folder() / library_name()
        if not library.is_file():
            message = f"cargo did not make {library}"
            raise FileNotFoundError(message)
        folder = Path(self.build_lib) / "pyrmarchgeom" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(library, folder / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI, but the library does."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; drop the interpreter and ABI tags."""
        if not self.distribution.has_ext_modules():
            message = "the wheel of pyrmarchgeom holds a native library"
            raise RuntimeError(message)
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


copy_licences()
setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
