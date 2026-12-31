step "language functions: each language has each function of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
if [ -f target/release/libricemath_arch_geom_capi.so ]; then
    python3 -I tools/check_language_functions.py --exports target/release/libricemath_arch_geom_capi.so
fi
