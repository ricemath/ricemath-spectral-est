/* C export, public Excel id, checked signature, and help with units. */
XLL_UDF(Q, analytic_signal, "ANALYTIC_SIGNAL", "QQ$",
        "x",
        "The analytic signal of real samples.",
        "Real samples as a range (signal unit).", rm_analyticsignalargs)
XLL_UDF(QQ, analytic_signal_u, "ANALYTIC_SIGNAL_U", "QQQ$",
        "x,stdDev",
        "The analytic signal with its variances.",
        "Real samples as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).", rm_analyticsignaluargs)
XLL_UDF(BBBBB, bending_power_law, "BENDING_POWER_LAW", "QBBBBB$",
        "frequency,amplitude,bendFrequency,slopeLow,slopeHigh",
        "A bending power law.",
        "Frequency, more than 0 (cycles per day).|Amplitude, more than 0 (power unit).|Bend frequency, more than 0 (cycles per day).|Slope below the bend (no unit).|Slope above the bend, more than the slope below (no unit).", rm_powerlawargs)
XLL_UDF(BBBBB, broken_power_law, "BROKEN_POWER_LAW", "QBBBBB$",
        "frequency,amplitude,breakFrequency,slopeLow,slopeHigh",
        "A broken power law.",
        "Frequency, more than 0 (cycles per day).|Amplitude, more than 0 (power unit).|Break frequency, more than 0 (cycles per day).|Slope up to the break (no unit).|Slope above the break (no unit).", rm_powerlawargs)
XLL_UDF(QQBQBBB, coherence, "COHERENCE", "QQQBQBBB$",
        "x,y,rate,window,overlap,detrend,scaling",
        "The magnitude-squared coherence of two signals.",
        "Real samples of the first signal as a range (signal unit).|Real samples of the second signal as a range, the same length as x (signal unit).|Sample rate in Hz, more than 0.|The window samples as a range (no unit).|Overlap in samples, less than the window length.|0 none, 1 constant.|0 density, 1 spectrum.", rm_coherenceargs)
XLL_UDF(Q, coherent_gain, "COHERENT_GAIN", "QQ$",
        "window",
        "The coherent gain of a window, which is its mean.",
        "The window samples as a range (no unit).", rm_coherentgainargs)
XLL_UDF(BB, correlation_interval, "CORRELATION_INTERVAL", "QBB$",
        "coefficient,pairs",
        "The Fisher z errors of a correlation coefficient.",
        "Correlation coefficient, between -1 and 1, not equal to either (no unit).|Number of pairs, a whole number of 4 or more.", rm_correlationintervalargs)
XLL_UDF(BBB, cosine_window, "COSINE_WINDOW", "QBBB$",
        "window,symmetry,length",
        "A cosine-sum window.",
        "Window number: 0 rectangular, 1 hann, 2 hamming, 3 blackman, 4 blackmanHarris, 5 flatTop.|0 symmetric, 1 periodic.|Number of samples, a whole number of 1 or more.", rm_cosinewindowargs)
XLL_UDF(QQBQBBB, cross_spectrum, "CROSS_SPECTRUM", "QQQBQBBB$",
        "x,y,rate,window,overlap,detrend,scaling",
        "The cross spectrum of two signals: the mean of conj(X) times Y. The first signal is conjugated.",
        "Real samples of the first signal as a range (signal unit).|Real samples of the second signal as a range, the same length as x (signal unit).|Sample rate in Hz, more than 0.|The window samples as a range (no unit).|Overlap in samples, less than the window length.|0 none, 1 constant.|0 density, 1 spectrum.", rm_crossargs)
XLL_UDF(B, cross_spectrum_scratch_len, "CROSS_SPECTRUM_SCRATCH_LEN", "QB$",
        "n",
        "The scratch length that the cross spectrum needs for one segment.",
        "Segment length in samples, a whole number.", rm_crossscratchlenargs)
XLL_UDF(QQQQQQQ, discrete_correlation, "DISCRETE_CORRELATION", "QQQQQQQQ$",
        "tA,a,stdDevA,tB,b,stdDevB,lagEdges",
        "The discrete correlation function of two light curves with noise.",
        "Times of the first series as a range (days).|Values of the first series (signal unit).|Standard uncertainty of the first series, one cell or one for each sample (signal unit).|Times of the second series as a range (days).|Values of the second series (signal unit).|Standard uncertainty of the second series, one cell or one for each sample (signal unit).|Lag bin edges as a range (days), strictly increasing; a lag is time B minus time A.", rm_discretecorrelationargs)
XLL_UDF(BBB, dpss, "DPSS", "QBBB$",
        "halfBandwidth,count,length",
        "Slepian (DPSS) tapers. The result has one row for each taper. Its fields are the samples of the taper, then the concentration ratio in the last column.",
        "Half bandwidth in bins, more than 0.|Number of tapers, a whole number of 1 or more.|Number of samples of each taper, a whole number of 1 or more.", rm_dpssargs)
XLL_UDF(BBB, drw_covariance, "DRW_COVARIANCE", "QBBB$",
        "lag,walkStdDev,tau",
        "The covariance of a damped random walk.",
        "Time lag (days).|Long-term standard deviation of the walk, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).", rm_drwmodelargs)
XLL_UDF(BBBBB, drw_covariance_u, "DRW_COVARIANCE_U", "QBBBBB$",
        "lag,walkStdDev,tau,stdDevU,tauU",
        "The covariance of a damped random walk with its uncertainty.",
        "Time lag (days).|Long-term standard deviation of the walk, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).|Standard uncertainty of the walk standard deviation, 0 or more (signal unit).|Standard uncertainty of the damping time, 0 or more (days).", rm_drwmodeluargs)
XLL_UDF(QQQBB, drw_fit_mean, "DRW_FIT_MEAN", "QQQQBB$",
        "t,y,stdDev,walkStdDev,tau",
        "The best mean of a light curve under a damped random walk.",
        "Sample times as a range (days).|Sample values as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|Long-term standard deviation of the walk, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).", rm_drwfitmeanargs)
XLL_UDF(BB, drw_from_driving_amplitude, "DRW_FROM_DRIVING_AMPLITUDE", "QBB$",
        "sigmaHat,tau",
        "The damped random walk of a driving amplitude.",
        "Driving amplitude, more than 0 (signal unit per square root of day).|Damping time of the walk, more than 0 (days).", rm_drwwalkargs)
XLL_UDF(BB, drw_from_sf_infinity, "DRW_FROM_SF_INFINITY", "QBB$",
        "sfInfinity,tau",
        "The damped random walk of a structure function at infinite lag.",
        "Structure function at infinite lag, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).", rm_drwwalkargs)
XLL_UDF(QQQBBB, drw_log_likelihood, "DRW_LOG_LIKELIHOOD", "QQQQBBB$",
        "t,y,stdDev,mean,walkStdDev,tau",
        "The exact log likelihood of an uneven light curve under a damped random walk.",
        "Sample times as a range (days).|Sample values as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|Mean of the walk (signal unit).|Long-term standard deviation of the walk, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).", rm_drwlikelihoodargs)
XLL_UDF(BBB, drw_power, "DRW_POWER", "QBBB$",
        "frequency,walkStdDev,tau",
        "The one-sided power density of a damped random walk.",
        "Frequency, 0 or more (cycles per day).|Long-term standard deviation of the walk, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).", rm_drwmodelargs)
XLL_UDF(BBBBB, drw_power_u, "DRW_POWER_U", "QBBBBB$",
        "frequency,walkStdDev,tau,stdDevU,tauU",
        "The power density of a damped random walk with its uncertainty.",
        "Frequency, 0 or more (cycles per day).|Long-term standard deviation of the walk, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).|Standard uncertainty of the walk standard deviation, 0 or more (signal unit).|Standard uncertainty of the damping time, 0 or more (days).", rm_drwmodeluargs)
XLL_UDF(QQBBBB, drw_simulate, "DRW_SIMULATE", "QQQBBBB$",
        "t,stdDev,mean,walkStdDev,tau,seed",
        "A simulation of a damped random walk at given times.",
        "Sample times as a range (days).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|Mean of the walk (signal unit).|Long-term standard deviation of the walk, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).|Seed, a whole number of 0 or more up to 2^53.", rm_drwsimulateargs)
XLL_UDF(BBB, drw_structure_function, "DRW_STRUCTURE_FUNCTION", "QBBB$",
        "lag,walkStdDev,tau",
        "The structure function of a damped random walk.",
        "Time lag (days).|Long-term standard deviation of the walk, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).", rm_drwmodelargs)
XLL_UDF(BBBBB, drw_structure_function_u, "DRW_STRUCTURE_FUNCTION_U", "QBBBBB$",
        "lag,walkStdDev,tau,stdDevU,tauU",
        "The structure function of a damped random walk with its uncertainty.",
        "Time lag (days).|Long-term standard deviation of the walk, more than 0 (signal unit).|Damping time of the walk, more than 0 (days).|Standard uncertainty of the walk standard deviation, 0 or more (signal unit).|Standard uncertainty of the damping time, 0 or more (days).", rm_drwmodeluargs)
XLL_UDF(QQ, excess_variance, "EXCESS_VARIANCE", "QQQ$",
        "y,stdDev",
        "The excess variance and the fractional variability of a light curve with noise.",
        "Sample values as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).", rm_excessvarianceargs)
XLL_UDF(BBBB, false_alarm_probability, "FALSE_ALARM_PROBABILITY", "QBBBB$",
        "power,samples,terms,fitMean",
        "The false alarm probability of a normalized Lomb-Scargle power.",
        "Normalized power, 0 or more (no unit).|Number of samples, a whole number of 3 or more.|Number of harmonic terms, a whole number of 1 or more.|TRUE if the mean was fitted.", rm_falsealarmprobabilityargs)
XLL_UDF(BBB, fast_scratch_len, "FAST_SCRATCH_LEN", "QBBB$",
        "count,terms,fitMean",
        "The number of scratch values of the fast Lomb-Scargle method.",
        "Number of frequencies, a whole number of 1 or more.|Number of harmonic terms, a whole number of 1 or more.|TRUE to fit the mean.", rm_fastscratchlenargs)
XLL_UDF(QQQQQBB, interpolated_cross_correlation, "INTERPOLATED_CROSS_CORRELATION", "QQQQQQBB$",
        "tA,a,tB,b,lags,mode,minPairs",
        "The correlation of two light curves for each lag, after linear interpolation.",
        "Times of the first series as a range (days), strictly increasing.|Values of the first series (signal unit).|Times of the second series as a range (days), strictly increasing.|Values of the second series (signal unit).|Lags as a range (days).|0 interpolate the first series, 1 the second, 2 both.|Fewest pairs for a lag, a whole number of 3 or more.", rm_interpolatedcorrelationargs)
XLL_UDF(QQB, istft, "ISTFT", "QQQB$",
        "values,window,hop",
        "The inverse short-time Fourier transform.",
        "Frames as a range with two columns: real and imaginary part.|The window samples as a range (no unit).|Step between frames in samples, a whole number of 1 or more.", rm_istftargs)
XLL_UDF(BB, kaiser, "KAISER", "QBB$",
        "beta,length",
        "A Kaiser window.",
        "Shape parameter, at least 0 (no unit).|Number of samples, a whole number of 1 or more.", rm_kaiserargs)
XLL_UDF(QQQQBB, lomb_scargle, "LOMB_SCARGLE", "QQQQQBB$",
        "t,y,stdDev,frequencies,terms,fitMean",
        "The Lomb-Scargle power of uneven samples.",
        "Sample times as a range (s).|Sample values as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|Frequencies as a range (Hz), more than 0.|Number of harmonic terms, a whole number of 1 or more.|TRUE to fit the mean.", rm_lombscargleargs)
XLL_UDF(QQQQBB, lomb_scargle_fast, "LOMB_SCARGLE_FAST", "QQQQQBB$",
        "t,y,stdDev,frequencies,terms,fitMean",
        "The fast approximate Lomb-Scargle power for evenly spaced frequencies.",
        "Sample times as a range (s).|Sample values as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|Evenly spaced frequencies as a range (Hz).|Number of harmonic terms, a whole number of 1 or more.|TRUE to fit the mean.", rm_lombscarglefastargs)
XLL_UDF(QQQQBB, lomb_scargle_u, "LOMB_SCARGLE_U", "QQQQQBB$",
        "t,y,stdDev,frequencies,terms,fitMean",
        "The Lomb-Scargle power with its uncertainty.",
        "Sample times as a range (s).|Sample values as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|Frequencies as a range (Hz), more than 0.|Number of harmonic terms, a whole number of 1 or more.|TRUE to fit the mean.", rm_lombscargleuargs)
XLL_UDF(QBBB, multitaper, "MULTITAPER", "QQBBB$",
        "x,rate,halfBandwidth,tapers",
        "The multitaper power spectrum with equal weights.",
        "Real samples as a range (signal unit).|Sample rate in Hz, more than 0.|Half bandwidth of the tapers in bins, more than 0.|Number of tapers, a whole number of 1 or more.", rm_multitaperargs)
XLL_UDF(QBBB, multitaper_adaptive, "MULTITAPER_ADAPTIVE", "QQBBB$",
        "x,rate,halfBandwidth,tapers",
        "The multitaper power spectrum with adaptive weights.",
        "Real samples as a range (signal unit).|Sample rate in Hz, more than 0.|Half bandwidth of the tapers in bins, more than 0.|Number of tapers, a whole number of 1 or more.", rm_multitaperadaptiveargs)
XLL_UDF(QBBB, multitaper_f_test, "MULTITAPER_F_TEST", "QQBBB$",
        "x,rate,halfBandwidth,tapers",
        "The harmonic F statistic of the multitaper method.",
        "Real samples as a range (signal unit).|Sample rate in Hz, more than 0.|Half bandwidth of the tapers in bins, more than 0.|Number of tapers, a whole number of 2 or more.", rm_multitaperftestargs)
XLL_UDF(QQBBBB, multitaper_u, "MULTITAPER_U", "QQQBBBB$",
        "x,stdDev,rate,halfBandwidth,tapers,weighting",
        "The multitaper power spectrum with its uncertainty.",
        "Real samples as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|Sample rate in Hz, more than 0.|Half bandwidth of the tapers in bins, more than 0.|Number of tapers, a whole number of 1 or more.|0 equal, 1 adaptive.", rm_multitaperuargs)
XLL_UDF(QB, naff, "NAFF", "QQB$",
        "x,count",
        "The frequencies of several tones, strongest first.",
        "Complex samples as a range with two columns: real and imaginary part (signal unit).|Number of tones, a whole number of 1 or more.", rm_naffargs)
XLL_UDF(Q, noise_bandwidth, "NOISE_BANDWIDTH", "QQ$",
        "window",
        "The equivalent noise bandwidth of a window.",
        "The window samples as a range (no unit).", rm_noisebandwidthargs)
XLL_UDF(QBQBB, periodogram, "PERIODOGRAM", "QQBQBB$",
        "x,rate,window,detrend,scaling",
        "The periodogram of one record: the Welch power with one segment.",
        "Real samples as a range (signal unit); the length equals the window length.|Sample rate in Hz, more than 0.|The window samples as a range (no unit).|0 none, 1 constant.|0 density, 1 spectrum.", rm_periodogramargs)
XLL_UDF(BBBBB, polar, "POLAR", "QBBBBB$",
        "re,im,varRe,varIm,covariance",
        "The amplitude and phase of a complex value, with uncertainties.",
        "Real part (signal unit).|Imaginary part (signal unit).|Variance of the real part (signal unit squared).|Variance of the imaginary part (signal unit squared).|Covariance of the two parts (signal unit squared).", rm_polarargs)
XLL_UDF(QQB, stft, "STFT", "QQQB$",
        "x,window,hop",
        "The short-time Fourier transform with a hop.",
        "Real samples as a range (signal unit).|The window samples as a range (no unit).|Step between frames in samples, a whole number of 1 or more.", rm_stftargs)
XLL_UDF(QQQB, stft_u, "STFT_U", "QQQQB$",
        "x,stdDev,window,hop",
        "The short-time Fourier transform with its variances.",
        "Real samples as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|The window samples as a range (no unit).|Step between frames in samples, a whole number of 1 or more.", rm_stftuargs)
XLL_UDF(QQQQB, structure_function, "STRUCTURE_FUNCTION", "QQQQQB$",
        "t,y,stdDev,lagEdges,estimator",
        "The first-order structure function of a light curve, with the noise taken out.",
        "Sample times as a range (days).|Sample values as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|Lag bin edges as a range (days), 0 or more, strictly increasing.|0 root mean square, 1 mean absolute.", rm_structurefunctionargs)
XLL_UDF(Q, tone_frequency, "TONE_FREQUENCY", "QQ$",
        "x",
        "The frequency of the strongest tone in complex samples.",
        "Complex samples as a range with two columns: real and imaginary part (signal unit).", rm_tonefrequencyargs)
XLL_UDF(QQ, tone_frequency_u, "TONE_FREQUENCY_U", "QQQ$",
        "x,stdDev",
        "The frequency of the strongest tone with its uncertainty.",
        "Complex samples as a range with two columns: real and imaginary part (signal unit).|Standard uncertainty: one cell, or two columns for real and imaginary part (signal unit).", rm_tonefrequencyuargs)
XLL_UDF(QQBQBBB, transfer_h1, "TRANSFER_H1", "QQQBQBBB$",
        "x,y,rate,window,overlap,detrend,scaling",
        "The transfer function H1 of two signals: the cross spectrum divided by the power of x.",
        "Real samples of the input signal as a range (signal unit).|Real samples of the output signal as a range, the same length as x (signal unit).|Sample rate in Hz, more than 0.|The window samples as a range (no unit).|Overlap in samples, less than the window length.|0 none, 1 constant.|0 density, 1 spectrum.", rm_crossargs)
XLL_UDF(QQBQBBB, transfer_h2, "TRANSFER_H2", "QQQBQBBB$",
        "x,y,rate,window,overlap,detrend,scaling",
        "The transfer function H2 of two signals: the power of y divided by the cross spectrum.",
        "Real samples of the input signal as a range (signal unit).|Real samples of the output signal as a range, the same length as x (signal unit).|Sample rate in Hz, more than 0.|The window samples as a range (no unit).|Overlap in samples, less than the window length.|0 none, 1 constant.|0 density, 1 spectrum.", rm_crossargs)
XLL_UDF(QBQBBB, welch, "WELCH", "QQBQBBB$",
        "x,rate,window,overlap,detrend,scaling",
        "The Welch power spectrum.",
        "Real samples as a range (signal unit).|Sample rate in Hz, more than 0.|The window samples as a range (no unit).|Overlap in samples, less than the window length.|0 none, 1 constant.|0 density, 1 spectrum.", rm_welchargs)
XLL_UDF(QQBQBBB, welch_u, "WELCH_U", "QQQBQBBB$",
        "x,stdDev,rate,window,overlap,detrend,scaling",
        "The Welch power spectrum with its uncertainty.",
        "Real samples as a range (signal unit).|Standard uncertainty of the samples, one cell or one for each sample (signal unit).|Sample rate in Hz, more than 0.|The window samples as a range (no unit).|Overlap in samples, less than the window length.|0 none, 1 constant.|0 density, 1 spectrum.", rm_welchuargs)
