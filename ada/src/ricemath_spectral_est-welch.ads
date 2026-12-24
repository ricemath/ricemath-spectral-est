--  One-sided mean periodograms and their uncertainty (port of src/welch.rs).
--  Each subprogram sets Result to Ok, or to the error of the Rust function.
--
--  The segments have the length n = Window'Length and the hop
--  n - Overlap. Each segment is optionally made zero-mean, weighted by the
--  window and transformed; the squared magnitudes are averaged over the
--  segments. Sums use Long_Float. A buffer may be longer than needed; the
--  first places are used. Scratch holds a table of sin and cos of 2 pi r / n
--  (2 * n places for Long_Float, 6 * n for Float) after the n places of the
--  segment frame.

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
package Ricemath_Spectral_Est.Welch with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  The state of a streamed estimate. The caller passes the same Window,
   --  Power and Scratch buffers to each call and does not change them
   --  between calls.
   type Welch_State is private;

   --  Starts a streamed estimate and clears Power (the first n / 2 + 1
   --  places).
   --  Formula: the density denominator is rate * sum (w * w), the spectrum
   --  denominator is sum (w) ** 2.
   --  Units: Rate in samples per unit of time; Window has no unit.
   --  Errors: rate (not finite, or not above 0); window (empty, a value
   --  not finite, or a zero or not finite normalization); overlap (not
   --  below the window length); power and scratch (too short); overflow
   --  in welch.
   procedure Start
     (State   : out Welch_State;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Power   : in out Real_Array;
      Scratch : in out Real_Array;
      Result  : out Outcome);

   --  Adds samples; a segment is added each time the frame is full.
   --  Formula: power (k) += |sum (x (j) - mean) w (j) exp (-2 pi i k j / n)|
   --  squared. Units: those of X squared, per unit of Rate.
   --  Errors: x (a value not finite); overflow in welch (a sum not finite).
   procedure Push
     (State   : in out Welch_State;
      X       : Real_Array;
      Window  : Real_Array;
      Power   : in out Real_Array;
      Scratch : in out Real_Array;
      Result  : out Outcome);

   --  Ends the estimate: Power (k) = sum / segments * side (k) /
   --  denominator, where side is 1 for k = 0 and the Nyquist bin, else 2.
   --  Count is the number of segments. Units: those of X squared per
   --  unit of frequency (Density), or those of X squared (Spectrum).
   --  Errors: x (no complete segment); overflow in welch.
   procedure Finish
     (State  : in out Welch_State;
      Power  : in out Real_Array;
      Count  : out Natural;
      Result : out Outcome);

   --  The one-sided mean periodogram of X in one call.
   --  Formula and units: as Start, Push and Finish. Power (k) is at the
   --  frequency k * Rate / n.
   --  Errors: those of Start; x (shorter than the window, or a value not
   --  finite); overflow in welch. On an error Power may hold part sums.
   procedure Welch
     (X       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Power   : in out Real_Array;
      Scratch : in out Real_Array;
      Result  : out Outcome);

   --  The periodogram with the uncertainty of each bin. U_Std_Dev is the
   --  first-order standard deviation, U_Bias the expected bias from the
   --  sample noise, and U_Dof the degrees of freedom tr (A) ** 2 /
   --  tr (A ** 2) of the quadratic form. Std_Dev has one value or one for
   --  each sample, in the units of X. Scratch holds x'Length + 2 * n places
   --  and the table.
   --  Errors: those of Welch; std_dev (length not 1 and not X'Length, or a
   --  value negative or not finite); uncertainty.std_dev, uncertainty.bias
   --  and uncertainty.degrees_of_freedom (too short); scratch (too short);
   --  overflow in welch.
   procedure Welch_U
     (X          : Real_Array;
      Std_Dev    : Real_Array;
      Rate       : Real;
      Window     : Real_Array;
      Options    : Welch_Options;
      Power      : in out Real_Array;
      U_Std_Dev  : in out Real_Array;
      U_Bias     : in out Real_Array;
      U_Dof      : in out Real_Array;
      Scratch    : in out Real_Array;
      Result     : out Outcome);

private

   type Welch_State is record
      Options     : Welch_Options;
      N           : Natural := 1;
      Filled      : Natural := 0;
      Segments    : Natural := 0;
      Denominator : Long_Float := 1.0;
   end record;

end Ricemath_Spectral_Est.Welch;
