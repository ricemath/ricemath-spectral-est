--  Private non-uniform transform for the fast Lomb-Scargle method (port of
--  src/spread.rs). It spreads weighted samples on a periodic grid with
--  12-point Lagrange weights and then applies a radix-2 FFT.

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
package Ricemath_Spectral_Est.Spread with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  Grid points for each output frequency.
   Oversample : constant := 32;

   --  The grid length for Count output frequencies: a power of two, at
   --  least Oversample * Count and at least 64.
   --  Errors: overflow in lomb_scargle_fast when the length does not fit.
   procedure Grid_Len
     (Count : Natural; Len : out Natural; Result : out Outcome);

   --  A real coefficient for each sample.
   type Coefficient is access function (J : Natural) return Long_Float;

   --  Z (k) = sum_j c (j) exp (2 pi i (g0 + k dg) t (j)) for k below the
   --  length of Out_Re. T0 is the smallest time. Gre and Gim are workspace
   --  of equal power-of-two length m with m >= Oversample * Out_Re'Length.
   --  Out_Re and Out_Im have equal length.
   procedure Transform
     (T      : Real_Array;
      T0     : Long_Float;
      Coeff  : not null access function (J : Natural) return Long_Float;
      G0, Dg : Long_Float;
      Gre    : in out F64_Array;
      Gim    : in out F64_Array;
      Out_Re : in out F64_Array;
      Out_Im : in out F64_Array);

end Ricemath_Spectral_Est.Spread;
