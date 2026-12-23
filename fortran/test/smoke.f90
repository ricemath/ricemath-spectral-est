! Given a periodic Hann window, when called through Fortran, then C returns its values.
program smoke
  use, intrinsic :: iso_c_binding
  use ricemath_spectral_est
  implicit none
  real(c_double), target :: window(4)
  type(rm_detail) :: detail
  integer(c_int32_t) :: status
  window = 0
  status = cosine_window(1_c_int32_t, 1_c_int32_t, window, detail)
  if (status /= RM_OK) stop 1
  if (maxval(abs(window - [0.0_c_double, 0.5_c_double, 1.0_c_double, 0.5_c_double])) > 1e-14_c_double) stop 2
  status = cosine_window(99_c_int32_t, 1_c_int32_t, window, detail)
  if (status /= RM_INVALID_INPUT .or. detail%kind /= status) stop 3
  if (detail%argument(1) == c_null_char .or. detail%reason(1) == c_null_char) stop 4
  print '(A)', 'Fortran smoke PASS'
end program smoke
