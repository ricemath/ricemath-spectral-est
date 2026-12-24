--  Multitaper spectra after Thomson (1982), port of src/multitaper.rs.
--  Each subprogram sets Result to Ok, or to the error of the Rust function.
--  Output buffers may be longer than needed; the first bins are written.
--  The scratch needs Count * (N + 4) + 5 * N values, N the sample count.

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
package Ricemath_Spectral_Est.Multitaper with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  The taper set: half bandwidth in bins, and the number of tapers.
   type Tapers is record
      Half_Bandwidth : Real;
      Count          : Natural;
   end record;

   --  Equal-weight spectrum: the mean of the Count tapered periodograms,
   --  |sum x(j) h(j) exp (-2 pi i k j / n)| ** 2 / rate, for bins
   --  k = 0 .. n / 2. Units: sample unit squared per hertz.
   --  Errors: rate (not finite or not positive); x (empty, or a value not
   --  finite); tapers (count not in 1 .. n, or half bandwidth not in
   --  0 .. n / 2); power and scratch (too short, a length error); overflow.
   procedure Multitaper
     (X       : Real_Array;
      Rate    : Real;
      Set     : Tapers;
      Power   : in out Real_Array;
      Scratch : in out F64_Array;
      Result  : out Outcome);

   --  The same with the adaptive weights of Thomson (1982), found by
   --  iteration. Units and errors as Multitaper.
   procedure Multitaper_Adaptive
     (X       : Real_Array;
      Rate    : Real;
      Set     : Tapers;
      Power   : in out Real_Array;
      Scratch : in out F64_Array;
      Result  : out Outcome);

   --  Thomson F statistic of a line at each bin k = 0 .. n / 2:
   --  (count - 1) |mu|**2 sum (s) / sum of the residual energies. No unit.
   --  Errors as Multitaper; tapers also needs Count of at least 2;
   --  the F buffer too short is a length error (f).
   procedure Multitaper_F_Test
     (X       : Real_Array;
      Rate    : Real;
      Set     : Tapers;
      F       : in out Real_Array;
      Scratch : in out F64_Array;
      Result  : out Outcome);

   --  The spectrum with its uncertainty. Std_Dev holds one standard
   --  uncertainty per sample, or one value for all, in the sample unit.
   --  Power_Std is the standard uncertainty of the power (unit as power),
   --  Bias the expected bias from the sample noise (unit as power), and
   --  Dof the degrees of freedom (no unit). The power has the bits of the
   --  plain function. Errors as Multitaper; std_dev (a length other than 1
   --  or n, or a value not finite or negative); uncertainty.std_dev,
   --  uncertainty.bias and uncertainty.degrees_of_freedom (too short).
   procedure Multitaper_U
     (X         : Real_Array;
      Std_Dev   : Real_Array;
      Rate      : Real;
      Set       : Tapers;
      Mode      : Weighting;
      Power     : in out Real_Array;
      Power_Std : in out Real_Array;
      Bias      : in out Real_Array;
      Dof       : in out Real_Array;
      Scratch   : in out F64_Array;
      Result    : out Outcome);

end Ricemath_Spectral_Est.Multitaper;
