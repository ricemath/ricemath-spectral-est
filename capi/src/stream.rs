//! Streaming Welch with a caller-owned sample archive.
use crate::boundary::Failure;
use ricemath_spectral_est::{Error, Float, Welch, WelchOptions};

#[derive(Clone, Copy)]
pub(crate) enum Mode {
    New,
    Push,
    Finish,
}

pub(crate) struct Stream<'a, T> {
    pub(crate) rate: T,
    pub(crate) options: WelchOptions,
    pub(crate) window: &'a [T],
    pub(crate) x: &'a [T],
    pub(crate) archive: &'a mut [T],
    pub(crate) used: &'a mut [usize],
    pub(crate) result: &'a mut [usize],
    pub(crate) power: &'a mut [T],
    pub(crate) scratch: &'a mut [T],
}

pub(crate) fn apply<T: Float>(mode: Mode, a: &mut Stream<'_, T>) -> Result<(), Failure> {
    if a.used.len() != 1 || a.result.len() != 1 {
        return Err(Failure::new(2, "used/result", "length must be one"));
    }
    let used = a
        .used
        .first_mut()
        .ok_or(Failure::new(2, "used", "length must be one"))?;
    let result = a
        .result
        .first_mut()
        .ok_or(Failure::new(2, "result", "length must be one"))?;
    if matches!(mode, Mode::New) {
        *used = 0;
    }
    let end = if matches!(mode, Mode::Push) {
        used.checked_add(a.x.len())
            .ok_or(Failure::new(3, "archive", "sample count overflow"))?
    } else {
        if !a.x.is_empty() {
            return Err(Failure::new(1, "x", "must be empty for new or finish"));
        }
        *used
    };
    let archive_len = a.archive.len();
    let tail = a.archive.get_mut(*used..end).ok_or(Error::Length {
        name: "archive",
        expected: end,
        found: archive_len,
    })?;
    if matches!(mode, Mode::Push) {
        tail.copy_from_slice(a.x);
    }
    let samples = a.archive.get(..end).ok_or(Error::Length {
        name: "archive",
        expected: end,
        found: archive_len,
    })?;
    let mut state = Welch::new(a.rate, a.window, a.options, a.power, a.scratch)?;
    state.push(samples)?;
    if matches!(mode, Mode::Finish) {
        *result = state.finish()?;
    } else {
        *result = 0;
    }
    *used = end;
    Ok(())
}
