/* One line for each user function of the add-in. This file is read twice, by xll.c and by the
 * harness, each with its own definition of XLL_UDF. There is no include guard on purpose.
 *
 * XLL_UDF(shape, C function, Excel id, type text, argument names, help, argument help, C type)
 *
 * The Excel name is SPECTRALEST.<id>. The type text starts with the result type. The argument
 * help has one text for each argument, separated by '|'. The shapes are: SLICE_SCALAR (one
 * range in, one number out), FAP (four numbers in, one number out) and CORR (two numbers in,
 * a row of two numbers out). */
XLL_UDF(SLICE_SCALAR, coherent_gain, "COHERENT_GAIN", "QQ$", "window",
        "The coherent gain of a window, which is its mean (no unit).",
        "The window samples as a range (no unit).", rm_coherentgainargs)
XLL_UDF(SLICE_SCALAR, noise_bandwidth, "NOISE_BANDWIDTH", "QQ$", "window",
        "The equivalent noise bandwidth of a window (bins).",
        "The window samples as a range (no unit).", rm_noisebandwidthargs)
XLL_UDF(FAP, false_alarm_probability, "FALSE_ALARM_PROBABILITY", "QBBBB$",
        "power,samples,terms,fitMean",
        "The false alarm probability of a normalized Lomb-Scargle power (0 to 1, no unit).",
        "Normalized power, 0 or more (no unit).|Number of samples, a whole number of 3 or more.|"
        "Number of harmonic terms, a whole number of 1 or more.|1 if the mean was fitted, else 0.",
        rm_falsealarmprobabilityargs)
XLL_UDF(CORR, correlation_interval, "CORRELATION_INTERVAL", "QBB$", "coefficient,pairs",
        "The Fisher z errors of a correlation coefficient: one row, lower error, upper error "
        "(no unit).",
        "Correlation coefficient, between -1 and 1, not equal to either (no unit).|"
        "Number of pairs, a whole number of 4 or more.",
        rm_correlationintervalargs)
