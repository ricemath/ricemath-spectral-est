with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Spectral_Est.Float_Ops
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Fun is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Is_Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Round (X : Real) return Real
   is (Real'Rounding (X));

   function Sqrt (X : Real) return Real
   is (Fun.Sqrt (X));

   function Cos (X : Real) return Real
   is (Fun.Cos (X));

   function Ln (X : Real) return Real
   is (Fun.Log (X));

   function Exp (X : Real) return Real
   is (Fun.Exp (X));

   procedure Sin_Cos (X : Real; Sin, Cos : out Real) is
   begin
      Sin := Fun.Sin (X);
      Cos := Fun.Cos (X);
   end Sin_Cos;

   function Atan2 (Y, X : Real) return Real
   is (Fun.Arctan (Y, X));

   function Hypot (X, Y : Real) return Real
   is (Fun.Sqrt (X * X + Y * Y));

end Ricemath_Spectral_Est.Float_Ops;
