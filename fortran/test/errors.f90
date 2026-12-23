! Given rejected inputs, when called from Fortran, then status reports failure and outputs stay unchanged.
program errors
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_spectral_est
  implicit none
  real(c_double), target :: x(8), window(4), power(3), scratch(8192)
  real(c_double), target :: std_dev(1), uncertainty(3), bias(3), dof(3), empty(0)
  real(c_double), target :: t(8), frequencies(3), direct(3), fast(3), freq(1), freq_sd(2)
  real(c_float), target :: short_window(4)
  type(rm_complex_f64), target :: analytic(8), work(8192), tone(8), tone_sd(1)
  type(rm_complexvariance_f64), target :: variance(8)
  type(rm_detail) :: detail
  integer(c_int32_t) :: status
  integer :: i
  x = [1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double, &
       3.0_c_double, 2.0_c_double, 1.0_c_double, 0.0_c_double]
  short_window = 0
  freq = 0
  freq_sd = 0
  direct = 0
  fast = 0
  window = 1
  power = 42
  scratch = 0
  std_dev = -1
  uncertainty = 42
  bias = 42
  dof = 42
  status = welch(x, 1.0_c_double, window, 2_c_size_t, 1_c_int32_t, &
      0_c_int32_t, power, scratch, detail, std_dev, uncertainty, bias, dof)
  call rejected(status, 'std_dev')
  if (any(abs(power-42.0_c_double) > 0) .or. any(abs(uncertainty-42.0_c_double) > 0)) stop 2
  std_dev = 0.1_c_double
  status = welch(x, 1.0_c_double, window, 2_c_size_t, 1_c_int32_t, &
      0_c_int32_t, power, scratch, detail, std_dev)
  call rejected(status, 'outputs')
  status = welch(x, -1.0_c_double, window, 2_c_size_t, 1_c_int32_t, &
      0_c_int32_t, power, scratch, detail)
  call rejected(status, 'rate')
  status = kaiser(ieee_value(0.0_c_double, ieee_quiet_nan), window, detail)
  call rejected(status, 'beta')
  if (any(abs(window-1.0_c_double) > 0)) stop 3
  status = cosine_window(1_c_int32_t, 1_c_int32_t, empty, detail)
  call rejected(status, 'out')
  status = cosine_window_f32(99_c_int32_t, 1_c_int32_t, short_window, detail)
  call rejected(status, 'window')
  analytic%re = 42
  analytic%im = 42
  work%re = 0
  work%im = 0
  variance%re = 0
  variance%im = 0
  variance%covariance = 0
  std_dev = -1
  status = analytic_signal(x, analytic, work, detail, std_dev, variance)
  call rejected(status, 'std_dev')
  if (any(abs(analytic%re-42.0_c_double) > 0)) stop 4
  std_dev = 0
  status = analytic_signal(x, analytic, work, detail, std_dev, variance)
  if (status /= RM_OK .or. any(abs(variance%re) > 0) .or. any(abs(variance%im) > 0)) stop 5
  ! Given omitted weights, when direct and fast methods run, then they agree.
  do i=1,8
    t(i) = real(i-1,c_double)
    tone(i)%re = cos(0.7_c_double*t(i))
    tone(i)%im = sin(0.7_c_double*t(i))
  end do
  frequencies = [0.1_c_double, 0.2_c_double, 0.3_c_double]
  status = lomb_scargle(t=t, y=x, frequencies=frequencies, terms=1_c_size_t, &
      fit_mean=1_c_int32_t, power=direct, detail=detail)
  if (status /= RM_OK) stop 6
  status = lomb_scargle_fast(t=t, y=x, frequencies=frequencies, terms=1_c_size_t, &
      fit_mean=1_c_int32_t, power=fast, scratch=scratch, detail=detail)
  if (status /= RM_OK .or. any(abs(fast-direct) > 1e-8_c_double)) stop 7
  tone_sd%re = 0.1_c_double
  tone_sd%im = 0.1_c_double
  status = tone_frequency(tone, work, freq, detail, tone_sd, freq_sd)
  call rejected(status, 'outputs')
  print '(A)', 'Fortran errors and optional arguments PASS'
contains
  subroutine rejected(value, argument)
    integer(c_int32_t), intent(in) :: value
    character(*), intent(in) :: argument
    integer :: j
    if (value == RM_OK .or. value /= detail%kind) stop 10
    if (detail%reason(1) == c_null_char) stop 11
    do j=1,len(argument)
      if (detail%argument(j) /= argument(j:j)) then
        print *, argument, detail%argument
        stop 12
      end if
    end do
  end subroutine rejected
end program errors
