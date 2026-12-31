step "Assistant descriptions: self-test and check"
PYRMATHSPECTRALEST_LIB="${PYRMATHSPECTRALEST_LIB:-$PWD/target/release/libricemath_spectral_est_capi.so}" PYTHONPATH=python python3 -B tools/check_assistant.py pyrmathspectralest --self-test
PYRMATHSPECTRALEST_LIB="${PYRMATHSPECTRALEST_LIB:-$PWD/target/release/libricemath_spectral_est_capi.so}" PYTHONPATH=python python3 -B tools/check_assistant.py pyrmathspectralest
