//! D5.6, D5.14, D5.15: Node checks shared fresh points, error kinds and the damped random walk
//! uncertainty against the Rust results. The gate builds `wasm/js/ricemath_spectral_est.wasm` first.
use core::fmt::Write as _;
use ricemath_spectral_est::drw::{
    DampedRandomWalk, drw_covariance_u, drw_log_likelihood, drw_power, drw_power_u,
    drw_structure_function_u,
};
use ricemath_spectral_est::{
    Complex, ComplexVariance, Detrend, Error, LombScargle, Scaling, WelchOptions,
    false_alarm_probability, kaiser, polar, welch,
};
use std::process::Command;
#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

#[cfg(test)]
fn error_json(name: &str, e: Error) -> String {
    match e {
        Error::InvalidInput { name: arg, reason } => {
            format!(
                "\"{name}\":{{\"kind\":\"input\",\"argument\":\"{arg}\",\"reason\":\"{reason}\"}}"
            )
        }
        Error::Length { name: arg, .. } => {
            format!("\"{name}\":{{\"kind\":\"length\",\"argument\":\"{arg}\",\"reason\":null}}")
        }
        Error::Overflow { function } => {
            format!(
                "\"{name}\":{{\"kind\":\"overflow\",\"argument\":\"{function}\",\"reason\":null}}"
            )
        }
        other => panic!("{name}: unexpected {other:?}"),
    }
}

#[cfg(test)]
fn pair_json(name: &str, v: (f64, f64)) -> String {
    format!(
        "\"{name}\":[\"{:016x}\",\"{:016x}\"]",
        v.0.to_bits(),
        v.1.to_bits()
    )
}

/// The Rust errors of the calls that `binding.mjs` repeats, as a JSON object body.
#[cfg(test)]
fn errors_json() -> String {
    let bad_walk = DampedRandomWalk {
        std_dev: 0.0,
        tau: 1.0,
    };
    let good = DampedRandomWalk {
        std_dev: 1.0,
        tau: 1.0,
    };
    let huge = DampedRandomWalk {
        std_dev: 1e200,
        tau: 1.0,
    };
    let o = LombScargle {
        terms: 1,
        fit_mean: true,
    };
    let w = WelchOptions {
        overlap: 5,
        detrend: Detrend::Constant,
        scaling: Scaling::Density,
    };
    let (mut p, mut s) = ([0.0; 4], [0.0; 16]);
    let nan = ComplexVariance {
        re: 1.0,
        im: 1.0,
        covariance: 0.0,
    };
    let x = [1.0, 2.0, 3.0, 4.0];
    let errors = [
        error_json("kaiserBeta", kaiser(-1.0, &mut [0.0; 3]).unwrap_err()),
        error_json("kaiserLength", kaiser(1.0, &mut []).unwrap_err()),
        error_json(
            "polarValue",
            polar(Complex::new(f64::NAN, 0.0), nan).unwrap_err(),
        ),
        error_json(
            "falseAlarmPower",
            false_alarm_probability(1.5, 20, o).unwrap_err(),
        ),
        error_json("drwPowerWalk", drw_power(0.1, bad_walk).unwrap_err()),
        error_json(
            "drwPowerUStdDev",
            drw_power_u(0.1, good, -1.0, 0.1).unwrap_err(),
        ),
        error_json(
            "drwLikelihoodOverflow",
            drw_log_likelihood(&[0.0, 1.0], &[0.0, 0.0], &[0.0, 0.0], 0.0, huge).unwrap_err(),
        ),
        error_json(
            "welchOverlap",
            welch(&x, 1.0, &[1.0, 1.0], w, &mut p, &mut s).unwrap_err(),
        ),
        error_json(
            "welchLength",
            welch(
                &x,
                1.0,
                &[1.0; 6],
                WelchOptions { overlap: 0, ..w },
                &mut p,
                &mut s,
            )
            .unwrap_err(),
        ),
    ];
    errors.join(",")
}

#[test]
fn node_agrees_on_fresh_points_errors_and_drw_uncertainty() {
    let walk = DampedRandomWalk {
        std_dev: 1.5,
        tau: 2.0,
    };
    let mut json = format!("{{\"errors\":{{{}", errors_json());
    let _ = write!(
        json,
        "}},\"drw\":{{{},{},{}}}}}",
        pair_json(
            "covariance",
            drw_covariance_u(0.75, walk, 0.125, 0.25).unwrap()
        ),
        pair_json(
            "structure",
            drw_structure_function_u(0.75, walk, 0.125, 0.25).unwrap()
        ),
        pair_json("power", drw_power_u(0.75, walk, 0.125, 0.25).unwrap()),
    );
    let dir = std::env::temp_dir().join("ricemath-spectral-est-wasm-binding");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("expected.json");
    std::fs::write(&file, json).unwrap();
    if !tool_present("node", "--version") {
        return;
    }
    let status = Command::new("node")
        .arg("wasm/tests/binding.mjs")
        .arg(&file)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .status()
        .expect("node is needed to run this test");
    assert!(status.success(), "the Node binding checks failed");
}
