--  The complex number and the variance record of the Rust crate.

generic
   type Real is digits <>;
package Ricemath_Spectral_Est.Complex_Types with
    SPARK_Mode => Off  --  float arithmetic
is

   type Complex is record
      Re : Real := 0.0;
      Im : Real := 0.0;
   end record;

   Zero : constant Complex := (Re => 0.0, Im => 0.0);

   function New_Complex (Re, Im : Real) return Complex
   is ((Re => Re, Im => Im));

   type Complex_Variance is record
      Re         : Real := 0.0;
      Im         : Real := 0.0;
      Covariance : Real := 0.0;
   end record;

   Zero_Variance : constant Complex_Variance := (others => 0.0);

end Ricemath_Spectral_Est.Complex_Types;
