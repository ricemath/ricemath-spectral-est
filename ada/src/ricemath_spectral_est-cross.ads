--  Periodogram, cross power spectral density, coherence and transfer
--  function of two real signals (port of src/cross.rs).
--  Each subprogram sets Result to Ok, or to the error of the Rust function.
--
--  The segments, windows, detrending and scaling are those of the Welch
--  package. The kernel is exp (-2 pi i j k / n). X is conjugated:
--  Pxy = mean (conj (X) * Y). A Y that is X delayed by d samples has the
--  phase -2 pi k d / n. Sums use Long_Float. Out has n / 2 + 1 places and
--  Count is the number of segments. A buffer may be longer than needed.
--  Scratch holds Scratch_Len (n) places (2 * n for Long_Float, 6 * n for
--  Float); Periodogram needs n more.

with Ricemath_Spectral_Est.Complex_Types;

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
   with package Complex_Pkg is new Ricemath_Spectral_Est.Complex_Types (Real);
   type Complex_Array is array (Natural range <>) of Complex_Pkg.Complex;
package Ricemath_Spectral_Est.Cross with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  The places of Scratch that the subprograms need for segments of
   --  length N.
   function Scratch_Len (N : Natural) return Natural;

   --  The power spectrum of one segment: X'Length must equal
   --  Window'Length. The result is Welch with no overlap. Scratch needs
   --  N places more than Scratch_Len (N).
   --  Errors: x (length differs from the window) and those of Welch.
   procedure Periodogram
     (X       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Scaling : Ricemath_Spectral_Est.Scaling;
      Detrend : Ricemath_Spectral_Est.Detrend;
      Power   : in out Real_Array;
      Scratch : in out Real_Array;
      Result  : out Outcome);

   --  Out (k) = mean over the segments of conj (X_k) * Y_k, one-sided.
   --  Units: unit of X times unit of Y per hertz (Density), or without
   --  "per hertz" (Spectrum).
   --  Errors: those of Welch for x, rate, window and overlap; y (length
   --  differs from x, or a value not finite); out and scratch (too
   --  short); overflow in welch.
   procedure Cross_Spectrum
     (X       : Real_Array;
      Y       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Output  : in out Complex_Array;
      Scratch : in out Real_Array;
      Count   : out Natural;
      Result  : out Outcome);

   --  Out (k) = |Pxy| ** 2 / (Pxx * Pyy), from 0 to 1, no unit. A bin
   --  with zero Pxx or Pyy gives 0.
   --  Errors: those of Cross_Spectrum, and x (fewer than two segments).
   procedure Coherence
     (X       : Real_Array;
      Y       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Output  : in out Real_Array;
      Scratch : in out Real_Array;
      Count   : out Natural;
      Result  : out Outcome);

   --  H1 = Pxy / Pxx. Unit of Y over unit of X. A bin with zero Pxx gives
   --  0. Errors: those of Cross_Spectrum.
   procedure Transfer_H1
     (X       : Real_Array;
      Y       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Output  : in out Complex_Array;
      Scratch : in out Real_Array;
      Count   : out Natural;
      Result  : out Outcome);

   --  H2 = Pyy / conj (Pxy). The phase has the sign of H1. A bin with zero
   --  Pxy gives 0. Errors: those of Cross_Spectrum.
   procedure Transfer_H2
     (X       : Real_Array;
      Y       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Output  : in out Complex_Array;
      Scratch : in out Real_Array;
      Count   : out Natural;
      Result  : out Outcome);

end Ricemath_Spectral_Est.Cross;
