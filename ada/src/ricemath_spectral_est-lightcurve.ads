--  Light curves: structure function, correlation functions, excess variance
--  and the damped random walk (port of src/lightcurve.rs and src/drw.rs).
--  Each subprogram sets Result to Ok, or to the error of the Rust function.
--  All sums use Long_Float. The outputs do not change on an error.

with Interfaces;

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
package Ricemath_Spectral_Est.Lightcurve with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   type Count_Array is array (Natural range <>) of Natural;

   type Structure_Estimator is (Root_Mean_Square, Mean_Absolute);
   type Interpolate is
     (Interpolate_First, Interpolate_Second, Interpolate_Both);

   --  First-order structure function (squared, noise taken out) in each bin
   --  of Lag_Edges. Squared and Pairs have one place for each bin; Work has
   --  3 places for each bin. Std_Dev has one value or one for each sample.
   procedure Structure_Function
     (T, Y, Std_Dev, Lag_Edges : Real_Array;
      Estimator                : Structure_Estimator;
      Squared                  : in out Real_Array;
      Pairs                    : in out Count_Array;
      Work                     : in out F64_Array;
      Result                   : out Outcome);

   --  Pearson coefficient of two series for each lag, after linear
   --  interpolation of one or both series. A lag with fewer than Min_Pairs
   --  pairs gives 0 and 0 pairs.
   procedure Interpolated_Cross_Correlation
     (T_A, A, T_B, B, Lags : Real_Array;
      Mode                 : Interpolate;
      Min_Pairs            : Natural;
      Correlation          : in out Real_Array;
      Pairs                : in out Count_Array;
      Result               : out Outcome);

   --  Discrete correlation function for the lag bins of Lag_Edges
   --  (a lag is t_b - t_a). Work has 2 places for each bin.
   procedure Discrete_Correlation
     (T_A, A, Std_Dev_A, T_B, B, Std_Dev_B, Lag_Edges : Real_Array;
      Correlation, Std_Err                            : in out Real_Array;
      Pairs                                           : in out Count_Array;
      Work                                            : in out F64_Array;
      Result                                          : out Outcome);

   type Excess_Variance_Value is record
      Mean, Variance, Noise_Variance, Excess_Variance : Real := 0.0;
      Normalized, Normalized_Std_Err                  : Real := 0.0;
      Has_Fractional                                  : Boolean := False;
      Fractional_Variability                          : Real := 0.0;
      Fractional_Variability_Std_Err                  : Real := 0.0;
   end record;

   --  Excess variance and fractional variability (Vaughan et al. 2003).
   procedure Excess_Variance
     (Y, Std_Dev : Real_Array;
      Item       : out Excess_Variance_Value;
      Result     : out Outcome);

   type Correlation_Interval_Value is record
      Lower_Error, Upper_Error : Real := 0.0;
   end record;

   --  Fisher z errors of a coefficient R found from Pairs pairs
   --  (Alexander 2013, Eq. 5 to 8).
   procedure Correlation_Interval
     (R      : Real;
      Pairs  : Natural;
      Item   : out Correlation_Interval_Value;
      Result : out Outcome);

   --  The damped random walk: long-term standard deviation and damping time.
   type Walk is record
      Std_Dev, Tau : Real := 0.0;
   end record;

   procedure Drw_From_Driving_Amplitude
     (Sigma_Hat, Tau : Real; Item : out Walk; Result : out Outcome);

   procedure Drw_From_Sf_Infinity
     (Sf_Infinity, Tau : Real; Item : out Walk; Result : out Outcome);

   --  sigma^2 exp (-|lag| / tau), and with the first-order uncertainty.
   procedure Drw_Covariance
     (Lag : Real; W : Walk; Value : out Real; Result : out Outcome);
   procedure Drw_Covariance_U
     (Lag                : Real;
      W                  : Walk;
      Std_Dev_U, Tau_U   : Real;
      Value, Uncertainty : out Real;
      Result             : out Outcome);

   --  sqrt (2) sigma sqrt (1 - exp (-|lag| / tau)).
   procedure Drw_Structure_Function
     (Lag : Real; W : Walk; Value : out Real; Result : out Outcome);
   procedure Drw_Structure_Function_U
     (Lag                : Real;
      W                  : Walk;
      Std_Dev_U, Tau_U   : Real;
      Value, Uncertainty : out Real;
      Result             : out Outcome);

   --  4 sigma^2 tau / (1 + (2 pi tau f)^2).
   procedure Drw_Power
     (Frequency : Real; W : Walk; Value : out Real; Result : out Outcome);
   procedure Drw_Power_U
     (Frequency          : Real;
      W                  : Walk;
      Std_Dev_U, Tau_U   : Real;
      Value, Uncertainty : out Real;
      Result             : out Outcome);

   --  A x^-lo / (1 + x^(hi - lo)) with x = frequency / bend.
   procedure Bending_Power_Law
     (Frequency, Amplitude, Bend_Frequency, Slope_Low, Slope_High : Real;
      Value                                                       : out Real;
      Result                                                      :
        out Outcome);

   --  A x^-slope, with the low slope up to the break.
   procedure Broken_Power_Law
     (Frequency, Amplitude, Break_Frequency, Slope_Low, Slope_High : Real;
      Value                                                        : out Real;
      Result                                                       :
        out Outcome);

   --  Exact log likelihood of an uneven series (Kelly et al. 2009).
   procedure Drw_Log_Likelihood
     (T, Y, Std_Dev : Real_Array;
      Mean          : Real;
      W             : Walk;
      Value         : out Real;
      Result        : out Outcome);

   type Drw_Mean_Value is record
      Mean, Std_Err, Log_Likelihood : Real := 0.0;
   end record;

   --  Best mean, its standard error and the log likelihood.
   procedure Drw_Fit_Mean
     (T, Y, Std_Dev : Real_Array;
      W             : Walk;
      Item          : out Drw_Mean_Value;
      Result        : out Outcome);

   --  Exact simulation at the times T, with noise Std_Dev. The seed fixes
   --  the result (SplitMix64 with Box-Muller). Out_Buf has T'Length places.
   procedure Drw_Simulate
     (T, Std_Dev : Real_Array;
      Mean       : Real;
      W          : Walk;
      Seed       : Interfaces.Unsigned_64;
      Out_Buf    : in out Real_Array;
      Result     : out Outcome);

end Ricemath_Spectral_Est.Lightcurve;
