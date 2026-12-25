  ! Call rm_spectralest_cosine_window. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_cosine_window. See README.md for inputs.
  function cosine_window(window, symmetry, out, detail) result(status)
    integer(c_int32_t), intent(in) :: window
    integer(c_int32_t), intent(in) :: symmetry
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_cosinewindowargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%window = window
    args%symmetry = symmetry
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_cosine_window(args, detail)
  end function cosine_window
  ! Call rm_spectralest_polar. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_polar. See README.md for inputs.
  function polar(value, variance, result, detail) result(status)
    type(rm_complex_f64), intent(in) :: value
    type(rm_complexvariance_f64), intent(in) :: variance
    type(rm_polar_f64), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_polarargs) :: args
    type(rm_polar_f64), target :: stage_result(size(result))
    args%value = value
    args%variance = variance
    args%result = rm_buffer_polar_f64(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_polar(args, detail)
  end function polar
  ! Call rm_spectralest_kaiser. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_kaiser. See README.md for inputs.
  function kaiser(beta, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: beta
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_kaiserargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%beta = beta
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_kaiser(args, detail)
  end function kaiser
  ! Call rm_spectralest_coherent_gain. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_coherent_gain. See README.md for inputs.
  function coherent_gain(window, result, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_coherentgainargs) :: args
    real(RM_REAL_KIND), target :: stage_result(size(result))
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%result = RM_BUFFER_REAL(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_coherent_gain(args, detail)
  end function coherent_gain
  ! Call rm_spectralest_noise_bandwidth. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_noise_bandwidth. See README.md for inputs.
  function noise_bandwidth(window, result, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_noisebandwidthargs) :: args
    real(RM_REAL_KIND), target :: stage_result(size(result))
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%result = RM_BUFFER_REAL(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_noise_bandwidth(args, detail)
  end function noise_bandwidth
  ! Call rm_spectralest_dpss. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_dpss. See README.md for inputs.
  function dpss(half_bandwidth, count, out, ratios, work, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: half_bandwidth
    integer(c_size_t), intent(in) :: count
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: ratios(:)
    real(c_double), contiguous, target, intent(inout) :: work(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_dpssargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    real(RM_REAL_KIND), target :: stage_ratios(size(ratios))
    real(c_double), target :: stage_work(size(work))
    args%half_bandwidth = half_bandwidth
    args%count = count
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%ratios = RM_BUFFER_REAL(c_loc(ratios), size(ratios, kind=c_size_t), c_loc(stage_ratios))
    args%work = RM_DOUBLE_BUFFER(c_loc(work), size(work, kind=c_size_t), c_loc(stage_work))
    status = rm_spectralest_dpss(args, detail)
  end function dpss
  ! Call rm_spectralest_welch. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_welch. See README.md for inputs.
  function welch_values(x, rate, window, overlap, detrend, scaling, power, scratch, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_welchargs) :: args
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%rate = rate
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%overlap = overlap
    args%detrend = detrend
    args%scaling = scaling
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_welch(args, detail)
  end function welch_values
  ! Call rm_spectralest_welch_u. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_welch_u. See README.md for inputs.
  function welch_u(x, std_dev, rate, window, overlap, detrend, scaling, power, uncertainty_std_dev, &
    bias, degrees_of_freedom, scratch, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: uncertainty_std_dev(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: bias(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: degrees_of_freedom(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_welchuargs) :: args
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(RM_REAL_KIND), target :: stage_uncertainty_std_dev(size(uncertainty_std_dev))
    real(RM_REAL_KIND), target :: stage_bias(size(bias))
    real(RM_REAL_KIND), target :: stage_degrees_of_freedom(size(degrees_of_freedom))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%rate = rate
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%overlap = overlap
    args%detrend = detrend
    args%scaling = scaling
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%uncertainty_std_dev = RM_BUFFER_REAL(c_loc(uncertainty_std_dev), size(uncertainty_std_dev, kind=c_size_t), c_loc(stage_uncertainty_std_dev))
    args%bias = RM_BUFFER_REAL(c_loc(bias), size(bias, kind=c_size_t), c_loc(stage_bias))
    args%degrees_of_freedom = RM_BUFFER_REAL(c_loc(degrees_of_freedom), size(degrees_of_freedom, kind=c_size_t), c_loc(stage_degrees_of_freedom))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_welch_u(args, detail)
  end function welch_u
  ! Call rm_spectralest_stft. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_stft. See README.md for inputs.
  function stft_values(x, window, hop, out, scratch, result, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: hop
    type(rm_complex_f64), contiguous, target, intent(inout) :: out(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: scratch(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_stftargs) :: args
    type(rm_complex_f64), target :: stage_out(size(out))
    type(rm_complex_f64), target :: stage_scratch(size(scratch))
    integer(c_size_t), target :: stage_result(size(result))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%hop = hop
    args%out = rm_buffer_complex_f64(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%scratch = rm_buffer_complex_f64(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_stft(args, detail)
  end function stft_values
  ! Call rm_spectralest_istft. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_istft. See README.md for inputs.
  function istft(x, window, hop, out, scratch, result, detail) result(status)
    type(rm_complex_f64), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: hop
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: scratch(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_istftargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    type(rm_complex_f64), target :: stage_scratch(size(scratch))
    integer(c_size_t), target :: stage_result(size(result))
    args%x = rm_view_complex_f64(c_loc(x), size(x, kind=c_size_t))
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%hop = hop
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%scratch = rm_buffer_complex_f64(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_istft(args, detail)
  end function istft
  ! Call rm_spectralest_analytic_signal. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_analytic_signal. See README.md for inputs.
  function analytic_signal_values(x, out, scratch, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: out(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_analyticsignalargs) :: args
    type(rm_complex_f64), target :: stage_out(size(out))
    type(rm_complex_f64), target :: stage_scratch(size(scratch))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%out = rm_buffer_complex_f64(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%scratch = rm_buffer_complex_f64(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_analytic_signal(args, detail)
  end function analytic_signal_values
  ! Call rm_spectralest_stft_u. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_stft_u. See README.md for inputs.
  function stft_u(x, std_dev, window, hop, out, variance, scratch, result, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: hop
    type(rm_complex_f64), contiguous, target, intent(inout) :: out(:)
    type(rm_complexvariance_f64), contiguous, target, intent(inout) :: variance(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: scratch(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_stftuargs) :: args
    type(rm_complex_f64), target :: stage_out(size(out))
    type(rm_complexvariance_f64), target :: stage_variance(size(variance))
    type(rm_complex_f64), target :: stage_scratch(size(scratch))
    integer(c_size_t), target :: stage_result(size(result))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%hop = hop
    args%out = rm_buffer_complex_f64(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%variance = rm_buffer_complexvariance_f64(c_loc(variance), size(variance, kind=c_size_t), c_loc(stage_variance))
    args%scratch = rm_buffer_complex_f64(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_stft_u(args, detail)
  end function stft_u
  ! Call rm_spectralest_analytic_signal_u. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_analytic_signal_u. See README.md for inputs.
  function analytic_signal_u(x, std_dev, out, variance, scratch, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: out(:)
    type(rm_complexvariance_f64), contiguous, target, intent(inout) :: variance(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_analyticsignaluargs) :: args
    type(rm_complex_f64), target :: stage_out(size(out))
    type(rm_complexvariance_f64), target :: stage_variance(size(variance))
    type(rm_complex_f64), target :: stage_scratch(size(scratch))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%out = rm_buffer_complex_f64(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%variance = rm_buffer_complexvariance_f64(c_loc(variance), size(variance, kind=c_size_t), c_loc(stage_variance))
    args%scratch = rm_buffer_complex_f64(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_analytic_signal_u(args, detail)
  end function analytic_signal_u
  ! Call rm_spectralest_multitaper. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_multitaper. See README.md for inputs.
  function multitaper_values(x, rate, half_bandwidth, taper_count, power, scratch, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), intent(in) :: half_bandwidth
    integer(c_size_t), intent(in) :: taper_count
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(c_double), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_multitaperargs) :: args
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(c_double), target :: stage_scratch(size(scratch))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%rate = rate
    args%half_bandwidth = half_bandwidth
    args%taper_count = taper_count
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%scratch = RM_DOUBLE_BUFFER(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_multitaper(args, detail)
  end function multitaper_values
  ! Call rm_spectralest_multitaper_adaptive. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_multitaper_adaptive. See README.md for inputs.
  function multitaper_adaptive(x, rate, half_bandwidth, taper_count, power, scratch, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), intent(in) :: half_bandwidth
    integer(c_size_t), intent(in) :: taper_count
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(c_double), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_multitaperadaptiveargs) :: args
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(c_double), target :: stage_scratch(size(scratch))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%rate = rate
    args%half_bandwidth = half_bandwidth
    args%taper_count = taper_count
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%scratch = RM_DOUBLE_BUFFER(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_multitaper_adaptive(args, detail)
  end function multitaper_adaptive
  ! Call rm_spectralest_multitaper_f_test. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_multitaper_f_test. See README.md for inputs.
  function multitaper_f_test(x, rate, half_bandwidth, taper_count, f, scratch, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), intent(in) :: half_bandwidth
    integer(c_size_t), intent(in) :: taper_count
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: f(:)
    real(c_double), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_multitaperftestargs) :: args
    real(RM_REAL_KIND), target :: stage_f(size(f))
    real(c_double), target :: stage_scratch(size(scratch))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%rate = rate
    args%half_bandwidth = half_bandwidth
    args%taper_count = taper_count
    args%f = RM_BUFFER_REAL(c_loc(f), size(f, kind=c_size_t), c_loc(stage_f))
    args%scratch = RM_DOUBLE_BUFFER(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_multitaper_f_test(args, detail)
  end function multitaper_f_test
  ! Call rm_spectralest_multitaper_u. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_multitaper_u. See README.md for inputs.
  function multitaper_u(x, std_dev, rate, half_bandwidth, taper_count, weighting, power, &
    uncertainty_std_dev, bias, degrees_of_freedom, scratch, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), intent(in) :: half_bandwidth
    integer(c_size_t), intent(in) :: taper_count
    integer(c_int32_t), intent(in) :: weighting
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: uncertainty_std_dev(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: bias(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: degrees_of_freedom(:)
    real(c_double), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_multitaperuargs) :: args
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(RM_REAL_KIND), target :: stage_uncertainty_std_dev(size(uncertainty_std_dev))
    real(RM_REAL_KIND), target :: stage_bias(size(bias))
    real(RM_REAL_KIND), target :: stage_degrees_of_freedom(size(degrees_of_freedom))
    real(c_double), target :: stage_scratch(size(scratch))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%rate = rate
    args%half_bandwidth = half_bandwidth
    args%taper_count = taper_count
    args%weighting = weighting
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%uncertainty_std_dev = RM_BUFFER_REAL(c_loc(uncertainty_std_dev), size(uncertainty_std_dev, kind=c_size_t), c_loc(stage_uncertainty_std_dev))
    args%bias = RM_BUFFER_REAL(c_loc(bias), size(bias, kind=c_size_t), c_loc(stage_bias))
    args%degrees_of_freedom = RM_BUFFER_REAL(c_loc(degrees_of_freedom), size(degrees_of_freedom, kind=c_size_t), c_loc(stage_degrees_of_freedom))
    args%scratch = RM_DOUBLE_BUFFER(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_multitaper_u(args, detail)
  end function multitaper_u
  ! Call rm_spectralest_lomb_scargle. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_lomb_scargle. See README.md for inputs.
  function lomb_scargle_values(t, y, std_dev, frequencies, terms, fit_mean, power, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: frequencies(:)
    integer(c_size_t), intent(in) :: terms
    integer(c_int32_t), intent(in) :: fit_mean
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_lombscargleargs) :: args
    real(RM_REAL_KIND), target :: stage_power(size(power))
    args%t = rm_view_f64(c_loc(t), size(t, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%frequencies = rm_view_f64(c_loc(frequencies), size(frequencies, kind=c_size_t))
    args%terms = terms
    args%fit_mean = fit_mean
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    status = rm_spectralest_lomb_scargle(args, detail)
  end function lomb_scargle_values
  ! Call rm_spectralest_fast_scratch_len. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_fast_scratch_len. See README.md for inputs.
  function fast_scratch_len(count, terms, fit_mean, result, detail) result(status)
    integer(c_size_t), intent(in) :: count
    integer(c_size_t), intent(in) :: terms
    integer(c_int32_t), intent(in) :: fit_mean
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_fastscratchlenargs) :: args
    integer(c_size_t), target :: stage_result(size(result))
    args%count = count
    args%terms = terms
    args%fit_mean = fit_mean
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_fast_scratch_len(args, detail)
  end function fast_scratch_len
  ! Call rm_spectralest_lomb_scargle_fast. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_lomb_scargle_fast. See README.md for inputs.
  function lomb_scargle_fast(t, y, std_dev, frequencies, terms, fit_mean, power, scratch, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: frequencies(:)
    integer(c_size_t), intent(in) :: terms
    integer(c_int32_t), intent(in) :: fit_mean
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(c_double), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_lombscarglefastargs) :: args
    real(RM_REAL_KIND), target :: unit_weight(1)
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(c_double), target :: stage_scratch(size(scratch))
    args%t = rm_view_f64(c_loc(t), size(t, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    unit_weight = 1
    args%std_dev%data = c_loc(unit_weight)
    args%std_dev%len = 1
    if (present(std_dev)) then
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    end if
    args%frequencies = rm_view_f64(c_loc(frequencies), size(frequencies, kind=c_size_t))
    args%terms = terms
    args%fit_mean = fit_mean
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%scratch = RM_DOUBLE_BUFFER(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_lomb_scargle_fast(args, detail)
  end function lomb_scargle_fast
  ! Call rm_spectralest_lomb_scargle_u. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_lomb_scargle_u. See README.md for inputs.
  function lomb_scargle_u(t, y, std_dev, frequencies, terms, fit_mean, power, uncertainty_std_dev, &
    bias, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: frequencies(:)
    integer(c_size_t), intent(in) :: terms
    integer(c_int32_t), intent(in) :: fit_mean
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: uncertainty_std_dev(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: bias(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_lombscargleuargs) :: args
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(RM_REAL_KIND), target :: stage_uncertainty_std_dev(size(uncertainty_std_dev))
    real(RM_REAL_KIND), target :: stage_bias(size(bias))
    args%t = rm_view_f64(c_loc(t), size(t, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%frequencies = rm_view_f64(c_loc(frequencies), size(frequencies, kind=c_size_t))
    args%terms = terms
    args%fit_mean = fit_mean
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%uncertainty_std_dev = RM_BUFFER_REAL(c_loc(uncertainty_std_dev), size(uncertainty_std_dev, kind=c_size_t), c_loc(stage_uncertainty_std_dev))
    args%bias = RM_BUFFER_REAL(c_loc(bias), size(bias, kind=c_size_t), c_loc(stage_bias))
    status = rm_spectralest_lomb_scargle_u(args, detail)
  end function lomb_scargle_u
  ! Call rm_spectralest_false_alarm_probability. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_false_alarm_probability. See README.md for inputs.
  function false_alarm_probability(power, samples, terms, fit_mean, result, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: power
    integer(c_size_t), intent(in) :: samples
    integer(c_size_t), intent(in) :: terms
    integer(c_int32_t), intent(in) :: fit_mean
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_falsealarmprobabilityargs) :: args
    real(RM_REAL_KIND), target :: stage_result(size(result))
    args%power = power
    args%samples = samples
    args%terms = terms
    args%fit_mean = fit_mean
    args%result = RM_BUFFER_REAL(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_false_alarm_probability(args, detail)
  end function false_alarm_probability
  ! Call rm_spectralest_tone_frequency. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_tone_frequency. See README.md for inputs.
  function tone_frequency_values(x, work, result, detail) result(status)
    type(rm_complex_f64), contiguous, target, intent(in) :: x(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: work(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_tonefrequencyargs) :: args
    type(rm_complex_f64), target :: stage_work(size(work))
    real(RM_REAL_KIND), target :: stage_result(size(result))
    args%x = rm_view_complex_f64(c_loc(x), size(x, kind=c_size_t))
    args%work = rm_buffer_complex_f64(c_loc(work), size(work, kind=c_size_t), c_loc(stage_work))
    args%result = RM_BUFFER_REAL(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_tone_frequency(args, detail)
  end function tone_frequency_values
  ! Call rm_spectralest_tone_frequency_u. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_tone_frequency_u. See README.md for inputs.
  function tone_frequency_u(x, std_dev, work, result, detail) result(status)
    type(rm_complex_f64), contiguous, target, intent(in) :: x(:)
    type(rm_complex_f64), contiguous, target, intent(in) :: std_dev(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: work(:)
    type(rm_toneresult_f64), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_tonefrequencyuargs) :: args
    type(rm_complex_f64), target :: stage_work(size(work))
    type(rm_toneresult_f64), target :: stage_result(size(result))
    args%x = rm_view_complex_f64(c_loc(x), size(x, kind=c_size_t))
    args%std_dev = rm_view_complex_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%work = rm_buffer_complex_f64(c_loc(work), size(work, kind=c_size_t), c_loc(stage_work))
    args%result = rm_buffer_toneresult_f64(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_tone_frequency_u(args, detail)
  end function tone_frequency_u
  ! Call rm_spectralest_naff. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_naff. See README.md for inputs.
  function naff(x, count, out, work, detail) result(status)
    type(rm_complex_f64), contiguous, target, intent(in) :: x(:)
    integer(c_size_t), intent(in) :: count
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: work(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_naffargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    type(rm_complex_f64), target :: stage_work(size(work))
    args%x = rm_view_complex_f64(c_loc(x), size(x, kind=c_size_t))
    args%count = count
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%work = rm_buffer_complex_f64(c_loc(work), size(work, kind=c_size_t), c_loc(stage_work))
    status = rm_spectralest_naff(args, detail)
  end function naff
  ! Call rm_spectralest_welch_new. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_welch_new. See README.md for inputs.
  function welch_new(rate, overlap, detrend, scaling, window, x, archive, used, result, power, &
    scratch, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: rate
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: archive(:)
    integer(c_size_t), contiguous, target, intent(inout) :: used(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_welchstreamargs) :: args
    real(RM_REAL_KIND), target :: stage_archive(size(archive))
    integer(c_size_t), target :: stage_used(size(used))
    integer(c_size_t), target :: stage_result(size(result))
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    args%rate = rate
    args%overlap = overlap
    args%detrend = detrend
    args%scaling = scaling
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%archive = RM_BUFFER_REAL(c_loc(archive), size(archive, kind=c_size_t), c_loc(stage_archive))
    args%used = rm_buffer_usize(c_loc(used), size(used, kind=c_size_t), c_loc(stage_used))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_welch_new(args, detail)
  end function welch_new
  ! Call rm_spectralest_welch_push. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_welch_push. See README.md for inputs.
  function welch_push(rate, overlap, detrend, scaling, window, x, archive, used, result, power, &
    scratch, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: rate
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: archive(:)
    integer(c_size_t), contiguous, target, intent(inout) :: used(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_welchstreamargs) :: args
    real(RM_REAL_KIND), target :: stage_archive(size(archive))
    integer(c_size_t), target :: stage_used(size(used))
    integer(c_size_t), target :: stage_result(size(result))
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    args%rate = rate
    args%overlap = overlap
    args%detrend = detrend
    args%scaling = scaling
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%archive = RM_BUFFER_REAL(c_loc(archive), size(archive, kind=c_size_t), c_loc(stage_archive))
    args%used = rm_buffer_usize(c_loc(used), size(used, kind=c_size_t), c_loc(stage_used))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_welch_push(args, detail)
  end function welch_push
  ! Call rm_spectralest_welch_finish. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_welch_finish. See README.md for inputs.
  function welch_finish(rate, overlap, detrend, scaling, window, x, archive, used, result, power, &
    scratch, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: rate
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: archive(:)
    integer(c_size_t), contiguous, target, intent(inout) :: used(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_welchstreamargs) :: args
    real(RM_REAL_KIND), target :: stage_archive(size(archive))
    integer(c_size_t), target :: stage_used(size(used))
    integer(c_size_t), target :: stage_result(size(result))
    real(RM_REAL_KIND), target :: stage_power(size(power))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    args%rate = rate
    args%overlap = overlap
    args%detrend = detrend
    args%scaling = scaling
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%archive = RM_BUFFER_REAL(c_loc(archive), size(archive, kind=c_size_t), c_loc(stage_archive))
    args%used = rm_buffer_usize(c_loc(used), size(used, kind=c_size_t), c_loc(stage_used))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    args%power = RM_BUFFER_REAL(c_loc(power), size(power, kind=c_size_t), c_loc(stage_power))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_welch_finish(args, detail)
  end function welch_finish
  ! Call rm_spectralest_periodogram. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_periodogram. See README.md for inputs.
  function periodogram(x, rate, window, detrend, scaling, out, scratch, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_periodogramargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%rate = rate
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%detrend = detrend
    args%scaling = scaling
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    status = rm_spectralest_periodogram(args, detail)
  end function periodogram
  ! Call rm_spectralest_cross_spectrum. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_cross_spectrum. See README.md for inputs.
  function cross_spectrum(x, y, rate, window, overlap, detrend, scaling, out, scratch, result, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    type(rm_complex_f64), contiguous, target, intent(inout) :: out(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_crossargs) :: args
    type(rm_complex_f64), target :: stage_out(size(out))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    integer(c_size_t), target :: stage_result(size(result))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%rate = rate
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%overlap = overlap
    args%detrend = detrend
    args%scaling = scaling
    args%out = rm_buffer_complex_f64(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_cross_spectrum(args, detail)
  end function cross_spectrum
  ! Call rm_spectralest_transfer_h1. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_transfer_h1. See README.md for inputs.
  function transfer_h1(x, y, rate, window, overlap, detrend, scaling, out, scratch, result, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    type(rm_complex_f64), contiguous, target, intent(inout) :: out(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_crossargs) :: args
    type(rm_complex_f64), target :: stage_out(size(out))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    integer(c_size_t), target :: stage_result(size(result))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%rate = rate
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%overlap = overlap
    args%detrend = detrend
    args%scaling = scaling
    args%out = rm_buffer_complex_f64(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_transfer_h1(args, detail)
  end function transfer_h1
  ! Call rm_spectralest_transfer_h2. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_transfer_h2. See README.md for inputs.
  function transfer_h2(x, y, rate, window, overlap, detrend, scaling, out, scratch, result, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    type(rm_complex_f64), contiguous, target, intent(inout) :: out(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_crossargs) :: args
    type(rm_complex_f64), target :: stage_out(size(out))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    integer(c_size_t), target :: stage_result(size(result))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%rate = rate
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%overlap = overlap
    args%detrend = detrend
    args%scaling = scaling
    args%out = rm_buffer_complex_f64(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_transfer_h2(args, detail)
  end function transfer_h2
  ! Call rm_spectralest_coherence. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_coherence. See README.md for inputs.
  function coherence(x, y, rate, window, overlap, detrend, scaling, out, scratch, result, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_coherenceargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    real(RM_REAL_KIND), target :: stage_scratch(size(scratch))
    integer(c_size_t), target :: stage_result(size(result))
    args%x = rm_view_f64(c_loc(x), size(x, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%rate = rate
    args%window = rm_view_f64(c_loc(window), size(window, kind=c_size_t))
    args%overlap = overlap
    args%detrend = detrend
    args%scaling = scaling
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    args%scratch = RM_BUFFER_REAL(c_loc(scratch), size(scratch, kind=c_size_t), c_loc(stage_scratch))
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_coherence(args, detail)
  end function coherence
  ! Call rm_spectralest_cross_spectrum_scratch_len. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_cross_spectrum_scratch_len. See README.md for inputs.
  function cross_spectrum_scratch_len(n, result, detail) result(status)
    integer(c_size_t), intent(in) :: n
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_crossscratchlenargs) :: args
    integer(c_size_t), target :: stage_result(size(result))
    args%n = n
    args%result = rm_buffer_usize(c_loc(result), size(result, kind=c_size_t), c_loc(stage_result))
    status = rm_spectralest_cross_spectrum_scratch_len(args, detail)
  end function cross_spectrum_scratch_len
  ! Call rm_spectralest_excess_variance. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_excess_variance. See README.md for inputs.
  function excess_variance(y, std_dev, out, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_excessvarianceargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_excess_variance(args, detail)
  end function excess_variance
  ! Call rm_spectralest_structure_function. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_structure_function. See README.md for inputs.
  function structure_function(t, y, std_dev, lag_edges, estimator, squared, pairs, work, &
    detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: lag_edges(:)
    integer(c_int32_t), intent(in) :: estimator
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: squared(:)
    integer(c_int64_t), contiguous, target, intent(inout) :: pairs(:)
    real(c_double), contiguous, target, intent(inout) :: work(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_structurefunctionargs) :: args
    real(RM_REAL_KIND), target :: stage_squared(size(squared))
    integer(c_int64_t), target :: stage_pairs(size(pairs))
    real(c_double), target :: stage_work(size(work))
    args%t = rm_view_f64(c_loc(t), size(t, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%lag_edges = rm_view_f64(c_loc(lag_edges), size(lag_edges, kind=c_size_t))
    args%estimator = estimator
    args%squared = RM_BUFFER_REAL(c_loc(squared), size(squared, kind=c_size_t), c_loc(stage_squared))
    args%pairs = rm_buffer_u64(c_loc(pairs), size(pairs, kind=c_size_t), c_loc(stage_pairs))
    args%work = RM_DOUBLE_BUFFER(c_loc(work), size(work, kind=c_size_t), c_loc(stage_work))
    status = rm_spectralest_structure_function(args, detail)
  end function structure_function
  ! Call rm_spectralest_interpolated_cross_correlation. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_interpolated_cross_correlation. See README.md for inputs.
  function interpolated_cross_correlation(t_a, a, t_b, b, lags, mode, min_pairs, correlation, &
    pairs, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t_a(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: a(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t_b(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: b(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: lags(:)
    integer(c_int32_t), intent(in) :: mode
    integer(c_size_t), intent(in) :: min_pairs
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: correlation(:)
    integer(c_size_t), contiguous, target, intent(inout) :: pairs(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_interpolatedcorrelationargs) :: args
    real(RM_REAL_KIND), target :: stage_correlation(size(correlation))
    integer(c_size_t), target :: stage_pairs(size(pairs))
    args%t_a = rm_view_f64(c_loc(t_a), size(t_a, kind=c_size_t))
    args%a = rm_view_f64(c_loc(a), size(a, kind=c_size_t))
    args%t_b = rm_view_f64(c_loc(t_b), size(t_b, kind=c_size_t))
    args%b = rm_view_f64(c_loc(b), size(b, kind=c_size_t))
    args%lags = rm_view_f64(c_loc(lags), size(lags, kind=c_size_t))
    args%mode = mode
    args%min_pairs = min_pairs
    args%correlation = RM_BUFFER_REAL(c_loc(correlation), size(correlation, kind=c_size_t), c_loc(stage_correlation))
    args%pairs = rm_buffer_usize(c_loc(pairs), size(pairs, kind=c_size_t), c_loc(stage_pairs))
    status = rm_spectralest_interpolated_cross_correlation(args, detail)
  end function interpolated_cross_correlation
  ! Call rm_spectralest_discrete_correlation. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_discrete_correlation. See README.md for inputs.
  function discrete_correlation(t_a, a, std_dev_a, t_b, b, std_dev_b, lag_edges, correlation, &
    std_err, pairs, work, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t_a(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: a(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev_a(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t_b(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: b(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev_b(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: lag_edges(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: correlation(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: std_err(:)
    integer(c_int64_t), contiguous, target, intent(inout) :: pairs(:)
    real(c_double), contiguous, target, intent(inout) :: work(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_discretecorrelationargs) :: args
    real(RM_REAL_KIND), target :: stage_correlation(size(correlation))
    real(RM_REAL_KIND), target :: stage_std_err(size(std_err))
    integer(c_int64_t), target :: stage_pairs(size(pairs))
    real(c_double), target :: stage_work(size(work))
    args%t_a = rm_view_f64(c_loc(t_a), size(t_a, kind=c_size_t))
    args%a = rm_view_f64(c_loc(a), size(a, kind=c_size_t))
    args%std_dev_a = rm_view_f64(c_loc(std_dev_a), size(std_dev_a, kind=c_size_t))
    args%t_b = rm_view_f64(c_loc(t_b), size(t_b, kind=c_size_t))
    args%b = rm_view_f64(c_loc(b), size(b, kind=c_size_t))
    args%std_dev_b = rm_view_f64(c_loc(std_dev_b), size(std_dev_b, kind=c_size_t))
    args%lag_edges = rm_view_f64(c_loc(lag_edges), size(lag_edges, kind=c_size_t))
    args%correlation = RM_BUFFER_REAL(c_loc(correlation), size(correlation, kind=c_size_t), c_loc(stage_correlation))
    args%std_err = RM_BUFFER_REAL(c_loc(std_err), size(std_err, kind=c_size_t), c_loc(stage_std_err))
    args%pairs = rm_buffer_u64(c_loc(pairs), size(pairs, kind=c_size_t), c_loc(stage_pairs))
    args%work = RM_DOUBLE_BUFFER(c_loc(work), size(work, kind=c_size_t), c_loc(stage_work))
    status = rm_spectralest_discrete_correlation(args, detail)
  end function discrete_correlation
  ! Call rm_spectralest_correlation_interval. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_correlation_interval. See README.md for inputs.
  function correlation_interval(r, pairs, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: r
    integer(c_size_t), intent(in) :: pairs
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_correlationintervalargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%r = r
    args%pairs = pairs
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_correlation_interval(args, detail)
  end function correlation_interval
  ! Call rm_spectralest_drw_covariance. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_covariance. See README.md for inputs.
  function drw_covariance(x, std_dev, tau, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: x
    real(RM_REAL_KIND), intent(in) :: std_dev
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwmodelargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%x = x
    args%std_dev = std_dev
    args%tau = tau
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_covariance(args, detail)
  end function drw_covariance
  ! Call rm_spectralest_drw_structure_function. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_structure_function. See README.md for inputs.
  function drw_structure_function(x, std_dev, tau, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: x
    real(RM_REAL_KIND), intent(in) :: std_dev
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwmodelargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%x = x
    args%std_dev = std_dev
    args%tau = tau
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_structure_function(args, detail)
  end function drw_structure_function
  ! Call rm_spectralest_drw_power. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_power. See README.md for inputs.
  function drw_power(x, std_dev, tau, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: x
    real(RM_REAL_KIND), intent(in) :: std_dev
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwmodelargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%x = x
    args%std_dev = std_dev
    args%tau = tau
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_power(args, detail)
  end function drw_power
  ! Call rm_spectralest_drw_covariance_u. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_covariance_u. See README.md for inputs.
  function drw_covariance_u(x, std_dev, tau, std_dev_u, tau_u, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: x
    real(RM_REAL_KIND), intent(in) :: std_dev
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), intent(in) :: std_dev_u
    real(RM_REAL_KIND), intent(in) :: tau_u
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwmodeluargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%x = x
    args%std_dev = std_dev
    args%tau = tau
    args%std_dev_u = std_dev_u
    args%tau_u = tau_u
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_covariance_u(args, detail)
  end function drw_covariance_u
  ! Call rm_spectralest_drw_structure_function_u. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_structure_function_u. See README.md for inputs.
  function drw_structure_function_u(x, std_dev, tau, std_dev_u, tau_u, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: x
    real(RM_REAL_KIND), intent(in) :: std_dev
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), intent(in) :: std_dev_u
    real(RM_REAL_KIND), intent(in) :: tau_u
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwmodeluargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%x = x
    args%std_dev = std_dev
    args%tau = tau
    args%std_dev_u = std_dev_u
    args%tau_u = tau_u
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_structure_function_u(args, detail)
  end function drw_structure_function_u
  ! Call rm_spectralest_drw_power_u. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_power_u. See README.md for inputs.
  function drw_power_u(x, std_dev, tau, std_dev_u, tau_u, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: x
    real(RM_REAL_KIND), intent(in) :: std_dev
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), intent(in) :: std_dev_u
    real(RM_REAL_KIND), intent(in) :: tau_u
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwmodeluargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%x = x
    args%std_dev = std_dev
    args%tau = tau
    args%std_dev_u = std_dev_u
    args%tau_u = tau_u
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_power_u(args, detail)
  end function drw_power_u
  ! Call rm_spectralest_bending_power_law. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_bending_power_law. See README.md for inputs.
  function bending_power_law(frequency, amplitude, knee_frequency, slope_low, slope_high, out, &
    detail) result(status)
    real(RM_REAL_KIND), intent(in) :: frequency
    real(RM_REAL_KIND), intent(in) :: amplitude
    real(RM_REAL_KIND), intent(in) :: knee_frequency
    real(RM_REAL_KIND), intent(in) :: slope_low
    real(RM_REAL_KIND), intent(in) :: slope_high
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_powerlawargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%frequency = frequency
    args%amplitude = amplitude
    args%knee_frequency = knee_frequency
    args%slope_low = slope_low
    args%slope_high = slope_high
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_bending_power_law(args, detail)
  end function bending_power_law
  ! Call rm_spectralest_broken_power_law. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_broken_power_law. See README.md for inputs.
  function broken_power_law(frequency, amplitude, knee_frequency, slope_low, slope_high, out, &
    detail) result(status)
    real(RM_REAL_KIND), intent(in) :: frequency
    real(RM_REAL_KIND), intent(in) :: amplitude
    real(RM_REAL_KIND), intent(in) :: knee_frequency
    real(RM_REAL_KIND), intent(in) :: slope_low
    real(RM_REAL_KIND), intent(in) :: slope_high
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_powerlawargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%frequency = frequency
    args%amplitude = amplitude
    args%knee_frequency = knee_frequency
    args%slope_low = slope_low
    args%slope_high = slope_high
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_broken_power_law(args, detail)
  end function broken_power_law
  ! Call rm_spectralest_drw_from_driving_amplitude. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_from_driving_amplitude. See README.md for inputs.
  function drw_from_driving_amplitude(amplitude, tau, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: amplitude
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwwalkargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%amplitude = amplitude
    args%tau = tau
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_from_driving_amplitude(args, detail)
  end function drw_from_driving_amplitude
  ! Call rm_spectralest_drw_from_sf_infinity. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_from_sf_infinity. See README.md for inputs.
  function drw_from_sf_infinity(amplitude, tau, out, detail) result(status)
    real(RM_REAL_KIND), intent(in) :: amplitude
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwwalkargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%amplitude = amplitude
    args%tau = tau
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_from_sf_infinity(args, detail)
  end function drw_from_sf_infinity
  ! Call rm_spectralest_drw_log_likelihood. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_log_likelihood. See README.md for inputs.
  function drw_log_likelihood(t, y, std_dev, mean, walk_std_dev, tau, out, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), intent(in) :: mean
    real(RM_REAL_KIND), intent(in) :: walk_std_dev
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwlikelihoodargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%t = rm_view_f64(c_loc(t), size(t, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%mean = mean
    args%walk_std_dev = walk_std_dev
    args%tau = tau
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_log_likelihood(args, detail)
  end function drw_log_likelihood
  ! Call rm_spectralest_drw_fit_mean. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_fit_mean. See README.md for inputs.
  function drw_fit_mean(t, y, std_dev, walk_std_dev, tau, out, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), intent(in) :: walk_std_dev
    real(RM_REAL_KIND), intent(in) :: tau
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwfitmeanargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%t = rm_view_f64(c_loc(t), size(t, kind=c_size_t))
    args%y = rm_view_f64(c_loc(y), size(y, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%walk_std_dev = walk_std_dev
    args%tau = tau
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_fit_mean(args, detail)
  end function drw_fit_mean
  ! Call rm_spectralest_drw_simulate. Return its status and argument detail; never stop.
  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.
  ! Tested example: test/replay.F90, case_drw_simulate. See README.md for inputs.
  function drw_simulate(t, std_dev, mean, walk_std_dev, tau, seed, out, detail) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), intent(in) :: mean
    real(RM_REAL_KIND), intent(in) :: walk_std_dev
    real(RM_REAL_KIND), intent(in) :: tau
    integer(c_int64_t), intent(in) :: seed
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: out(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_drwsimulateargs) :: args
    real(RM_REAL_KIND), target :: stage_out(size(out))
    args%t = rm_view_f64(c_loc(t), size(t, kind=c_size_t))
    args%std_dev = rm_view_f64(c_loc(std_dev), size(std_dev, kind=c_size_t))
    args%mean = mean
    args%walk_std_dev = walk_std_dev
    args%tau = tau
    args%seed = seed
    args%out = RM_BUFFER_REAL(c_loc(out), size(out, kind=c_size_t), c_loc(stage_out))
    status = rm_spectralest_drw_simulate(args, detail)
  end function drw_simulate
  ! welch: optional std_dev selects uncertainty propagation.
  ! Supply each uncertainty output too. Missing outputs return RM_LENGTH.
  ! Tested example: test/replay.F90, case_welch_u.
  function welch(x, rate, window, overlap, detrend, scaling, power, scratch, detail, std_dev, &
    uncertainty_std_dev, bias, degrees_of_freedom) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: overlap
    integer(c_int32_t), intent(in) :: detrend
    integer(c_int32_t), intent(in) :: scaling
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: scratch(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(inout) :: uncertainty_std_dev(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(inout) :: bias(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(inout) :: degrees_of_freedom(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    if (present(std_dev)) then
      if (.not. present(uncertainty_std_dev) .or. &
          .not. present(bias) .or. &
          .not. present(degrees_of_freedom)) then
        status = missing_outputs(detail)
        return
      end if
      status = welch_u(x, std_dev, rate, window, overlap, detrend, scaling, power, &
    uncertainty_std_dev, bias, degrees_of_freedom, scratch, detail)
    else
      status = welch_values(x, rate, window, overlap, detrend, scaling, power, scratch, detail)
    end if
  end function welch
  ! stft: optional std_dev selects uncertainty propagation.
  ! Supply each uncertainty output too. Missing outputs return RM_LENGTH.
  ! Tested example: test/replay.F90, case_stft_u.
  function stft(x, window, hop, out, scratch, result, detail, std_dev, variance) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: window(:)
    integer(c_size_t), intent(in) :: hop
    type(rm_complex_f64), contiguous, target, intent(inout) :: out(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: scratch(:)
    integer(c_size_t), contiguous, target, intent(inout) :: result(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(in) :: std_dev(:)
    type(rm_complexvariance_f64), contiguous, target, optional, intent(inout) :: variance(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    if (present(std_dev)) then
      if (.not. present(variance)) then
        status = missing_outputs(detail)
        return
      end if
      status = stft_u(x, std_dev, window, hop, out, variance, scratch, result, detail)
    else
      status = stft_values(x, window, hop, out, scratch, result, detail)
    end if
  end function stft
  ! analytic_signal: optional std_dev selects uncertainty propagation.
  ! Supply each uncertainty output too. Missing outputs return RM_LENGTH.
  ! Tested example: test/replay.F90, case_analytic_signal_u.
  function analytic_signal(x, out, scratch, detail, std_dev, variance) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: out(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: scratch(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(in) :: std_dev(:)
    type(rm_complexvariance_f64), contiguous, target, optional, intent(inout) :: variance(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    if (present(std_dev)) then
      if (.not. present(variance)) then
        status = missing_outputs(detail)
        return
      end if
      status = analytic_signal_u(x, std_dev, out, variance, scratch, detail)
    else
      status = analytic_signal_values(x, out, scratch, detail)
    end if
  end function analytic_signal
  ! multitaper: optional std_dev selects uncertainty propagation.
  ! Supply each uncertainty output too. Missing outputs return RM_LENGTH.
  ! Tested example: test/replay.F90, case_multitaper_u.
  function multitaper(x, rate, half_bandwidth, taper_count, power, scratch, detail, std_dev, &
    weighting, uncertainty_std_dev, bias, degrees_of_freedom) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: x(:)
    real(RM_REAL_KIND), intent(in) :: rate
    real(RM_REAL_KIND), intent(in) :: half_bandwidth
    integer(c_size_t), intent(in) :: taper_count
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(c_double), contiguous, target, intent(inout) :: scratch(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(in) :: std_dev(:)
    integer(c_int32_t), optional, intent(in) :: weighting
    real(RM_REAL_KIND), contiguous, target, optional, intent(inout) :: uncertainty_std_dev(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(inout) :: bias(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(inout) :: degrees_of_freedom(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    integer(c_int32_t) :: selected_weighting
    if (present(std_dev)) then
      if (.not. present(uncertainty_std_dev) .or. &
          .not. present(bias) .or. &
          .not. present(degrees_of_freedom)) then
        status = missing_outputs(detail)
        return
      end if
      selected_weighting = 0
      if (present(weighting)) selected_weighting = weighting
      status = multitaper_u(x, std_dev, rate, half_bandwidth, taper_count, selected_weighting, &
    power, uncertainty_std_dev, bias, degrees_of_freedom, scratch, detail)
    else
      status = multitaper_values(x, rate, half_bandwidth, taper_count, power, scratch, detail)
    end if
  end function multitaper
  ! lomb_scargle: optional std_dev selects uncertainty propagation.
  ! Supply each uncertainty output too. Missing outputs return RM_LENGTH.
  ! Tested example: test/replay.F90, case_lomb_scargle_u.
  function lomb_scargle(t, y, frequencies, terms, fit_mean, power, detail, std_dev, &
    uncertainty_std_dev, bias) result(status)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: t(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: y(:)
    real(RM_REAL_KIND), contiguous, target, intent(in) :: frequencies(:)
    integer(c_size_t), intent(in) :: terms
    integer(c_int32_t), intent(in) :: fit_mean
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: power(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(inout) :: uncertainty_std_dev(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(inout) :: bias(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    real(RM_REAL_KIND), target :: unit_weight(1)
    if (present(std_dev)) then
      if (.not. present(uncertainty_std_dev) .and. .not. present(bias)) then
        status = lomb_scargle_values(t, y, std_dev, frequencies, terms, fit_mean, power, detail)
        return
      end if
      if (.not. present(uncertainty_std_dev) .or. &
          .not. present(bias)) then
        status = missing_outputs(detail)
        return
      end if
      status = lomb_scargle_u(t, y, std_dev, frequencies, terms, fit_mean, power, &
    uncertainty_std_dev, bias, detail)
    else
      unit_weight = 1
      status = lomb_scargle_values(t, y, unit_weight, frequencies, terms, fit_mean, power, detail)
    end if
  end function lomb_scargle
  ! tone_frequency: optional std_dev selects uncertainty propagation.
  ! Supply each uncertainty output too. Missing outputs return RM_LENGTH.
  ! Tested example: test/replay.F90, case_tone_frequency_u.
  function tone_frequency(x, work, result, detail, std_dev, frequency_std_dev) result(status)
    type(rm_complex_f64), contiguous, target, intent(in) :: x(:)
    type(rm_complex_f64), contiguous, target, intent(inout) :: work(:)
    real(RM_REAL_KIND), contiguous, target, intent(inout) :: result(:)
    type(rm_complex_f64), contiguous, target, optional, intent(in) :: std_dev(:)
    real(RM_REAL_KIND), contiguous, target, optional, intent(inout) :: frequency_std_dev(:)
    type(rm_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(rm_toneresult_f64), target :: tone(size(result))
    if (present(std_dev)) then
      if (.not. present(frequency_std_dev)) then
        status = missing_outputs(detail)
        return
      end if
      if (size(frequency_std_dev) /= size(result)) then
        status = missing_outputs(detail)
        return
      end if
      tone%frequency = 0
      tone%std_dev = 0
      status = tone_frequency_u(x, std_dev, work, tone, detail)
      if (status == RM_OK) then
        result = tone%frequency
        frequency_std_dev = tone%std_dev
      end if
    else
      status = tone_frequency_values(x, work, result, detail)
    end if
  end function tone_frequency
