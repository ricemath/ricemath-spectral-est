  subroutine case_cosine_window()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    integer(c_int32_t) :: window
    integer(c_int32_t) :: symmetry
    real(RM_REAL_KIND), target :: out(8)
    window = 1
    symmetry = 1
    out = 0
    status = cosine_window(window=window, symmetry=symmetry, out=out, detail=detail)
    call check_status(status, detail, 'cosine_window'//RM_SUFFIX)
    call compare('cosine_window'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,8)])
  end subroutine case_cosine_window
  subroutine case_polar()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    type(rm_complex_f64) :: value
    type(rm_complexvariance_f64) :: variance
    type(rm_polar_f64), target :: result(1)
    value%re = real(3.0_c_double,RM_REAL_KIND)
    value%im = real(4.0_c_double,RM_REAL_KIND)
    variance%re = real(0.25_c_double,RM_REAL_KIND)
    variance%im = real(0.25_c_double,RM_REAL_KIND)
    variance%covariance = real(0.0_c_double,RM_REAL_KIND)
    result%amplitude = 0
    result%amplitude_std_dev = 0
    result%phase = 0
    result%phase_std_dev = 0
    status = polar(value=value, variance=variance, result=result, detail=detail)
    call check_status(status, detail, 'polar'//RM_SUFFIX)
    call compare('polar'//RM_SUFFIX, 'result', [(real(result(i)%amplitude,c_double), real(result(i)%amplitude_std_dev,c_double), real(result(i)%phase,c_double), real(result(i)%phase_std_dev,c_double), i=1,1)])
  end subroutine case_polar
  subroutine case_kaiser()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: beta
    real(RM_REAL_KIND), target :: out(8)
    beta = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = kaiser(beta=beta, out=out, detail=detail)
    call check_status(status, detail, 'kaiser'//RM_SUFFIX)
    call compare('kaiser'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,8)])
  end subroutine case_kaiser
  subroutine case_coherent_gain()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: window(8)
    real(RM_REAL_KIND), target :: result(1)
    window = real(1.0_c_double,RM_REAL_KIND)
    result = 0
    status = coherent_gain(window=window, result=result, detail=detail)
    call check_status(status, detail, 'coherent_gain'//RM_SUFFIX)
    call compare('coherent_gain'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_coherent_gain
  subroutine case_noise_bandwidth()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: window(8)
    real(RM_REAL_KIND), target :: result(1)
    window = real(1.0_c_double,RM_REAL_KIND)
    result = 0
    status = noise_bandwidth(window=window, result=result, detail=detail)
    call check_status(status, detail, 'noise_bandwidth'//RM_SUFFIX)
    call compare('noise_bandwidth'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_noise_bandwidth
  subroutine case_dpss()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: count
    real(RM_REAL_KIND), target :: out(32)
    real(RM_REAL_KIND), target :: ratios(2)
    real(c_double), target :: work(8192)
    half_bandwidth = real(2.5_c_double,RM_REAL_KIND)
    count = 2
    out = 0
    ratios = 0
    work = 0
    status = dpss(half_bandwidth=half_bandwidth, count=count, out=out, ratios=ratios, work=work, &
    detail=detail)
    call check_status(status, detail, 'dpss'//RM_SUFFIX)
    call compare('dpss'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,32)])
    call compare('dpss'//RM_SUFFIX, 'ratios', [(real(ratios(i),c_double), i=1,2)])
  end subroutine case_dpss
  subroutine case_welch()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND), target :: window(8)
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    real(RM_REAL_KIND), target :: power(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    rate = real(2.0_c_double,RM_REAL_KIND)
    window = real(1.0_c_double,RM_REAL_KIND)
    overlap = 4
    detrend = 1
    scaling = 0
    power = 0
    scratch = 0
    status = welch(x=x, rate=rate, window=window, overlap=overlap, detrend=detrend, &
    scaling=scaling, power=power, scratch=scratch, detail=detail)
    call check_status(status, detail, 'welch'//RM_SUFFIX)
    call compare('welch'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,5)])
  end subroutine case_welch
  subroutine case_welch_u()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND), target :: std_dev(1)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND), target :: window(8)
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    real(RM_REAL_KIND), target :: power(5)
    real(RM_REAL_KIND), target :: uncertainty_std_dev(5)
    real(RM_REAL_KIND), target :: bias(5)
    real(RM_REAL_KIND), target :: degrees_of_freedom(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    rate = real(2.0_c_double,RM_REAL_KIND)
    window = real(1.0_c_double,RM_REAL_KIND)
    overlap = 4
    detrend = 1
    scaling = 0
    power = 0
    uncertainty_std_dev = 0
    bias = 0
    degrees_of_freedom = 0
    scratch = 0
    status = welch_u(x=x, std_dev=std_dev, rate=rate, window=window, overlap=overlap, &
    detrend=detrend, scaling=scaling, power=power, uncertainty_std_dev=uncertainty_std_dev, &
    bias=bias, degrees_of_freedom=degrees_of_freedom, scratch=scratch, detail=detail)
    call check_status(status, detail, 'welch_u'//RM_SUFFIX)
    status = welch(x=x, std_dev=std_dev, rate=rate, window=window, overlap=overlap, &
    detrend=detrend, scaling=scaling, power=power, uncertainty_std_dev=uncertainty_std_dev, &
    bias=bias, degrees_of_freedom=degrees_of_freedom, scratch=scratch, detail=detail)
    call check_status(status, detail, 'welch'//RM_SUFFIX//' optional std_dev')
    call compare('welch_u'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,5)])
    call compare('welch_u'//RM_SUFFIX, 'uncertainty_std_dev', [(real(uncertainty_std_dev(i),c_double), i=1,5)])
    call compare('welch_u'//RM_SUFFIX, 'bias', [(real(bias(i),c_double), i=1,5)])
    call compare('welch_u'//RM_SUFFIX, 'degrees_of_freedom', [(real(degrees_of_freedom(i),c_double), i=1,5)])
  end subroutine case_welch_u
  subroutine case_stft()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND), target :: window(8)
    integer(c_size_t) :: hop
    type(rm_complex_f64), target :: out(25)
    type(rm_complex_f64), target :: scratch(8192)
    integer(c_size_t), target :: result(1)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    window = real(1.0_c_double,RM_REAL_KIND)
    hop = 2
    out%re = 0
    out%im = 0
    scratch%re = 0
    scratch%im = 0
    result = 0
    status = stft(x=x, window=window, hop=hop, out=out, scratch=scratch, result=result, &
    detail=detail)
    call check_status(status, detail, 'stft'//RM_SUFFIX)
    call compare('stft'//RM_SUFFIX, 'out', [(real(out(i)%re,c_double), real(out(i)%im,c_double), i=1,25)])
    call compare('stft'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_stft
  subroutine case_istft()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    type(rm_complex_f64), target :: x(5)
    real(RM_REAL_KIND), target :: window(8)
    integer(c_size_t) :: hop
    real(RM_REAL_KIND), target :: out(8)
    type(rm_complex_f64), target :: scratch(8192)
    integer(c_size_t), target :: result(1)
    do i=1, size(x)
      x(i)%re = real(merge(8.0_c_double, 0.0_c_double, i == 1),RM_REAL_KIND)
      x(i)%im = real(0.0_c_double,RM_REAL_KIND)
    end do
    window = real(1.0_c_double,RM_REAL_KIND)
    hop = 2
    out = 0
    scratch%re = 0
    scratch%im = 0
    result = 0
    status = istft(x=x, window=window, hop=hop, out=out, scratch=scratch, result=result, &
    detail=detail)
    call check_status(status, detail, 'istft'//RM_SUFFIX)
    call compare('istft'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,8)])
    call compare('istft'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_istft
  subroutine case_analytic_signal()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    type(rm_complex_f64), target :: out(16)
    type(rm_complex_f64), target :: scratch(8192)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    out%re = 0
    out%im = 0
    scratch%re = 0
    scratch%im = 0
    status = analytic_signal(x=x, out=out, scratch=scratch, detail=detail)
    call check_status(status, detail, 'analytic_signal'//RM_SUFFIX)
    call compare('analytic_signal'//RM_SUFFIX, 'out', [(real(out(i)%re,c_double), real(out(i)%im,c_double), i=1,16)])
  end subroutine case_analytic_signal
  subroutine case_stft_u()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND), target :: std_dev(1)
    real(RM_REAL_KIND), target :: window(8)
    integer(c_size_t) :: hop
    type(rm_complex_f64), target :: out(25)
    type(rm_complexvariance_f64), target :: variance(25)
    type(rm_complex_f64), target :: scratch(8192)
    integer(c_size_t), target :: result(1)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    window = real(1.0_c_double,RM_REAL_KIND)
    hop = 2
    out%re = 0
    out%im = 0
    variance%re = 0
    variance%im = 0
    variance%covariance = 0
    scratch%re = 0
    scratch%im = 0
    result = 0
    status = stft_u(x=x, std_dev=std_dev, window=window, hop=hop, out=out, variance=variance, &
    scratch=scratch, result=result, detail=detail)
    call check_status(status, detail, 'stft_u'//RM_SUFFIX)
    status = stft(x=x, std_dev=std_dev, window=window, hop=hop, out=out, variance=variance, &
    scratch=scratch, result=result, detail=detail)
    call check_status(status, detail, 'stft'//RM_SUFFIX//' optional std_dev')
    call compare('stft_u'//RM_SUFFIX, 'out', [(real(out(i)%re,c_double), real(out(i)%im,c_double), i=1,25)])
    call compare('stft_u'//RM_SUFFIX, 'variance', [(real(variance(i)%re,c_double), real(variance(i)%im,c_double), real(variance(i)%covariance,c_double), i=1,25)])
    call compare('stft_u'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_stft_u
  subroutine case_analytic_signal_u()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND), target :: std_dev(1)
    type(rm_complex_f64), target :: out(16)
    type(rm_complexvariance_f64), target :: variance(16)
    type(rm_complex_f64), target :: scratch(8192)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    out%re = 0
    out%im = 0
    variance%re = 0
    variance%im = 0
    variance%covariance = 0
    scratch%re = 0
    scratch%im = 0
    status = analytic_signal_u(x=x, std_dev=std_dev, out=out, variance=variance, scratch=scratch, &
    detail=detail)
    call check_status(status, detail, 'analytic_signal_u'//RM_SUFFIX)
    status = analytic_signal(x=x, std_dev=std_dev, out=out, variance=variance, scratch=scratch, &
    detail=detail)
    call check_status(status, detail, 'analytic_signal'//RM_SUFFIX//' optional std_dev')
    call compare('analytic_signal_u'//RM_SUFFIX, 'out', [(real(out(i)%re,c_double), real(out(i)%im,c_double), i=1,16)])
    call compare('analytic_signal_u'//RM_SUFFIX, 'variance', [(real(variance(i)%re,c_double), real(variance(i)%im,c_double), real(variance(i)%covariance,c_double), i=1,16)])
  end subroutine case_analytic_signal_u
  subroutine case_multitaper()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: taper_count
    real(RM_REAL_KIND), target :: power(9)
    real(c_double), target :: scratch(8192)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    rate = real(2.0_c_double,RM_REAL_KIND)
    half_bandwidth = real(2.5_c_double,RM_REAL_KIND)
    taper_count = 3
    power = 0
    scratch = 0
    status = multitaper(x=x, rate=rate, half_bandwidth=half_bandwidth, taper_count=taper_count, &
    power=power, scratch=scratch, detail=detail)
    call check_status(status, detail, 'multitaper'//RM_SUFFIX)
    call compare('multitaper'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,9)])
  end subroutine case_multitaper
  subroutine case_multitaper_adaptive()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: taper_count
    real(RM_REAL_KIND), target :: power(9)
    real(c_double), target :: scratch(8192)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    rate = real(2.0_c_double,RM_REAL_KIND)
    half_bandwidth = real(2.5_c_double,RM_REAL_KIND)
    taper_count = 3
    power = 0
    scratch = 0
    status = multitaper_adaptive(x=x, rate=rate, half_bandwidth=half_bandwidth, &
    taper_count=taper_count, power=power, scratch=scratch, detail=detail)
    call check_status(status, detail, 'multitaper_adaptive'//RM_SUFFIX)
    call compare('multitaper_adaptive'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,9)])
  end subroutine case_multitaper_adaptive
  subroutine case_multitaper_f_test()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: taper_count
    real(RM_REAL_KIND), target :: f(9)
    real(c_double), target :: scratch(8192)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    rate = real(2.0_c_double,RM_REAL_KIND)
    half_bandwidth = real(2.5_c_double,RM_REAL_KIND)
    taper_count = 3
    f = 0
    scratch = 0
    status = multitaper_f_test(x=x, rate=rate, half_bandwidth=half_bandwidth, &
    taper_count=taper_count, f=f, scratch=scratch, detail=detail)
    call check_status(status, detail, 'multitaper_f_test'//RM_SUFFIX)
    call compare('multitaper_f_test'//RM_SUFFIX, 'f', [(real(f(i),c_double), i=1,9)])
  end subroutine case_multitaper_f_test
  subroutine case_multitaper_u()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND), target :: std_dev(1)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND) :: half_bandwidth
    integer(c_size_t) :: taper_count
    integer(c_int32_t) :: weighting
    real(RM_REAL_KIND), target :: power(9)
    real(RM_REAL_KIND), target :: uncertainty_std_dev(9)
    real(RM_REAL_KIND), target :: bias(9)
    real(RM_REAL_KIND), target :: degrees_of_freedom(9)
    real(c_double), target :: scratch(8192)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    rate = real(2.0_c_double,RM_REAL_KIND)
    half_bandwidth = real(2.5_c_double,RM_REAL_KIND)
    taper_count = 3
    weighting = 1
    power = 0
    uncertainty_std_dev = 0
    bias = 0
    degrees_of_freedom = 0
    scratch = 0
    status = multitaper_u(x=x, std_dev=std_dev, rate=rate, half_bandwidth=half_bandwidth, &
    taper_count=taper_count, weighting=weighting, power=power, &
    uncertainty_std_dev=uncertainty_std_dev, bias=bias, degrees_of_freedom=degrees_of_freedom, &
    scratch=scratch, detail=detail)
    call check_status(status, detail, 'multitaper_u'//RM_SUFFIX)
    status = multitaper(x=x, std_dev=std_dev, rate=rate, half_bandwidth=half_bandwidth, &
    taper_count=taper_count, weighting=weighting, power=power, &
    uncertainty_std_dev=uncertainty_std_dev, bias=bias, degrees_of_freedom=degrees_of_freedom, &
    scratch=scratch, detail=detail)
    call check_status(status, detail, 'multitaper'//RM_SUFFIX//' optional std_dev')
    call compare('multitaper_u'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,9)])
    call compare('multitaper_u'//RM_SUFFIX, 'uncertainty_std_dev', [(real(uncertainty_std_dev(i),c_double), i=1,9)])
    call compare('multitaper_u'//RM_SUFFIX, 'bias', [(real(bias(i),c_double), i=1,9)])
    call compare('multitaper_u'//RM_SUFFIX, 'degrees_of_freedom', [(real(degrees_of_freedom(i),c_double), i=1,9)])
  end subroutine case_multitaper_u
  subroutine case_lomb_scargle()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: t(16)
    real(RM_REAL_KIND), target :: y(16)
    real(RM_REAL_KIND), target :: std_dev(1)
    real(RM_REAL_KIND), target :: frequencies(3)
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    real(RM_REAL_KIND), target :: power(3)
    do i=1, size(t)
      t(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    do i=1, size(frequencies)
      frequencies(i) = real(0.1_c_double + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    terms = 1
    fit_mean = 1
    power = 0
    status = lomb_scargle(t=t, y=y, std_dev=std_dev, frequencies=frequencies, terms=terms, &
    fit_mean=fit_mean, power=power, detail=detail)
    call check_status(status, detail, 'lomb_scargle'//RM_SUFFIX)
    call compare('lomb_scargle'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,3)])
  end subroutine case_lomb_scargle
  subroutine case_fast_scratch_len()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    integer(c_size_t) :: count
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    integer(c_size_t), target :: result(1)
    count = 3
    terms = 1
    fit_mean = 1
    result = 0
    status = fast_scratch_len(count=count, terms=terms, fit_mean=fit_mean, result=result, &
    detail=detail)
    call check_status(status, detail, 'fast_scratch_len'//RM_SUFFIX)
    call compare('fast_scratch_len'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_fast_scratch_len
  subroutine case_lomb_scargle_fast()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: t(16)
    real(RM_REAL_KIND), target :: y(16)
    real(RM_REAL_KIND), target :: std_dev(1)
    real(RM_REAL_KIND), target :: frequencies(3)
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    real(RM_REAL_KIND), target :: power(3)
    real(c_double), target :: scratch(8192)
    do i=1, size(t)
      t(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    do i=1, size(frequencies)
      frequencies(i) = real(0.1_c_double + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    terms = 1
    fit_mean = 1
    power = 0
    scratch = 0
    status = lomb_scargle_fast(t=t, y=y, std_dev=std_dev, frequencies=frequencies, terms=terms, &
    fit_mean=fit_mean, power=power, scratch=scratch, detail=detail)
    call check_status(status, detail, 'lomb_scargle_fast'//RM_SUFFIX)
    call compare('lomb_scargle_fast'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,3)])
  end subroutine case_lomb_scargle_fast
  subroutine case_lomb_scargle_u()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: t(16)
    real(RM_REAL_KIND), target :: y(16)
    real(RM_REAL_KIND), target :: std_dev(1)
    real(RM_REAL_KIND), target :: frequencies(3)
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    real(RM_REAL_KIND), target :: power(3)
    real(RM_REAL_KIND), target :: uncertainty_std_dev(3)
    real(RM_REAL_KIND), target :: bias(3)
    do i=1, size(t)
      t(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    do i=1, size(frequencies)
      frequencies(i) = real(0.1_c_double + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    terms = 1
    fit_mean = 1
    power = 0
    uncertainty_std_dev = 0
    bias = 0
    status = lomb_scargle_u(t=t, y=y, std_dev=std_dev, frequencies=frequencies, terms=terms, &
    fit_mean=fit_mean, power=power, uncertainty_std_dev=uncertainty_std_dev, bias=bias, &
    detail=detail)
    call check_status(status, detail, 'lomb_scargle_u'//RM_SUFFIX)
    status = lomb_scargle(t=t, y=y, std_dev=std_dev, frequencies=frequencies, terms=terms, &
    fit_mean=fit_mean, power=power, uncertainty_std_dev=uncertainty_std_dev, bias=bias, &
    detail=detail)
    call check_status(status, detail, 'lomb_scargle'//RM_SUFFIX//' optional std_dev')
    call compare('lomb_scargle_u'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,3)])
    call compare('lomb_scargle_u'//RM_SUFFIX, 'uncertainty_std_dev', [(real(uncertainty_std_dev(i),c_double), i=1,3)])
    call compare('lomb_scargle_u'//RM_SUFFIX, 'bias', [(real(bias(i),c_double), i=1,3)])
  end subroutine case_lomb_scargle_u
  subroutine case_false_alarm_probability()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: power
    integer(c_size_t) :: samples
    integer(c_size_t) :: terms
    integer(c_int32_t) :: fit_mean
    real(RM_REAL_KIND), target :: result(1)
    power = real(0.5_c_double,RM_REAL_KIND)
    samples = 16
    terms = 1
    fit_mean = 1
    result = 0
    status = false_alarm_probability(power=power, samples=samples, terms=terms, fit_mean=fit_mean, &
    result=result, detail=detail)
    call check_status(status, detail, 'false_alarm_probability'//RM_SUFFIX)
    call compare('false_alarm_probability'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_false_alarm_probability
  subroutine case_tone_frequency()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    type(rm_complex_f64), target :: x(16)
    type(rm_complex_f64), target :: work(8192)
    real(RM_REAL_KIND), target :: result(1)
    do i=1, size(x)
      x(i)%re = real(cos(2*3.141592653589793_c_double*0.2_c_double*real(i-1,c_double)),RM_REAL_KIND)
      x(i)%im = real(sin(2*3.141592653589793_c_double*0.2_c_double*real(i-1,c_double)),RM_REAL_KIND)
    end do
    work%re = 0
    work%im = 0
    result = 0
    status = tone_frequency(x=x, work=work, result=result, detail=detail)
    call check_status(status, detail, 'tone_frequency'//RM_SUFFIX)
    call compare('tone_frequency'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_tone_frequency
  subroutine case_tone_frequency_u()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    type(rm_complex_f64), target :: x(16)
    type(rm_complex_f64), target :: std_dev(1)
    type(rm_complex_f64), target :: work(8192)
    type(rm_toneresult_f64), target :: result(1)
    real(RM_REAL_KIND), target :: plain_tone(1), plain_sd(1)
    do i=1, size(x)
      x(i)%re = real(cos(2*3.141592653589793_c_double*0.2_c_double*real(i-1,c_double)),RM_REAL_KIND)
      x(i)%im = real(sin(2*3.141592653589793_c_double*0.2_c_double*real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(std_dev)
      std_dev(i)%re = real(0.01_c_double,RM_REAL_KIND)
      std_dev(i)%im = real(0.02_c_double,RM_REAL_KIND)
    end do
    work%re = 0
    work%im = 0
    result%frequency = 0
    result%std_dev = 0
    status = tone_frequency_u(x=x, std_dev=std_dev, work=work, result=result, detail=detail)
    call check_status(status, detail, 'tone_frequency_u'//RM_SUFFIX)
    status = tone_frequency(x=x, std_dev=std_dev, work=work, result=plain_tone, detail=detail, &
    frequency_std_dev=plain_sd)
    call check_status(status, detail, 'tone_frequency'//RM_SUFFIX//' optional std_dev')
    result%frequency = plain_tone
    result%std_dev = plain_sd
    call compare('tone_frequency_u'//RM_SUFFIX, 'result', [(real(result(i)%frequency,c_double), real(result(i)%std_dev,c_double), i=1,1)])
  end subroutine case_tone_frequency_u
  subroutine case_naff()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    type(rm_complex_f64), target :: x(16)
    integer(c_size_t) :: count
    real(RM_REAL_KIND), target :: out(1)
    type(rm_complex_f64), target :: work(8192)
    do i=1, size(x)
      x(i)%re = real(cos(2*3.141592653589793_c_double*0.2_c_double*real(i-1,c_double)),RM_REAL_KIND)
      x(i)%im = real(sin(2*3.141592653589793_c_double*0.2_c_double*real(i-1,c_double)),RM_REAL_KIND)
    end do
    count = 1
    out = 0
    work%re = 0
    work%im = 0
    status = naff(x=x, count=count, out=out, work=work, detail=detail)
    call check_status(status, detail, 'naff'//RM_SUFFIX)
    call compare('naff'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,1)])
  end subroutine case_naff
  subroutine case_welch_new()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: rate
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    real(RM_REAL_KIND), target :: window(8)
    real(RM_REAL_KIND), target :: x(0)
    real(RM_REAL_KIND), target :: archive(16)
    integer(c_size_t), target :: used(1)
    integer(c_size_t), target :: result(1)
    real(RM_REAL_KIND), target :: power(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    rate = real(2.0_c_double,RM_REAL_KIND)
    overlap = 4
    detrend = 1
    scaling = 0
    window = real(1.0_c_double,RM_REAL_KIND)
    archive = 0
    used = 0
    result = 0
    power = 0
    scratch = 0
    status = welch_new(rate=rate, overlap=overlap, detrend=detrend, scaling=scaling, window=window, &
    x=x, archive=archive, used=used, result=result, power=power, scratch=scratch, detail=detail)
    call check_status(status, detail, 'welch_new'//RM_SUFFIX)
    call compare('welch_new'//RM_SUFFIX, 'used', [(real(used(i),c_double), i=1,1)])
    call compare('welch_new'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
    call compare('welch_new'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,5)])
  end subroutine case_welch_new
  subroutine case_welch_push()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: rate
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    real(RM_REAL_KIND), target :: window(8)
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND), target :: archive(16)
    integer(c_size_t), target :: used(1)
    integer(c_size_t), target :: result(1)
    real(RM_REAL_KIND), target :: power(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    rate = real(2.0_c_double,RM_REAL_KIND)
    overlap = 4
    detrend = 1
    scaling = 0
    window = real(1.0_c_double,RM_REAL_KIND)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    archive = 0
    used = 0
    result = 0
    power = 0
    scratch = 0
    status = welch_push(rate=rate, overlap=overlap, detrend=detrend, scaling=scaling, &
    window=window, x=x, archive=archive, used=used, result=result, power=power, scratch=scratch, &
    detail=detail)
    call check_status(status, detail, 'welch_push'//RM_SUFFIX)
    call compare('welch_push'//RM_SUFFIX, 'used', [(real(used(i),c_double), i=1,1)])
    call compare('welch_push'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
    call compare('welch_push'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,5)])
  end subroutine case_welch_push
  subroutine case_welch_finish()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: rate
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    real(RM_REAL_KIND), target :: window(8)
    real(RM_REAL_KIND), target :: x(0)
    real(RM_REAL_KIND), target :: archive(16)
    integer(c_size_t), target :: used(1)
    integer(c_size_t), target :: result(1)
    real(RM_REAL_KIND), target :: power(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    real(RM_REAL_KIND), target :: block(16)
    rate = real(2.0_c_double,RM_REAL_KIND)
    overlap = 4
    detrend = 1
    scaling = 0
    window = real(1.0_c_double,RM_REAL_KIND)
    archive = 0
    used = 0
    result = 0
    power = 0
    scratch = 0
    do i=1,16
      block(i) = real(sin(0.7_c_double*real(i-1,c_double)) + &
          0.1_c_double*real(i-1,c_double),kind(block))
    end do
    status = welch_push(rate, overlap, detrend, scaling, window, block, archive, used, result, &
    power, scratch, detail)
    call check_status(status, detail, 'welch_finish'//RM_SUFFIX//' push')
    status = welch_finish(rate=rate, overlap=overlap, detrend=detrend, scaling=scaling, &
    window=window, x=x, archive=archive, used=used, result=result, power=power, scratch=scratch, &
    detail=detail)
    call check_status(status, detail, 'welch_finish'//RM_SUFFIX)
    call compare('welch_finish'//RM_SUFFIX, 'used', [(real(used(i),c_double), i=1,1)])
    call compare('welch_finish'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
    call compare('welch_finish'//RM_SUFFIX, 'power', [(real(power(i),c_double), i=1,5)])
  end subroutine case_welch_finish
  subroutine case_periodogram()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(8)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND), target :: window(8)
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    real(RM_REAL_KIND), target :: out(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    rate = real(2.0_c_double,RM_REAL_KIND)
    window = real(1.0_c_double,RM_REAL_KIND)
    detrend = 1
    scaling = 0
    out = 0
    scratch = 0
    status = periodogram(x=x, rate=rate, window=window, detrend=detrend, scaling=scaling, out=out, &
    scratch=scratch, detail=detail)
    call check_status(status, detail, 'periodogram'//RM_SUFFIX)
    call compare('periodogram'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,5)])
  end subroutine case_periodogram
  subroutine case_cross_spectrum()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(8)
    real(RM_REAL_KIND), target :: y(8)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND), target :: window(8)
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    type(rm_complex_f64), target :: out(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    integer(c_size_t), target :: result(1)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    rate = real(2.0_c_double,RM_REAL_KIND)
    window = real(1.0_c_double,RM_REAL_KIND)
    overlap = 4
    detrend = 1
    scaling = 0
    out%re = 0
    out%im = 0
    scratch = 0
    result = 0
    status = cross_spectrum(x=x, y=y, rate=rate, window=window, overlap=overlap, detrend=detrend, &
    scaling=scaling, out=out, scratch=scratch, result=result, detail=detail)
    call check_status(status, detail, 'cross_spectrum'//RM_SUFFIX)
    call compare('cross_spectrum'//RM_SUFFIX, 'out', [(real(out(i)%re,c_double), real(out(i)%im,c_double), i=1,5)])
    call compare('cross_spectrum'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_cross_spectrum
  subroutine case_transfer_h1()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(8)
    real(RM_REAL_KIND), target :: y(8)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND), target :: window(8)
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    type(rm_complex_f64), target :: out(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    integer(c_size_t), target :: result(1)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    rate = real(2.0_c_double,RM_REAL_KIND)
    window = real(1.0_c_double,RM_REAL_KIND)
    overlap = 4
    detrend = 1
    scaling = 0
    out%re = 0
    out%im = 0
    scratch = 0
    result = 0
    status = transfer_h1(x=x, y=y, rate=rate, window=window, overlap=overlap, detrend=detrend, &
    scaling=scaling, out=out, scratch=scratch, result=result, detail=detail)
    call check_status(status, detail, 'transfer_h1'//RM_SUFFIX)
    call compare('transfer_h1'//RM_SUFFIX, 'out', [(real(out(i)%re,c_double), real(out(i)%im,c_double), i=1,5)])
    call compare('transfer_h1'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_transfer_h1
  subroutine case_transfer_h2()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(8)
    real(RM_REAL_KIND), target :: y(8)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND), target :: window(8)
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    type(rm_complex_f64), target :: out(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    integer(c_size_t), target :: result(1)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    rate = real(2.0_c_double,RM_REAL_KIND)
    window = real(1.0_c_double,RM_REAL_KIND)
    overlap = 4
    detrend = 1
    scaling = 0
    out%re = 0
    out%im = 0
    scratch = 0
    result = 0
    status = transfer_h2(x=x, y=y, rate=rate, window=window, overlap=overlap, detrend=detrend, &
    scaling=scaling, out=out, scratch=scratch, result=result, detail=detail)
    call check_status(status, detail, 'transfer_h2'//RM_SUFFIX)
    call compare('transfer_h2'//RM_SUFFIX, 'out', [(real(out(i)%re,c_double), real(out(i)%im,c_double), i=1,5)])
    call compare('transfer_h2'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_transfer_h2
  subroutine case_coherence()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: x(16)
    real(RM_REAL_KIND), target :: y(16)
    real(RM_REAL_KIND) :: rate
    real(RM_REAL_KIND), target :: window(8)
    integer(c_size_t) :: overlap
    integer(c_int32_t) :: detrend
    integer(c_int32_t) :: scaling
    real(RM_REAL_KIND), target :: out(5)
    real(RM_REAL_KIND), target :: scratch(8192)
    integer(c_size_t), target :: result(1)
    do i=1, size(x)
      x(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    rate = real(2.0_c_double,RM_REAL_KIND)
    window = real(1.0_c_double,RM_REAL_KIND)
    overlap = 4
    detrend = 1
    scaling = 0
    out = 0
    scratch = 0
    result = 0
    status = coherence(x=x, y=y, rate=rate, window=window, overlap=overlap, detrend=detrend, &
    scaling=scaling, out=out, scratch=scratch, result=result, detail=detail)
    call check_status(status, detail, 'coherence'//RM_SUFFIX)
    call compare('coherence'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,5)])
    call compare('coherence'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_coherence
  subroutine case_cross_spectrum_scratch_len()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    integer(c_size_t) :: n
    integer(c_size_t), target :: result(1)
    n = 8
    result = 0
    status = cross_spectrum_scratch_len(n=n, result=result, detail=detail)
    call check_status(status, detail, 'cross_spectrum_scratch_len'//RM_SUFFIX)
    call compare('cross_spectrum_scratch_len'//RM_SUFFIX, 'result', [(real(result(i),c_double), i=1,1)])
  end subroutine case_cross_spectrum_scratch_len
  subroutine case_excess_variance()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: y(16)
    real(RM_REAL_KIND), target :: std_dev(16)
    real(RM_REAL_KIND), target :: out(8)
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    out = 0
    status = excess_variance(y=y, std_dev=std_dev, out=out, detail=detail)
    call check_status(status, detail, 'excess_variance'//RM_SUFFIX)
    call compare('excess_variance'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,8)])
  end subroutine case_excess_variance
  subroutine case_structure_function()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: t(16)
    real(RM_REAL_KIND), target :: y(16)
    real(RM_REAL_KIND), target :: std_dev(16)
    real(RM_REAL_KIND), target :: lag_edges(4)
    integer(c_int32_t) :: estimator
    real(RM_REAL_KIND), target :: squared(3)
    integer(c_int64_t), target :: pairs(3)
    real(c_double), target :: work(9)
    do i=1, size(t)
      t(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    do i=1, size(lag_edges)
      lag_edges(i) = real(2.0_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    estimator = 0
    squared = 0
    pairs = 0
    work = 0
    status = structure_function(t=t, y=y, std_dev=std_dev, lag_edges=lag_edges, &
    estimator=estimator, squared=squared, pairs=pairs, work=work, detail=detail)
    call check_status(status, detail, 'structure_function'//RM_SUFFIX)
    call compare('structure_function'//RM_SUFFIX, 'squared', [(real(squared(i),c_double), i=1,3)])
    call compare('structure_function'//RM_SUFFIX, 'pairs', [(real(pairs(i),c_double), i=1,3)])
  end subroutine case_structure_function
  subroutine case_interpolated_cross_correlation()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: t_a(16)
    real(RM_REAL_KIND), target :: a(16)
    real(RM_REAL_KIND), target :: t_b(16)
    real(RM_REAL_KIND), target :: b(16)
    real(RM_REAL_KIND), target :: lags(3)
    integer(c_int32_t) :: mode
    integer(c_size_t) :: min_pairs
    real(RM_REAL_KIND), target :: correlation(3)
    integer(c_size_t), target :: pairs(3)
    do i=1, size(t_a)
      t_a(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(a)
      a(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    do i=1, size(t_b)
      t_b(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(b)
      b(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    do i=1, size(lags)
      lags(i) = real(0.5_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    mode = 2
    min_pairs = 3
    correlation = 0
    pairs = 0
    status = interpolated_cross_correlation(t_a=t_a, a=a, t_b=t_b, b=b, lags=lags, mode=mode, &
    min_pairs=min_pairs, correlation=correlation, pairs=pairs, detail=detail)
    call check_status(status, detail, 'interpolated_cross_correlation'//RM_SUFFIX)
    call compare('interpolated_cross_correlation'//RM_SUFFIX, 'correlation', [(real(correlation(i),c_double), i=1,3)])
    call compare('interpolated_cross_correlation'//RM_SUFFIX, 'pairs', [(real(pairs(i),c_double), i=1,3)])
  end subroutine case_interpolated_cross_correlation
  subroutine case_discrete_correlation()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: t_a(16)
    real(RM_REAL_KIND), target :: a(16)
    real(RM_REAL_KIND), target :: std_dev_a(16)
    real(RM_REAL_KIND), target :: t_b(16)
    real(RM_REAL_KIND), target :: b(16)
    real(RM_REAL_KIND), target :: std_dev_b(16)
    real(RM_REAL_KIND), target :: lag_edges(4)
    real(RM_REAL_KIND), target :: correlation(3)
    real(RM_REAL_KIND), target :: std_err(3)
    integer(c_int64_t), target :: pairs(3)
    real(c_double), target :: work(6)
    do i=1, size(t_a)
      t_a(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(a)
      a(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev_a = real(0.1_c_double,RM_REAL_KIND)
    do i=1, size(t_b)
      t_b(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(b)
      b(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev_b = real(0.1_c_double,RM_REAL_KIND)
    do i=1, size(lag_edges)
      lag_edges(i) = real(2.0_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    correlation = 0
    std_err = 0
    pairs = 0
    work = 0
    status = discrete_correlation(t_a=t_a, a=a, std_dev_a=std_dev_a, t_b=t_b, b=b, &
    std_dev_b=std_dev_b, lag_edges=lag_edges, correlation=correlation, std_err=std_err, &
    pairs=pairs, work=work, detail=detail)
    call check_status(status, detail, 'discrete_correlation'//RM_SUFFIX)
    call compare('discrete_correlation'//RM_SUFFIX, 'correlation', [(real(correlation(i),c_double), i=1,3)])
    call compare('discrete_correlation'//RM_SUFFIX, 'std_err', [(real(std_err(i),c_double), i=1,3)])
    call compare('discrete_correlation'//RM_SUFFIX, 'pairs', [(real(pairs(i),c_double), i=1,3)])
  end subroutine case_discrete_correlation
  subroutine case_correlation_interval()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: r
    integer(c_size_t) :: pairs
    real(RM_REAL_KIND), target :: out(2)
    r = real(0.5_c_double,RM_REAL_KIND)
    pairs = 10
    out = 0
    status = correlation_interval(r=r, pairs=pairs, out=out, detail=detail)
    call check_status(status, detail, 'correlation_interval'//RM_SUFFIX)
    call compare('correlation_interval'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,2)])
  end subroutine case_correlation_interval
  subroutine case_drw_covariance()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: x
    real(RM_REAL_KIND) :: std_dev
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND), target :: out(1)
    x = real(1.0_c_double,RM_REAL_KIND)
    std_dev = real(1.5_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = drw_covariance(x=x, std_dev=std_dev, tau=tau, out=out, detail=detail)
    call check_status(status, detail, 'drw_covariance'//RM_SUFFIX)
    call compare('drw_covariance'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,1)])
  end subroutine case_drw_covariance
  subroutine case_drw_structure_function()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: x
    real(RM_REAL_KIND) :: std_dev
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND), target :: out(1)
    x = real(1.0_c_double,RM_REAL_KIND)
    std_dev = real(1.5_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = drw_structure_function(x=x, std_dev=std_dev, tau=tau, out=out, detail=detail)
    call check_status(status, detail, 'drw_structure_function'//RM_SUFFIX)
    call compare('drw_structure_function'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,1)])
  end subroutine case_drw_structure_function
  subroutine case_drw_power()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: x
    real(RM_REAL_KIND) :: std_dev
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND), target :: out(1)
    x = real(1.0_c_double,RM_REAL_KIND)
    std_dev = real(1.5_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = drw_power(x=x, std_dev=std_dev, tau=tau, out=out, detail=detail)
    call check_status(status, detail, 'drw_power'//RM_SUFFIX)
    call compare('drw_power'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,1)])
  end subroutine case_drw_power
  subroutine case_drw_covariance_u()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: x
    real(RM_REAL_KIND) :: std_dev
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND) :: std_dev_u
    real(RM_REAL_KIND) :: tau_u
    real(RM_REAL_KIND), target :: out(2)
    x = real(1.0_c_double,RM_REAL_KIND)
    std_dev = real(1.5_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    std_dev_u = real(0.1_c_double,RM_REAL_KIND)
    tau_u = real(0.1_c_double,RM_REAL_KIND)
    out = 0
    status = drw_covariance_u(x=x, std_dev=std_dev, tau=tau, std_dev_u=std_dev_u, tau_u=tau_u, &
    out=out, detail=detail)
    call check_status(status, detail, 'drw_covariance_u'//RM_SUFFIX)
    status = drw_covariance(x=x, std_dev=std_dev, tau=tau, std_dev_u=std_dev_u, tau_u=tau_u, &
    out=out, detail=detail)
    call check_status(status, detail, 'drw_covariance'//RM_SUFFIX//' optional std_dev')
    call compare('drw_covariance_u'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,2)])
  end subroutine case_drw_covariance_u
  subroutine case_drw_structure_function_u()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: x
    real(RM_REAL_KIND) :: std_dev
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND) :: std_dev_u
    real(RM_REAL_KIND) :: tau_u
    real(RM_REAL_KIND), target :: out(2)
    x = real(1.0_c_double,RM_REAL_KIND)
    std_dev = real(1.5_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    std_dev_u = real(0.1_c_double,RM_REAL_KIND)
    tau_u = real(0.1_c_double,RM_REAL_KIND)
    out = 0
    status = drw_structure_function_u(x=x, std_dev=std_dev, tau=tau, std_dev_u=std_dev_u, &
    tau_u=tau_u, out=out, detail=detail)
    call check_status(status, detail, 'drw_structure_function_u'//RM_SUFFIX)
    status = drw_structure_function(x=x, std_dev=std_dev, tau=tau, std_dev_u=std_dev_u, &
    tau_u=tau_u, out=out, detail=detail)
    call check_status(status, detail, 'drw_structure_function'//RM_SUFFIX//' optional std_dev')
    call compare('drw_structure_function_u'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,2)])
  end subroutine case_drw_structure_function_u
  subroutine case_drw_power_u()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: x
    real(RM_REAL_KIND) :: std_dev
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND) :: std_dev_u
    real(RM_REAL_KIND) :: tau_u
    real(RM_REAL_KIND), target :: out(2)
    x = real(1.0_c_double,RM_REAL_KIND)
    std_dev = real(1.5_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    std_dev_u = real(0.1_c_double,RM_REAL_KIND)
    tau_u = real(0.1_c_double,RM_REAL_KIND)
    out = 0
    status = drw_power_u(x=x, std_dev=std_dev, tau=tau, std_dev_u=std_dev_u, tau_u=tau_u, out=out, &
    detail=detail)
    call check_status(status, detail, 'drw_power_u'//RM_SUFFIX)
    status = drw_power(x=x, std_dev=std_dev, tau=tau, std_dev_u=std_dev_u, tau_u=tau_u, out=out, &
    detail=detail)
    call check_status(status, detail, 'drw_power'//RM_SUFFIX//' optional std_dev')
    call compare('drw_power_u'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,2)])
  end subroutine case_drw_power_u
  subroutine case_bending_power_law()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: frequency
    real(RM_REAL_KIND) :: amplitude
    real(RM_REAL_KIND) :: knee_frequency
    real(RM_REAL_KIND) :: slope_low
    real(RM_REAL_KIND) :: slope_high
    real(RM_REAL_KIND), target :: out(1)
    frequency = real(1.0_c_double,RM_REAL_KIND)
    amplitude = real(3.0_c_double,RM_REAL_KIND)
    knee_frequency = real(1.0_c_double,RM_REAL_KIND)
    slope_low = real(1.0_c_double,RM_REAL_KIND)
    slope_high = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = bending_power_law(frequency=frequency, amplitude=amplitude, &
    knee_frequency=knee_frequency, slope_low=slope_low, slope_high=slope_high, out=out, &
    detail=detail)
    call check_status(status, detail, 'bending_power_law'//RM_SUFFIX)
    call compare('bending_power_law'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,1)])
  end subroutine case_bending_power_law
  subroutine case_broken_power_law()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: frequency
    real(RM_REAL_KIND) :: amplitude
    real(RM_REAL_KIND) :: knee_frequency
    real(RM_REAL_KIND) :: slope_low
    real(RM_REAL_KIND) :: slope_high
    real(RM_REAL_KIND), target :: out(1)
    frequency = real(1.0_c_double,RM_REAL_KIND)
    amplitude = real(3.0_c_double,RM_REAL_KIND)
    knee_frequency = real(1.0_c_double,RM_REAL_KIND)
    slope_low = real(1.0_c_double,RM_REAL_KIND)
    slope_high = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = broken_power_law(frequency=frequency, amplitude=amplitude, &
    knee_frequency=knee_frequency, slope_low=slope_low, slope_high=slope_high, out=out, &
    detail=detail)
    call check_status(status, detail, 'broken_power_law'//RM_SUFFIX)
    call compare('broken_power_law'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,1)])
  end subroutine case_broken_power_law
  subroutine case_drw_from_driving_amplitude()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: amplitude
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND), target :: out(2)
    amplitude = real(3.0_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = drw_from_driving_amplitude(amplitude=amplitude, tau=tau, out=out, detail=detail)
    call check_status(status, detail, 'drw_from_driving_amplitude'//RM_SUFFIX)
    call compare('drw_from_driving_amplitude'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,2)])
  end subroutine case_drw_from_driving_amplitude
  subroutine case_drw_from_sf_infinity()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND) :: amplitude
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND), target :: out(2)
    amplitude = real(3.0_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = drw_from_sf_infinity(amplitude=amplitude, tau=tau, out=out, detail=detail)
    call check_status(status, detail, 'drw_from_sf_infinity'//RM_SUFFIX)
    call compare('drw_from_sf_infinity'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,2)])
  end subroutine case_drw_from_sf_infinity
  subroutine case_drw_log_likelihood()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: t(16)
    real(RM_REAL_KIND), target :: y(16)
    real(RM_REAL_KIND), target :: std_dev(16)
    real(RM_REAL_KIND) :: mean
    real(RM_REAL_KIND) :: walk_std_dev
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND), target :: out(1)
    do i=1, size(t)
      t(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    mean = real(0.5_c_double,RM_REAL_KIND)
    walk_std_dev = real(1.0_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = drw_log_likelihood(t=t, y=y, std_dev=std_dev, mean=mean, walk_std_dev=walk_std_dev, &
    tau=tau, out=out, detail=detail)
    call check_status(status, detail, 'drw_log_likelihood'//RM_SUFFIX)
    call compare('drw_log_likelihood'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,1)])
  end subroutine case_drw_log_likelihood
  subroutine case_drw_fit_mean()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: t(16)
    real(RM_REAL_KIND), target :: y(16)
    real(RM_REAL_KIND), target :: std_dev(16)
    real(RM_REAL_KIND) :: walk_std_dev
    real(RM_REAL_KIND) :: tau
    real(RM_REAL_KIND), target :: out(3)
    do i=1, size(t)
      t(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    do i=1, size(y)
      y(i) = real(sin(0.7_c_double*real(i-1,c_double)) + 0.1_c_double*real(i-1,c_double),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    walk_std_dev = real(1.0_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    out = 0
    status = drw_fit_mean(t=t, y=y, std_dev=std_dev, walk_std_dev=walk_std_dev, tau=tau, out=out, &
    detail=detail)
    call check_status(status, detail, 'drw_fit_mean'//RM_SUFFIX)
    call compare('drw_fit_mean'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,3)])
  end subroutine case_drw_fit_mean
  subroutine case_drw_simulate()
    type(rm_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i
    real(RM_REAL_KIND), target :: t(16)
    real(RM_REAL_KIND), target :: std_dev(16)
    real(RM_REAL_KIND) :: mean
    real(RM_REAL_KIND) :: walk_std_dev
    real(RM_REAL_KIND) :: tau
    integer(c_int64_t) :: seed
    real(RM_REAL_KIND), target :: out(16)
    do i=1, size(t)
      t(i) = real(real(i-1,c_double) + 0.01_c_double*sin(real(i-1,c_double)),RM_REAL_KIND)
    end do
    std_dev = real(0.1_c_double,RM_REAL_KIND)
    mean = real(0.5_c_double,RM_REAL_KIND)
    walk_std_dev = real(1.0_c_double,RM_REAL_KIND)
    tau = real(2.0_c_double,RM_REAL_KIND)
    seed = 7
    out = 0
    status = drw_simulate(t=t, std_dev=std_dev, mean=mean, walk_std_dev=walk_std_dev, tau=tau, &
    seed=seed, out=out, detail=detail)
    call check_status(status, detail, 'drw_simulate'//RM_SUFFIX)
    call compare('drw_simulate'//RM_SUFFIX, 'out', [(real(out(i),c_double), i=1,16)])
  end subroutine case_drw_simulate
