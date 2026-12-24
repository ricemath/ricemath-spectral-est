--  Lomb-Scargle power for samples at uneven times (port of src/uneven.rs).
--  Each subprogram sets Result to Ok, or to the error of the Rust function.
--
--  At each frequency f the model is an optional constant plus Terms
--  harmonics, cos (2 pi j f t) and sin (2 pi j f t) for j = 1 .. Terms. The
--  fit is weighted least squares with the weights 1 / std_dev ** 2. The
--  power is 1 - chi2 (waves) / chi2 (no waves), where "no waves" is the
--  weighted mean (when Fit_Mean) or zero. The errors of two samples are
--  independent. Sums use Long_Float. A sample is Item (Item'First + j).

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
package Ricemath_Spectral_Est.Uneven with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  The model of the fit.
   type Lomb_Scargle_Options is record
      Terms    : Natural := 1;      --  harmonics, 1 to 4
      Fit_Mean : Boolean := True;   --  fit a constant in both models
   end record;

   --  Power at each frequency by weighted least squares.
   --  Formula: power = 1 - chi2 (waves) / chi2 (no waves), from 0 to 1.
   --  Units: T in any unit, Frequencies in cycles per unit of T; the power
   --  has no unit. Std_Dev has one value or one for each sample.
   --  Errors: options (terms not 1 to 4); y, t or std_dev (wrong length, or
   --  fewer than 2 * terms + fit_mean + 1 samples); std_dev (a value not
   --  finite or not above 0, or weights not fit in f64); t, y or
   --  frequencies (a value not finite, or a negative frequency); y (no
   --  variance to explain); power (too short); overflow in lomb_scargle.
   --  On an error Power is unchanged.
   procedure Lomb_Scargle
     (T           : Real_Array;
      Y           : Real_Array;
      Std_Dev     : Real_Array;
      Frequencies : Real_Array;
      Options     : Lomb_Scargle_Options;
      Power       : in out Real_Array;
      Result      : out Outcome);

   --  The Scratch length (Long_Float places) for Count frequencies:
   --  2 * grid + 6 * terms * count.
   --  Errors: options (terms not 1 to 4); frequencies (count below 2);
   --  overflow in lomb_scargle_fast.
   procedure Fast_Scratch_Len
     (Count   : Natural;
      Options : Lomb_Scargle_Options;
      Len     : out Natural;
      Result  : out Outcome);

   --  The same power by a fast method for evenly spaced frequencies: the
   --  weighted samples are spread on a grid and transformed by an FFT.
   --  Units as Lomb_Scargle. Errors: those of Lomb_Scargle;
   --  frequencies (not rising by an equal step, or fewer than 2); scratch
   --  (too short). On an error Power is unchanged.
   procedure Lomb_Scargle_Fast
     (T           : Real_Array;
      Y           : Real_Array;
      Std_Dev     : Real_Array;
      Frequencies : Real_Array;
      Options     : Lomb_Scargle_Options;
      Power       : in out Real_Array;
      Scratch     : in out F64_Array;
      Result      : out Outcome);

   --  The power with its first-derivative standard uncertainty and its
   --  noise bias. Bias = rank / (samples - fit_mean), rank the number of
   --  wave columns that the fit keeps. The power has the bits of
   --  Lomb_Scargle. Errors: those of Lomb_Scargle; uncertainty.std_dev
   --  or uncertainty.bias (too short). After an overflow error the outputs
   --  are not defined.
   procedure Lomb_Scargle_U
     (T           : Real_Array;
      Y           : Real_Array;
      Std_Dev     : Real_Array;
      Frequencies : Real_Array;
      Options     : Lomb_Scargle_Options;
      Power       : in out Real_Array;
      U_Std_Dev   : in out Real_Array;
      Bias        : in out Real_Array;
      Result      : out Outcome);

   --  The probability that noise alone gives a power of Power or more.
   --  Formula: the upper tail of Beta (terms, (samples - fit_mean - 2 *
   --  terms) / 2) at Power, as I (1 - power; b, a). No unit.
   --  Errors: options (terms not 1 to 4); power (not finite or not in
   --  0 .. 1); samples (not above 2 * terms + fit_mean); overflow in
   --  lomb_scargle.
   procedure False_Alarm_Probability
     (Power   : Real;
      Samples : Natural;
      Options : Lomb_Scargle_Options;
      Value   : out Real;
      Result  : out Outcome);

end Ricemath_Spectral_Est.Uneven;
