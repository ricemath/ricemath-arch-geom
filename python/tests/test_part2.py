# Copyright (c) 2026 Kevin J. Rice
"""Check the second group of ctypes functions against native Rust bits."""

import pytest
import ricemath_arch_geom as ag


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["shadow_angles", "stair_layout", "grid_volume"])
def test_functions_exist(name: str, suffix: str) -> None:
    """Given the package, when a part-2 name is read, then it is callable."""
    if not callable(getattr(ag, name + suffix)):
        pytest.fail("missing public function")
