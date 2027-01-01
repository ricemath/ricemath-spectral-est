# Language coverage

`tools/check_language_functions.py` reads the function names of the C header in `capi/include/` and
looks for each name in the source of each language folder. A language that does not have a function
under its header name is in the table below, with the other name or the reason. The check fails when
a reason is "not written yet", and when an entry is not needed.

`*_f32` means each float32 function that the check does not find by name. Helper names (status text, work length) are in the list `HELPER` of the tool.

| language | function | other name or reason |
|---|---|---|
| python | `cosine_window_f32` | The function has no real number argument, so the types of the arguments cannot choose a form; the result is the same. |
| python | `cross_spectrum_scratch_len_f32` | The function has no real number argument, so the types of the arguments cannot choose a form. |
| python | `welch_new_f32` | `WelchStream` keeps float64 blocks between calls; a float32 stream would need a second archive type. |
| python | `welch_push_f32` | `WelchStream` keeps float64 blocks between calls; a float32 stream would need a second archive type. |
| python | `welch_finish_f32` | `WelchStream` keeps float64 blocks between calls; a float32 stream would need a second archive type. |
| python | `drw_covariance_u` | Folded into `drw_covariance`: pass `std_dev_u` and `tau_u` to get the uncertainty. |
| python | `drw_power_u` | Folded into `drw_power`: pass `std_dev_u` and `tau_u` to get the uncertainty. |
| python | `drw_structure_function_u` | Folded into `drw_structure_function`: pass `std_dev_u` and `tau_u` to get the uncertainty. |
| java | `*_f32` | The `single` flag of the call adds `_f32` to the C name at run time. |
| java | `welch_push` | Method `push` of `WelchStream`. |
| java | `welch_finish` | Method `finish` of `WelchStream`. |
| ada | `*_f32` | The crate is generic over `Real`: instantiate it with `Float` for float32. |
| ada | `welch_new` | Procedure `Start` of the package `Welch`. |
| ada | `welch_push` | Procedure `Push` of the package `Welch`. |
| ada | `welch_finish` | Procedure `Finish` of the package `Welch`. |
| matlab | `*_f32` | Single inputs become float64 before the call. There is no float32 call. |
| matlab | `welch_new` | Not in MATLAB: the gateway keeps no state between calls. Call `welch` on the whole record. |
| matlab | `welch_push` | Not in MATLAB: the gateway keeps no state between calls. Call `welch` on the whole record. |
| matlab | `welch_finish` | Not in MATLAB: the gateway keeps no state between calls. Call `welch` on the whole record. |
| excel | `*_f32` | A cell holds a float64 number. There is no 32-bit number type. |
| excel | `welch_new` | Not in the add-in: a cell function has no state. Use `SPECTRALEST.WELCH` on the whole range. |
| excel | `welch_push` | Not in the add-in: a cell function has no state. Use `SPECTRALEST.WELCH` on the whole range. |
| excel | `welch_finish` | Not in the add-in: a cell function has no state. Use `SPECTRALEST.WELCH` on the whole range. |
| ada | `cross_spectrum_scratch_len` | The name is `Scratch_Len` in the package `Cross`. |
| cobol | `drw_from_driving_amplitude*` | The names are `rmc_drw_from_driving_amp` and `rmc_drw_from_driving_amp_f32` in `cobol/c/rm_cobol.c`. |
| cobol | `drw_from_sf_infinity*` | The names are `rmc_drw_from_sf_infinity` and `rmc_drw_from_sf_infinity_f32` in `cobol/c/rm_cobol.c`. |
| excel-xll | `*_f32` | A cell holds a float64 number. There is no 32-bit number type. |
| excel-xll | `welch_new` | Not in the add-in: a cell function has no state. Use `WELCH` on the whole range. |
| excel-xll | `welch_push` | Not in the add-in: a cell function has no state. Use `WELCH` on the whole range. |
| excel-xll | `welch_finish` | Not in the add-in: a cell function has no state. Use `WELCH` on the whole range. |
| wasm | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| go | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| ada | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| r | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| java | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| csharp | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| fortran | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| cobol | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| perl | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| matlab | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| excel | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |
| excel-xll | `*_batch` | Use the scalar calls for each row. The table-call API is for Rust, C and Python. |

| python | `*_i64` | A Python `int` takes the ratio form (`*_ratio` with a denominator of 1), which gives the same result; a second path for the same numbers is not needed. |
| wasm | `*_i64` | Integer inputs use the Ratio ending. It accepts bigint values and checks float64 precision. |
| go | `*_ratio` | The forms of this language come with its own task. |
| go | `*_i64` | The forms of this language come with its own task. |
| fortran | `*_ratio` | The forms of this language come with its own task. |
| fortran | `*_i64` | The forms of this language come with its own task. |
| cobol | `*_ratio` | The forms of this language come with its own task. |
| cobol | `*_i64` | The forms of this language come with its own task. |
| java | `*_ratio` | The forms of this language come with its own task. |
| java | `*_i64` | The forms of this language come with its own task. |
| r | `*_ratio` | The forms of this language come with its own task. |
| r | `*_i64` | The forms of this language come with its own task. |
| csharp | `*_ratio` | The forms of this language come with its own task. |
| csharp | `*_i64` | The forms of this language come with its own task. |
| perl | `*_ratio` | The forms of this language come with its own task. |
| perl | `*_i64` | The forms of this language come with its own task. |
| kotlin | `*_ratio` | The forms of this language come with its own task. |
| kotlin | `*_i64` | The forms of this language come with its own task. |
| php | `*_ratio` | The forms of this language come with its own task. |
| php | `*_i64` | The forms of this language come with its own task. |
| swift | `*_ratio` | The forms of this language come with its own task. |
| swift | `*_i64` | The forms of this language come with its own task. |
| ada | `*_ratio` | The forms of this language come with its own task. |
| ada | `*_i64` | The forms of this language come with its own task. |
| matlab | `*_ratio` | The forms of this language come with its own task. |
| matlab | `*_i64` | The forms of this language come with its own task. |
| excel | `*_ratio` | The forms of this language come with its own task. |
| excel | `*_i64` | The forms of this language come with its own task. |
| excel-xll | `*_ratio` | The forms of this language come with its own task. |
| excel-xll | `*_i64` | The forms of this language come with its own task. |
| vb | `*_ratio` | The forms of this language come with its own task. |
| vb | `*_i64` | The forms of this language come with its own task. |

| wasm | `*_u_f32` | The F32 function uses the stdDev option for uncertainty. The three DRW uncertainty functions keep their U ending and have no single-precision entry in the form table. |
| wasm | `drw_from_driving_amplitude_f32` | This convenience conversion has no row in docs/number-forms.tsv. Use drwFromDrivingAmplitude and round its fields with Math.fround. |
| wasm | `drw_from_sf_infinity_f32` | This convenience conversion has no row in docs/number-forms.tsv. Use drwFromSfInfinity and round its fields with Math.fround. |
| wasm | `fast_scratch_len_f32` | The function returns a buffer count. The form table has no f32 form for this function. |
| wasm | `welch_new_f32` | WelchStream keeps a float64 archive in the current C buffer layout. It cannot store a float32 stream. |
| wasm | `welch_push_f32` | WelchStream keeps a float64 archive in the current C buffer layout. It cannot store a float32 stream. |
| wasm | `welch_finish_f32` | WelchStream keeps a float64 archive in the current C buffer layout. It cannot store a float32 stream. |
