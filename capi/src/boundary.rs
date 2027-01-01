//! Checked caller-owned buffers for the C boundary.
use core::mem::{align_of, size_of};
use core::ptr;
use ricemath_spectral_est::Error;

/// Optional error detail. Text is UTF-8 and zero terminated.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Detail {
    /// Zero on success, otherwise the returned status.
    pub kind: i32,
    /// Argument name, or function name for overflow.
    pub argument: [u8; 64],
    /// Error rule.
    pub reason: [u8; 256],
}

/// A read-only slice. Null is valid only for length zero.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct View<T> {
    /// Pointer to initialized elements.
    pub data: *const T,
    /// Element count.
    pub len: usize,
}

/// An output slice with separate caller-owned staging storage.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Buffer<T> {
    /// Pointer to initialized elements. Changes only on success.
    pub data: *mut T,
    /// Element count in both arrays.
    pub len: usize,
    /// Separate writable storage. Contents are unspecified after a call.
    pub staging: *mut T,
}

#[derive(Clone, Copy)]
pub(crate) struct Region {
    pointer: *mut u8,
    start: usize,
    bytes: usize,
    alignment: usize,
    name: &'static str,
    write: bool,
    staging: *mut u8,
}

impl<T> View<T> {
    pub(crate) fn region(&self, name: &'static str) -> Region {
        Region {
            pointer: self.data.cast_mut().cast(),
            start: self.data.addr(),
            bytes: self.len.saturating_mul(size_of::<T>()),
            alignment: align_of::<T>(),
            name,
            write: false,
            staging: ptr::null_mut(),
        }
    }
    pub(crate) unsafe fn slice<'a>(&self) -> &'a [T] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: The caller contract and region checks establish a valid shared slice.
        unsafe { core::slice::from_raw_parts(self.data, self.len) }
    }
}

impl<T: Copy> Buffer<T> {
    pub(crate) fn regions(&self, name: &'static str) -> [Region; 2] {
        let region = Region {
            pointer: self.data.cast(),
            start: self.data.addr(),
            bytes: self.len.saturating_mul(size_of::<T>()),
            alignment: align_of::<T>(),
            name,
            write: true,
            staging: self.staging.cast(),
        };
        [
            region,
            Region {
                pointer: self.staging.cast(),
                start: self.staging.addr(),
                staging: ptr::null_mut(),
                ..region
            },
        ]
    }
    pub(crate) unsafe fn slice<'a>(&self) -> &'a mut [T] {
        if self.len == 0 {
            return &mut [];
        }
        // SAFETY: All staging regions were checked for size, alignment and disjointness.
        unsafe { core::slice::from_raw_parts_mut(self.staging, self.len) }
    }
    pub(crate) unsafe fn set(&self, value: T) -> Result<(), Failure> {
        if self.len != 1 {
            return Err(Failure::new(2, "result", "length must be one"));
        }
        // SAFETY: The result staging region is valid for one element.
        unsafe {
            self.staging.write(value);
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct Failure {
    kind: i32,
    name: &'static str,
    reason: &'static str,
}
impl Failure {
    pub(crate) const fn new(kind: i32, name: &'static str, reason: &'static str) -> Self {
        Self { kind, name, reason }
    }
}
impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::InvalidInput { name, reason } => Self::new(1, name, reason),
            Error::Length { name, .. } => Self::new(2, name, "invalid slice length"),
            Error::Overflow { function } => Self::new(3, function, "the value does not fit"),
            _ => Self::new(5, "internal", "internal error"),
        }
    }
}
fn check(region: Region) -> Result<(), Failure> {
    if region.bytes == 0 {
        return Ok(());
    }
    if region.start == 0 {
        return Err(Failure::new(4, region.name, "null pointer"));
    }
    if region.start.checked_rem(region.alignment) != Some(0) {
        return Err(Failure::new(1, region.name, "unaligned pointer"));
    }
    if region.bytes > isize::MAX.unsigned_abs() || region.start.checked_add(region.bytes).is_none()
    {
        return Err(Failure::new(3, region.name, "pointer range overflow"));
    }
    Ok(())
}
fn overlap(a: Region, b: Region) -> bool {
    a.bytes != 0
        && b.bytes != 0
        && a.start < b.start.saturating_add(b.bytes)
        && b.start < a.start.saturating_add(a.bytes)
}
fn validate(regions: &[Region]) -> Result<(), Failure> {
    for (i, &a) in regions.iter().enumerate() {
        check(a)?;
        for &b in regions.iter().take(i) {
            if (a.write || b.write) && overlap(a, b) {
                return Err(Failure::new(1, a.name, "buffers must not overlap"));
            }
        }
    }
    Ok(())
}
pub(crate) unsafe fn report(detail: *mut Detail, result: Result<(), Failure>) -> i32 {
    let (kind, name, reason) = match result {
        Ok(()) => (0, "", ""),
        Err(e) => (e.kind, e.name, e.reason),
    };
    if !detail.is_null() {
        let mut value = Detail {
            kind,
            argument: [0; 64],
            reason: [0; 256],
        };
        for (to, &from) in value.argument.iter_mut().take(63).zip(name.as_bytes()) {
            *to = from;
        }
        for (to, &from) in value.reason.iter_mut().take(255).zip(reason.as_bytes()) {
            *to = from;
        }
        // SAFETY: The detail pointer has been validated and is separate from all data.
        unsafe {
            detail.write(value);
        }
    }
    kind
}

pub(crate) unsafe fn run<const N: usize>(
    detail: *mut Detail,
    regions: [Region; N],
    operation: impl FnOnce() -> Result<(), Failure>,
) -> i32 {
    let detail_region = Region {
        pointer: detail.cast(),
        start: detail.addr(),
        bytes: if detail.is_null() {
            0
        } else {
            size_of::<Detail>()
        },
        alignment: align_of::<Detail>(),
        name: "detail",
        write: true,
        staging: ptr::null_mut(),
    };
    if let Err(e) = check(detail_region) {
        return e.kind;
    }
    if regions.iter().any(|&r| overlap(r, detail_region)) {
        return 1;
    }
    if let Err(e) = validate(&regions) {
        // SAFETY: The detail region is valid and disjoint from all arguments.
        return unsafe { report(detail, Err(e)) };
    }
    for r in &regions {
        if !r.staging.is_null() && r.bytes != 0 {
            // SAFETY: Validated disjoint byte ranges; initialized input is a caller precondition.
            unsafe {
                ptr::copy_nonoverlapping(r.pointer.cast_const(), r.staging, r.bytes);
            }
        }
    }
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(operation))
        .unwrap_or_else(|_| Err(Failure::new(5, "internal", "unexpected panic")));
    if result.is_ok() {
        for r in &regions {
            if !r.staging.is_null() && r.bytes != 0 {
                // SAFETY: Validated disjoint byte ranges; the operation has returned and its borrows ended.
                unsafe {
                    ptr::copy_nonoverlapping(r.staging, r.pointer, r.bytes);
                }
            }
        }
    }
    // SAFETY: The optional detail region is valid and disjoint from all arguments.
    unsafe { report(detail, result) }
}

pub(crate) fn choice<T: Copy>(value: u32, values: &[T], name: &'static str) -> Result<T, Failure> {
    usize::try_from(value)
        .ok()
        .and_then(|i| values.get(i))
        .copied()
        .ok_or(Failure::new(1, name, "invalid enumeration"))
}
