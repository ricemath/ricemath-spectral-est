  type, bind(C), public :: rm_complex_f64
    real(RM_REAL_KIND) :: re
    real(RM_REAL_KIND) :: im
  end type rm_complex_f64
  type, bind(C), public :: rm_complexvariance_f64
    real(RM_REAL_KIND) :: re
    real(RM_REAL_KIND) :: im
    real(RM_REAL_KIND) :: covariance
  end type rm_complexvariance_f64
  type, bind(C), public :: rm_polar_f64
    real(RM_REAL_KIND) :: amplitude
    real(RM_REAL_KIND) :: amplitude_std_dev
    real(RM_REAL_KIND) :: phase
    real(RM_REAL_KIND) :: phase_std_dev
  end type rm_polar_f64
  type, bind(C), public :: rm_toneresult_f64
    real(RM_REAL_KIND) :: frequency
    real(RM_REAL_KIND) :: std_dev
  end type rm_toneresult_f64
  type, bind(C), public :: rm_view_f64
    type(c_ptr) :: data
    integer(c_size_t) :: len
  end type rm_view_f64
  type, bind(C), public :: RM_BUFFER_REAL
    type(c_ptr) :: data
    integer(c_size_t) :: len
    type(c_ptr) :: staging
  end type RM_BUFFER_REAL
  type, bind(C), public :: rm_view_complex_f64
    type(c_ptr) :: data
    integer(c_size_t) :: len
  end type rm_view_complex_f64
  type, bind(C), public :: rm_buffer_complex_f64
    type(c_ptr) :: data
    integer(c_size_t) :: len
    type(c_ptr) :: staging
  end type rm_buffer_complex_f64
  type, bind(C), public :: rm_view_complexvariance_f64
    type(c_ptr) :: data
    integer(c_size_t) :: len
  end type rm_view_complexvariance_f64
  type, bind(C), public :: rm_buffer_complexvariance_f64
    type(c_ptr) :: data
    integer(c_size_t) :: len
    type(c_ptr) :: staging
  end type rm_buffer_complexvariance_f64
  type, bind(C), public :: rm_view_polar_f64
    type(c_ptr) :: data
    integer(c_size_t) :: len
  end type rm_view_polar_f64
  type, bind(C), public :: rm_buffer_polar_f64
    type(c_ptr) :: data
    integer(c_size_t) :: len
    type(c_ptr) :: staging
  end type rm_buffer_polar_f64
  type, bind(C), public :: rm_view_toneresult_f64
    type(c_ptr) :: data
    integer(c_size_t) :: len
  end type rm_view_toneresult_f64
  type, bind(C), public :: rm_buffer_toneresult_f64
    type(c_ptr) :: data
    integer(c_size_t) :: len
    type(c_ptr) :: staging
  end type rm_buffer_toneresult_f64
  type, bind(C), public :: rm_cosinewindowargs
    integer(c_int32_t) :: window
    integer(c_int32_t) :: symmetry
    type(RM_BUFFER_REAL) :: out
  end type rm_cosinewindowargs
  type, bind(C), public :: rm_polarargs
    type(rm_complex_f64) :: value
    type(rm_complexvariance_f64) :: variance
    type(rm_buffer_polar_f64) :: result
  end type rm_polarargs
  type, bind(C), public :: rm_kaiserargs
    real(RM_REAL_KIND) :: beta
    type(RM_BUFFER_REAL) :: out
  end type rm_kaiserargs
  type, bind(C), public :: rm_coherentgainargs
    type(rm_view_f64) :: window
    type(RM_BUFFER_REAL) :: result
  end type rm_coherentgainargs
  type, bind(C), public :: rm_noisebandwidthargs
    type(rm_view_f64) :: window
    type(RM_BUFFER_REAL) :: result
  end type rm_noisebandwidthargs
  type, bind(C), public :: rm_dpssargs
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: count
    type(RM_BUFFER_REAL) :: out
    type(RM_BUFFER_REAL) :: ratios
    type(RM_DOUBLE_BUFFER) :: work
  end type rm_dpssargs
  type, bind(C), public :: rm_welchargs
    type(rm_view_f64) :: x
    real(RM_REAL_KIND) :: rate
    type(rm_view_f64) :: window
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    type(RM_BUFFER_REAL) :: power
    type(RM_BUFFER_REAL) :: scratch
  end type rm_welchargs
  type, bind(C), public :: rm_welchuargs
    type(rm_view_f64) :: x
    type(rm_view_f64) :: std_dev
    real(RM_REAL_KIND) :: rate
    type(rm_view_f64) :: window
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    type(RM_BUFFER_REAL) :: power
    type(RM_BUFFER_REAL) :: uncertainty_std_dev
    type(RM_BUFFER_REAL) :: bias
    type(RM_BUFFER_REAL) :: degrees_of_freedom
    type(RM_BUFFER_REAL) :: scratch
  end type rm_welchuargs
  type, bind(C), public :: rm_stftargs
    type(rm_view_f64) :: x
    type(rm_view_f64) :: window
    integer(c_size_t) :: hop
    type(rm_buffer_complex_f64) :: out
    type(rm_buffer_complex_f64) :: scratch
    type(rm_buffer_usize) :: result
  end type rm_stftargs
  type, bind(C), public :: rm_istftargs
    type(rm_view_complex_f64) :: x
    type(rm_view_f64) :: window
    integer(c_size_t) :: hop
    type(RM_BUFFER_REAL) :: out
    type(rm_buffer_complex_f64) :: scratch
    type(rm_buffer_usize) :: result
  end type rm_istftargs
  type, bind(C), public :: rm_analyticsignalargs
    type(rm_view_f64) :: x
    type(rm_buffer_complex_f64) :: out
    type(rm_buffer_complex_f64) :: scratch
  end type rm_analyticsignalargs
  type, bind(C), public :: rm_stftuargs
    type(rm_view_f64) :: x
    type(rm_view_f64) :: std_dev
    type(rm_view_f64) :: window
    integer(c_size_t) :: hop
    type(rm_buffer_complex_f64) :: out
    type(rm_buffer_complexvariance_f64) :: variance
    type(rm_buffer_complex_f64) :: scratch
    type(rm_buffer_usize) :: result
  end type rm_stftuargs
  type, bind(C), public :: rm_analyticsignaluargs
    type(rm_view_f64) :: x
    type(rm_view_f64) :: std_dev
    type(rm_buffer_complex_f64) :: out
    type(rm_buffer_complexvariance_f64) :: variance
    type(rm_buffer_complex_f64) :: scratch
  end type rm_analyticsignaluargs
  type, bind(C), public :: rm_multitaperargs
    type(rm_view_f64) :: x
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: taper_count
    type(RM_BUFFER_REAL) :: power
    type(RM_DOUBLE_BUFFER) :: scratch
  end type rm_multitaperargs
  type, bind(C), public :: rm_multitaperadaptiveargs
    type(rm_view_f64) :: x
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: taper_count
    type(RM_BUFFER_REAL) :: power
    type(RM_DOUBLE_BUFFER) :: scratch
  end type rm_multitaperadaptiveargs
  type, bind(C), public :: rm_multitaperftestargs
    type(rm_view_f64) :: x
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: taper_count
    type(RM_BUFFER_REAL) :: f
    type(RM_DOUBLE_BUFFER) :: scratch
  end type rm_multitaperftestargs
  type, bind(C), public :: rm_multitaperuargs
    type(rm_view_f64) :: x
    type(rm_view_f64) :: std_dev
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: taper_count
    integer(c_int32_t) :: weighting
    type(RM_BUFFER_REAL) :: power
    type(RM_BUFFER_REAL) :: uncertainty_std_dev
    type(RM_BUFFER_REAL) :: bias
    type(RM_BUFFER_REAL) :: degrees_of_freedom
    type(RM_DOUBLE_BUFFER) :: scratch
  end type rm_multitaperuargs
  type, bind(C), public :: rm_lombscargleargs
    type(rm_view_f64) :: t
    type(rm_view_f64) :: y
    type(rm_view_f64) :: std_dev
    type(rm_view_f64) :: frequencies
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    type(RM_BUFFER_REAL) :: power
  end type rm_lombscargleargs
  type, bind(C), public :: rm_fastscratchlenargs
    integer(c_size_t) :: count
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    type(rm_buffer_usize) :: result
  end type rm_fastscratchlenargs
  type, bind(C), public :: rm_lombscarglefastargs
    type(rm_view_f64) :: t
    type(rm_view_f64) :: y
    type(rm_view_f64) :: std_dev
    type(rm_view_f64) :: frequencies
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    type(RM_BUFFER_REAL) :: power
    type(RM_DOUBLE_BUFFER) :: scratch
  end type rm_lombscarglefastargs
  type, bind(C), public :: rm_lombscargleuargs
    type(rm_view_f64) :: t
    type(rm_view_f64) :: y
    type(rm_view_f64) :: std_dev
    type(rm_view_f64) :: frequencies
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    type(RM_BUFFER_REAL) :: power
    type(RM_BUFFER_REAL) :: uncertainty_std_dev
    type(RM_BUFFER_REAL) :: bias
  end type rm_lombscargleuargs
  type, bind(C), public :: rm_falsealarmprobabilityargs
    real(RM_REAL_KIND) :: power
    integer(c_size_t) :: samples
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    type(RM_BUFFER_REAL) :: result
  end type rm_falsealarmprobabilityargs
  type, bind(C), public :: rm_tonefrequencyargs
    type(rm_view_complex_f64) :: x
    type(rm_buffer_complex_f64) :: work
    type(RM_BUFFER_REAL) :: result
  end type rm_tonefrequencyargs
  type, bind(C), public :: rm_tonefrequencyuargs
    type(rm_view_complex_f64) :: x
    type(rm_view_complex_f64) :: std_dev
    type(rm_buffer_complex_f64) :: work
    type(rm_buffer_toneresult_f64) :: result
  end type rm_tonefrequencyuargs
  type, bind(C), public :: rm_naffargs
    type(rm_view_complex_f64) :: x
    integer(c_size_t) :: count
    type(RM_BUFFER_REAL) :: out
    type(rm_buffer_complex_f64) :: work
  end type rm_naffargs
  type, bind(C), public :: rm_welchstreamargs
    real(RM_REAL_KIND) :: rate
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    type(rm_view_f64) :: window
    type(rm_view_f64) :: x
    type(RM_BUFFER_REAL) :: archive
    type(rm_buffer_usize) :: used
    type(rm_buffer_usize) :: result
    type(RM_BUFFER_REAL) :: power
    type(RM_BUFFER_REAL) :: scratch
  end type rm_welchstreamargs
  type, bind(C), public :: rm_periodogramargs
    type(rm_view_f64) :: x
    real(RM_REAL_KIND) :: rate
    type(rm_view_f64) :: window
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    type(RM_BUFFER_REAL) :: out
    type(RM_BUFFER_REAL) :: scratch
  end type rm_periodogramargs
  type, bind(C), public :: rm_crossargs
    type(rm_view_f64) :: x
    type(rm_view_f64) :: y
    real(RM_REAL_KIND) :: rate
    type(rm_view_f64) :: window
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    type(rm_buffer_complex_f64) :: out
    type(RM_BUFFER_REAL) :: scratch
    type(rm_buffer_usize) :: result
  end type rm_crossargs
  type, bind(C), public :: rm_coherenceargs
    type(rm_view_f64) :: x
    type(rm_view_f64) :: y
    real(RM_REAL_KIND) :: rate
    type(rm_view_f64) :: window
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    type(RM_BUFFER_REAL) :: out
    type(RM_BUFFER_REAL) :: scratch
    type(rm_buffer_usize) :: result
  end type rm_coherenceargs
  type, bind(C), public :: rm_crossscratchlenargs
    integer(c_size_t) :: n
    type(rm_buffer_usize) :: result
  end type rm_crossscratchlenargs
  interface
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_cosine_window.
    function rm_spectralest_cosine_window(a, detail) bind(C) result(status)
      import
      type(rm_cosinewindowargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_cosine_window
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_polar.
    function rm_spectralest_polar(a, detail) bind(C) result(status)
      import
      type(rm_polarargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_polar
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_kaiser.
    function rm_spectralest_kaiser(a, detail) bind(C) result(status)
      import
      type(rm_kaiserargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_kaiser
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_coherent_gain.
    function rm_spectralest_coherent_gain(a, detail) bind(C) result(status)
      import
      type(rm_coherentgainargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_coherent_gain
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_noise_bandwidth.
    function rm_spectralest_noise_bandwidth(a, detail) bind(C) result(status)
      import
      type(rm_noisebandwidthargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_noise_bandwidth
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_dpss.
    function rm_spectralest_dpss(a, detail) bind(C) result(status)
      import
      type(rm_dpssargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_dpss
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_welch.
    function rm_spectralest_welch(a, detail) bind(C) result(status)
      import
      type(rm_welchargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_welch
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_welch_u.
    function rm_spectralest_welch_u(a, detail) bind(C) result(status)
      import
      type(rm_welchuargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_welch_u
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_stft.
    function rm_spectralest_stft(a, detail) bind(C) result(status)
      import
      type(rm_stftargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_stft
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_istft.
    function rm_spectralest_istft(a, detail) bind(C) result(status)
      import
      type(rm_istftargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_istft
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_analytic_signal.
    function rm_spectralest_analytic_signal(a, detail) bind(C) result(status)
      import
      type(rm_analyticsignalargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_analytic_signal
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_stft_u.
    function rm_spectralest_stft_u(a, detail) bind(C) result(status)
      import
      type(rm_stftuargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_stft_u
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_analytic_signal_u.
    function rm_spectralest_analytic_signal_u(a, detail) bind(C) result(status)
      import
      type(rm_analyticsignaluargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_analytic_signal_u
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_multitaper.
    function rm_spectralest_multitaper(a, detail) bind(C) result(status)
      import
      type(rm_multitaperargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_multitaper
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_multitaper_adaptive.
    function rm_spectralest_multitaper_adaptive(a, detail) bind(C) result(status)
      import
      type(rm_multitaperadaptiveargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_multitaper_adaptive
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_multitaper_f_test.
    function rm_spectralest_multitaper_f_test(a, detail) bind(C) result(status)
      import
      type(rm_multitaperftestargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_multitaper_f_test
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_multitaper_u.
    function rm_spectralest_multitaper_u(a, detail) bind(C) result(status)
      import
      type(rm_multitaperuargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_multitaper_u
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_lomb_scargle.
    function rm_spectralest_lomb_scargle(a, detail) bind(C) result(status)
      import
      type(rm_lombscargleargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_lomb_scargle
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_fast_scratch_len.
    function rm_spectralest_fast_scratch_len(a, detail) bind(C) result(status)
      import
      type(rm_fastscratchlenargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_fast_scratch_len
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_lomb_scargle_fast.
    function rm_spectralest_lomb_scargle_fast(a, detail) bind(C) result(status)
      import
      type(rm_lombscarglefastargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_lomb_scargle_fast
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_lomb_scargle_u.
    function rm_spectralest_lomb_scargle_u(a, detail) bind(C) result(status)
      import
      type(rm_lombscargleuargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_lomb_scargle_u
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_false_alarm_probability.
    function rm_spectralest_false_alarm_probability(a, detail) bind(C) result(status)
      import
      type(rm_falsealarmprobabilityargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_false_alarm_probability
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_tone_frequency.
    function rm_spectralest_tone_frequency(a, detail) bind(C) result(status)
      import
      type(rm_tonefrequencyargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_tone_frequency
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_tone_frequency_u.
    function rm_spectralest_tone_frequency_u(a, detail) bind(C) result(status)
      import
      type(rm_tonefrequencyuargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_tone_frequency_u
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_naff.
    function rm_spectralest_naff(a, detail) bind(C) result(status)
      import
      type(rm_naffargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_naff
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_welch_new.
    function rm_spectralest_welch_new(a, detail) bind(C) result(status)
      import
      type(rm_welchstreamargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_welch_new
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_welch_push.
    function rm_spectralest_welch_push(a, detail) bind(C) result(status)
      import
      type(rm_welchstreamargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_welch_push
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_welch_finish.
    function rm_spectralest_welch_finish(a, detail) bind(C) result(status)
      import
      type(rm_welchstreamargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_welch_finish
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_periodogram.
    function rm_spectralest_periodogram(a, detail) bind(C) result(status)
      import
      type(rm_periodogramargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_periodogram
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_cross_spectrum.
    function rm_spectralest_cross_spectrum(a, detail) bind(C) result(status)
      import
      type(rm_crossargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_cross_spectrum
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_transfer_h1.
    function rm_spectralest_transfer_h1(a, detail) bind(C) result(status)
      import
      type(rm_crossargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_transfer_h1
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_transfer_h2.
    function rm_spectralest_transfer_h2(a, detail) bind(C) result(status)
      import
      type(rm_crossargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_transfer_h2
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_coherence.
    function rm_spectralest_coherence(a, detail) bind(C) result(status)
      import
      type(rm_coherenceargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_coherence
    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.
    ! Errors return status and detail. The process continues.
    ! Tested by test/replay.F90, case_cross_spectrum_scratch_len.
    function rm_spectralest_cross_spectrum_scratch_len(a, detail) bind(C) result(status)
      import
      type(rm_crossscratchlenargs), value :: a
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_spectralest_cross_spectrum_scratch_len
  end interface
  public :: rm_spectralest_cosine_window, cosine_window
  public :: rm_spectralest_polar, polar
  public :: rm_spectralest_kaiser, kaiser
  public :: rm_spectralest_coherent_gain, coherent_gain
  public :: rm_spectralest_noise_bandwidth, noise_bandwidth
  public :: rm_spectralest_dpss, dpss
  public :: rm_spectralest_welch, welch
  public :: rm_spectralest_welch_u, welch_u
  public :: rm_spectralest_stft, stft
  public :: rm_spectralest_istft, istft
  public :: rm_spectralest_analytic_signal, analytic_signal
  public :: rm_spectralest_stft_u, stft_u
  public :: rm_spectralest_analytic_signal_u, analytic_signal_u
  public :: rm_spectralest_multitaper, multitaper
  public :: rm_spectralest_multitaper_adaptive, multitaper_adaptive
  public :: rm_spectralest_multitaper_f_test, multitaper_f_test
  public :: rm_spectralest_multitaper_u, multitaper_u
  public :: rm_spectralest_lomb_scargle, lomb_scargle
  public :: rm_spectralest_fast_scratch_len, fast_scratch_len
  public :: rm_spectralest_lomb_scargle_fast, lomb_scargle_fast
  public :: rm_spectralest_lomb_scargle_u, lomb_scargle_u
  public :: rm_spectralest_false_alarm_probability, false_alarm_probability
  public :: rm_spectralest_tone_frequency, tone_frequency
  public :: rm_spectralest_tone_frequency_u, tone_frequency_u
  public :: rm_spectralest_naff, naff
  public :: rm_spectralest_welch_new, welch_new
  public :: rm_spectralest_welch_push, welch_push
  public :: rm_spectralest_welch_finish, welch_finish
  public :: rm_spectralest_periodogram, periodogram
  public :: rm_spectralest_cross_spectrum, cross_spectrum
  public :: rm_spectralest_transfer_h1, transfer_h1
  public :: rm_spectralest_transfer_h2, transfer_h2
  public :: rm_spectralest_coherence, coherence
  public :: rm_spectralest_cross_spectrum_scratch_len, cross_spectrum_scratch_len
