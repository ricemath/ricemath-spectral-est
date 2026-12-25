# Language coverage

`tools/check_language_functions.py` reads the function names of the C header in `capi/include/` and
looks for each name in the source of each language folder. A language that does not have a function
under its header name is in the table below, with the other name or the reason. The check fails when
a reason is "not written yet", and when an entry is not needed.

`*_f32` means each float32 function that the check does not find by name. The other functions that a
user does not call (work length of a scratch buffer) are in the list `NOT_CALLED` of the tool.

| language | function | other name or reason |
|---|---|---|
| go | `*_f32` | The pure Go port is generic over `Float`, so one function serves float32 and float64. The `go/cgo` package has the `F32` names for part of the list. |
| python | `*_f32` | The wrapper calls the float64 functions only. |
| python | `drw_covariance_u` | Folded into `drw_covariance`: pass `std_dev_u` and `tau_u` to get the uncertainty. |
| python | `drw_power_u` | Folded into `drw_power`: pass `std_dev_u` and `tau_u` to get the uncertainty. |
| python | `drw_structure_function_u` | Folded into `drw_structure_function`: pass `std_dev_u` and `tau_u` to get the uncertainty. |
| wasm | `*_f32` | The JavaScript package takes `Float32Array` and converts it to float64. It has no float32 call. |
| java | `*_f32` | The `single` flag of the call adds `_f32` to the C name at run time. |
| java | `welch_push` | Method `push` of `WelchStream`. |
| java | `welch_finish` | Method `finish` of `WelchStream`. |
| ada | `*_f32` | The crate is generic over `Real`: instantiate it with `Float` for float32. |
| ada | `welch_new` | Procedure `Start` of the package `Welch`. |
| ada | `welch_push` | Procedure `Push` of the package `Welch`. |
| ada | `welch_finish` | Procedure `Finish` of the package `Welch`. |
| matlab | `*_f32` | Single inputs are converted to double. There is no float32 call. |
| matlab | `welch_new` | Not in MATLAB: the gateway keeps no state between calls. Call `welch` on the whole record. |
| matlab | `welch_push` | Not in MATLAB: the gateway keeps no state between calls. Call `welch` on the whole record. |
| matlab | `welch_finish` | Not in MATLAB: the gateway keeps no state between calls. Call `welch` on the whole record. |
| excel | `*_f32` | A cell holds a float64 number. There is no 32-bit number type. |
| excel | `welch_new` | Not in the add-in: a cell function has no state. Use `SPECTRALEST.WELCH` on the whole range. |
| excel | `welch_push` | Not in the add-in: a cell function has no state. Use `SPECTRALEST.WELCH` on the whole range. |
| excel | `welch_finish` | Not in the add-in: a cell function has no state. Use `SPECTRALEST.WELCH` on the whole range. |
