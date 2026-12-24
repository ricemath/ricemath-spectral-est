--  Whole-frame Fourier transforms and periodic analytic signals (port of
--  src/frames.rs). Each subprogram sets Result to Ok, or to the error of
--  the Rust function. Sums use Long_Float. A buffer may be longer than
--  needed; the first places are used. Scratch holds 2 * n complex places
--  (3 * n for Analytic_Signal_U), n the window or signal length.

with Ricemath_Spectral_Est.Complex_Types;

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
   with package CT is new Ricemath_Spectral_Est.Complex_Types (Real);
   type Complex_Array is array (Natural range <>) of CT.Complex;
   type Variance_Array is array (Natural range <>) of CT.Complex_Variance;
package Ricemath_Spectral_Est.Frames with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  Short-time transform: frame f holds the one-sided transform
   --  sum x (f * hop + j) w (j) exp (-2 pi i k j / n), k = 0 .. n / 2,
   --  n = Window'Length. Count is the number of frames,
   --  1 + (X'Length - n) / hop. Units: those of X times those of the window.
   --  Errors: window (empty, or a value not finite); hop (zero); x (shorter
   --  than the window, or a value not finite); out and scratch (too short);
   --  overflow in frames.
   procedure Stft
     (X       : Real_Array;
      Window  : Real_Array;
      Hop     : Natural;
      Out_Buf : in out Complex_Array;
      Scratch : in out Complex_Array;
      Count   : out Natural;
      Result  : out Outcome);

   --  The inverse: the least-squares overlap-add
   --  sum (w * ifft (frame)) / sum (w * w), for the covered samples
   --  (Count - 1) * hop + n. Units: those of the frames over the window.
   --  Errors: window and hop as Stft; x (not whole one-sided frames, or a
   --  part not finite); hop (leaves samples without a frame); out and
   --  scratch (too short); window (a sample with zero weight); overflow.
   procedure Istft
     (X       : Complex_Array;
      Window  : Real_Array;
      Hop     : Natural;
      Out_Buf : in out Real_Array;
      Scratch : in out Complex_Array;
      Covered : out Natural;
      Result  : out Outcome);

   --  Stft with the variance of each bin: for the bin k of the squared
   --  window sum, var re = (t + re (F (s * s * w * w))) / 2, var im =
   --  (t - re (...)) / 2, covariance = im (...) / 2, where t = sum (s * w)
   --  squared. Std_Dev has one value or one for each sample.
   --  Errors: those of Stft; std_dev (length not 1 and not X'Length, or a
   --  value negative or not finite); variance (too short).
   procedure Stft_U
     (X        : Real_Array;
      Std_Dev  : Real_Array;
      Window   : Real_Array;
      Hop      : Natural;
      Out_Buf  : in out Complex_Array;
      Variance : in out Variance_Array;
      Scratch  : in out Complex_Array;
      Count    : out Natural;
      Result   : out Outcome);

   --  The periodic analytic signal x + i H (x): the spectrum is doubled for
   --  0 < k < n / 2 and zeroed above, then inverted. The imaginary part is
   --  the Hilbert transform. Errors: x (empty, or a value not finite); out
   --  and scratch (too short); overflow in frames.
   procedure Analytic_Signal
     (X       : Real_Array;
      Out_Buf : in out Complex_Array;
      Scratch : in out Complex_Array;
      Result  : out Outcome);

   --  The analytic signal with the variance of each output: the real part
   --  has variance s * s; the imaginary part has the variance of the
   --  circular convolution of s * s with the squared Hilbert kernel, and the
   --  covariance is zero. Errors: those of Analytic_Signal; std_dev as
   --  Stft_U; variance (too short).
   procedure Analytic_Signal_U
     (X        : Real_Array;
      Std_Dev  : Real_Array;
      Out_Buf  : in out Complex_Array;
      Variance : in out Variance_Array;
      Scratch  : in out Complex_Array;
      Result   : out Outcome);

end Ricemath_Spectral_Est.Frames;
