step "language functions: the names of the C library are the names of the header"
cargo build --offline --locked $J --release -p ricemath-spectral-est-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_spectral_est_capi.so
