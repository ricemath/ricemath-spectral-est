--  Amplitude and phase with uncertainties (port of src/uncertainty.rs).
--  Each subprogram sets Result to Ok, or to the error of the Rust function.

with Ricemath_Spectral_Est.Complex_Types;

generic
   type Real is digits <>;
   with package CT is new Ricemath_Spectral_Est.Complex_Types (Real);
package Ricemath_Spectral_Est.Uncertainty with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  Amplitude and phase with their standard uncertainties.
   type Polar_Value is record
      Amplitude         : Real := 0.0;
      Amplitude_Std_Dev : Real := 0.0;
      Phase             : Real := 0.0;
      Phase_Std_Dev     : Real := 0.0;
   end record;

   --  Amplitude and phase of Value by the first derivative.
   --  Formula: a = |v|; c = re / a; s = im / a; along = c*c*vr + s*s*vi
   --  + 2*c*s*cov; across = s*s*vr + c*c*vi - 2*c*s*cov;
   --  da = sqrt (along); phase = atan2 (im, re); dp = sqrt (across) / a.
   --  Units: the amplitude has the unit of Value; the phase is in radians.
   --  Errors: value not finite (value); a variance not finite or negative
   --  or a covariance not finite (variance); Value zero within its
   --  uncertainty: a * a not above the largest variance in any direction
   --  (value). Check order as in Rust.
   procedure Polar
     (Value    : CT.Complex;
      Variance : CT.Complex_Variance;
      Item     : out Polar_Value;
      Result   : out Outcome);

end Ricemath_Spectral_Est.Uncertainty;
