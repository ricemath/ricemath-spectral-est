--  The float operations of the Rust Float trait, built on the Ada
--  elementary functions.

generic
   type Real is digits <>;
package Ricemath_Spectral_Est.Float_Ops with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   Epsilon : constant Real := 2.0 ** (1 - Real'Machine_Mantissa);

   --  The value nearest to V.
   function From_F64 (V : Long_Float) return Real;

   --  The value as Long_Float (exact).
   function To_F64 (X : Real) return Long_Float;

   --  True when the value is neither infinite nor NaN.
   function Is_Finite (X : Real) return Boolean;

   --  The nearest integer, a tie away from 0.
   function Round (X : Real) return Real;

   function Sqrt (X : Real) return Real;

   function Cos (X : Real) return Real;

   function Ln (X : Real) return Real;

   function Exp (X : Real) return Real;

   procedure Sin_Cos (X : Real; Sin, Cos : out Real);

   --  The angle of the point (X, Y).
   function Atan2 (Y, X : Real) return Real;

   --  The square root of X * X + Y * Y.
   function Hypot (X, Y : Real) return Real;

end Ricemath_Spectral_Est.Float_Ops;
