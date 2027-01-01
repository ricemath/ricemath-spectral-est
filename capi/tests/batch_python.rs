//! Replay Python buffer calls against scalar calls through the same C library.
#[test]
fn python_double_buffers_match_scalar_bits() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let library = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join(format!(
            "{}ricemath_spectral_est_capi{}",
            std::env::consts::DLL_PREFIX,
            std::env::consts::DLL_SUFFIX
        ));
    let script = r#"
from array import array
import ctypes
import math
import struct
import pyrmathspectralest as s

bits = lambda x: struct.pack('d', x)
walk = s.Walk(1.5, 7.0)
for name in ('drw_covariance', 'drw_structure_function', 'drw_power'):
    scalar, batch = getattr(s, name), getattr(s, name + '_batch')
    for n in (0, 1, 63, 64, 65, 200):
        for bad in (None, float('nan'), float('inf'), -1.0):
            values = array('d', [0.25] * n)
            if bad is not None and n:
                values[n // 2] = bad
            for source in (values, memoryview(values), (ctypes.c_double * n)(*values)):
                out = array('d', [0.0] * n)
                failure = batch(source, walk, out)
                expected = None
                for i, x in enumerate(values):
                    try:
                        want = scalar(x, walk)
                    except s.SpectralEstError as e:
                        assert math.isnan(out[i])
                        if expected is None:
                            expected = i, e
                    else:
                        assert bits(out[i]) == bits(want)
                if expected is None:
                    assert failure is None
                else:
                    i, e = expected
                    assert failure[0] == i
                    assert (failure[1].kind, failure[1].name, failure[1].reason) == (e.kind, e.name, e.reason)
    values = array('d', [0.25, 0.5, 1.0, 2.0])
    output = array('d', [42.0] * 4)
    assert batch(memoryview(values)[::2], walk, memoryview(output)[::2]) is None
    assert output[1::2] == array('d', [42.0, 42.0])
    assert bits(output[0]) == bits(scalar(values[0], walk))
    assert bits(output[2]) == bits(scalar(values[2], walk))
    for n in (3, 5):
        out = array('d', [42.0] * n)
        try:
            batch(values, walk, out)
        except s.SpectralEstError as e:
            assert e.kind == 'length'
        else:
            raise AssertionError('length mismatch accepted')
        assert out == array('d', [42.0] * n)
    for bad in (array('f', [1.0]), b'12345678'):
        try:
            batch(bad, walk, array('d', [0.0]))
        except TypeError:
            pass
        else:
            raise AssertionError('non-double input accepted')
    try:
        batch(values, walk, memoryview(bytes(32)).cast('d'))
    except TypeError:
        pass
    else:
        raise AssertionError('read-only output accepted')
print('Python batch buffers: passed')
"#;
    let result = std::process::Command::new("python3")
        .args(["-B", "-c", script])
        .env("PYTHONPATH", root.join("python"))
        .env("PYRMATHSPECTRALEST_LIB", library)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
