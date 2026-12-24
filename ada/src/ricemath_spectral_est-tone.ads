--  The frequency of tones to better than one bin (port of src/tone.rs).
--  Each subprogram sets Result to Ok, or to the error of the Rust function.
--  All sums use Long_Float. Work holds the windowed samples and needs at
--  least X'Length places; its first X'Length places are used.

with Ricemath_Spectral_Est.Complex_Types;

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
   with package CT is new Ricemath_Spectral_Est.Complex_Types (Real);
   type Complex_Array is array (Natural range <>) of CT.Complex;
package Ricemath_Spectral_Est.Tone with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  Frequency of the strongest tone of X: a periodic Hann window
   --  h(j) = 0.5 - 0.5 cos (2 pi j / n), the largest bin of the transform,
   --  then Newton steps on the squared size of the windowed transform.
   --  Units: cycles per sample, in -0.5 .. 0.5.
   --  Errors: x (fewer than 4 samples, a value not finite, or all zero);
   --  work (too short).
   procedure Tone_Frequency
     (X      : Complex_Array;
      Work   : in out Complex_Array;
      Value  : out Real;
      Result : out Outcome);

   --  The same frequency and its standard uncertainty by the first
   --  derivative: u = sqrt (sum (su * gu) ** 2 + (sv * gv) ** 2) / |curve|.
   --  Std_Dev has one value or one for each sample (Re for the real part,
   --  Im for the imaginary part). Units: cycles per sample.
   --  Errors: those of Tone_Frequency; std_dev (length not 1 and not
   --  X'Length, or a value negative or not finite); overflow in
   --  tone_frequency_u.
   procedure Tone_Frequency_U
     (X           : Complex_Array;
      Std_Dev     : Complex_Array;
      Work        : in out Complex_Array;
      Value       : out Real;
      Uncertainty : out Real;
      Result      : out Outcome);

   --  The Count strongest tones, strongest first, in Out_Buf: each step
   --  finds the peak as Tone_Frequency does and removes the tone by its
   --  windowed projection. Units: cycles per sample. Errors: those of
   --  Tone_Frequency; count (zero); out (fewer than Count places). After an
   --  error the first places of Out_Buf can hold the tones found so far.
   procedure Naff
     (X       : Complex_Array;
      Count   : Natural;
      Out_Buf : in out Real_Array;
      Work    : in out Complex_Array;
      Result  : out Outcome);

end Ricemath_Spectral_Est.Tone;
