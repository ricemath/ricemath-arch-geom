step "assistant catalog: examples, search questions and checker self-test"
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py
PYTHONPATH=python RICEMATH_ARCH_GEOM_LIB="$PWD/target/release/libricemath_arch_geom_capi.so" \
    python3 tools/check_assistant.py pyrmatharchgeom --self-test
PYTHONPATH=python RICEMATH_ARCH_GEOM_LIB="$PWD/target/release/libricemath_arch_geom_capi.so" \
    python3 tools/check_assistant.py pyrmatharchgeom
step "assistant catalog: installed wheel resource equals the documentation"
env -u PYTHONPATH -u RICEMATH_ARCH_GEOM_LIB -u RICEMATH_ARCH_GEOM_PYO3 \
    target/wheel-venv/bin/python -I -m pytest -q -p no:cacheprovider --import-mode=importlib \
    --rootdir=. python/tests/test_assistant.py
