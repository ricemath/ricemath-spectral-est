//! Batch calls give the bits of the plain functions.

use ricemath_spectral_est::Error;
use ricemath_spectral_est::batch::{
    drw_covariance_batch, drw_power_batch, drw_structure_function_batch,
};
use ricemath_spectral_est::drw::{
    DampedRandomWalk, drw_covariance, drw_power, drw_structure_function,
};

type Plain = fn(f64, DampedRandomWalk<f64>) -> Result<f64, Error>;
type Batch = fn(&[f64], DampedRandomWalk<f64>, &mut [f64]) -> Result<Option<(usize, Error)>, Error>;

const CASES: [(Plain, Batch); 3] = [
    (drw_covariance, drw_covariance_batch),
    (drw_structure_function, drw_structure_function_batch),
    (drw_power, drw_power_batch),
];

#[cfg(test)]
fn walk() -> DampedRandomWalk<f64> {
    DampedRandomWalk {
        std_dev: 1.5,
        tau: 7.0,
    }
}

#[cfg(test)]
fn input(n: usize) -> Vec<f64> {
    let mut v = 0.001;
    (0..n)
        .map(|_| {
            let x = v;
            v += 0.013;
            x
        })
        .collect()
}

#[test]
fn each_length_has_plain_bits() {
    for (plain, batch) in CASES {
        for n in [0usize, 1, 63, 64, 65, 200] {
            let x = input(n);
            let mut out = vec![0.0; n];
            assert!(batch(&x, walk(), &mut out).unwrap().is_none());
            for (i, v) in x.iter().enumerate() {
                assert_eq!(out[i].to_bits(), plain(*v, walk()).unwrap().to_bits());
            }
        }
    }
}

#[test]
fn bad_element_only_is_nan_and_first_is_reported() {
    for (plain, batch) in CASES {
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            let mut x = input(65);
            x[40] = bad;
            let want = plain(bad, walk());
            let mut out = vec![0.0; 65];
            let got = batch(&x, walk(), &mut out).unwrap();
            match want {
                Err(e) => {
                    assert_eq!(got, Some((40, e)));
                    assert!(out[40].is_nan());
                }
                Ok(v) => {
                    assert!(got.is_none());
                    assert_eq!(out[40].to_bits(), v.to_bits());
                }
            }
            for (i, v) in x.iter().enumerate().filter(|(i, _)| *i != 40) {
                assert_eq!(out[i].to_bits(), plain(*v, walk()).unwrap().to_bits());
            }
        }
    }
}

#[test]
fn first_of_two_bad_elements_is_reported() {
    let mut x = input(10);
    x[3] = f64::NAN;
    x[6] = f64::NAN;
    let mut out = vec![0.0; 10];
    for (plain, batch) in CASES {
        let got = batch(&x, walk(), &mut out).unwrap();
        assert_eq!(got, Some((3, plain(x[3], walk()).unwrap_err())));
        assert!(out[3].is_nan());
        assert!(out[6].is_nan());
    }
}

#[test]
fn length_error() {
    for (_, batch) in CASES {
        let x = input(5);
        let mut out = vec![0.0; 4];
        assert!(matches!(
            batch(&x, walk(), &mut out),
            Err(Error::Length {
                expected: 5,
                found: 4,
                ..
            })
        ));
        let mut out = vec![0.0; 6];
        assert!(matches!(
            batch(&x, walk(), &mut out),
            Err(Error::Length { .. })
        ));
    }
}

#[test]
fn invalid_walk_is_reported_for_each_element() {
    for (plain, batch) in CASES {
        let invalid = DampedRandomWalk {
            std_dev: 0.0,
            tau: 7.0,
        };
        let mut out = [42.0; 3];
        let got = batch(&[0.0; 3], invalid, &mut out).unwrap();
        assert_eq!(got, Some((0, plain(0.0, invalid).unwrap_err())));
        assert!(out.iter().all(|v| v.is_nan()));
        assert_eq!(batch(&[], invalid, &mut []), Ok(None));
    }
}
