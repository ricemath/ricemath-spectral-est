--  Kaiser and Slepian tapers, and window figures (port of src/taper.rs).
--  Each subprogram sets Result to Ok, or to the error of the Rust function.
--  A buffer index starts at the 'First of its array.

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
package Ricemath_Spectral_Est.Taper with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  Kaiser window of Out_Buf'Length points:
   --  w(i) = I0 (beta * sqrt (1 - r * r)) / I0 (beta), r = 2 i / (n - 1) - 1.
   --  Units: none. Errors: Beta not finite or negative (beta); an empty
   --  buffer (out). The buffer is unchanged on an error.
   procedure Kaiser
     (Beta : Real; Out_Buf : in out Real_Array; Result : out Outcome);

   --  Coherent gain of a window: sum (w) / n. Units: those of the window.
   --  Errors: an empty window, or a value not finite (window).
   procedure Coherent_Gain
     (Window : Real_Array; Value : out Real; Result : out Outcome);

   --  Noise bandwidth in bins: n * sum (w * w) / sum (w) ** 2.
   --  Units: bins. Errors: an empty window, a value not finite, or a zero
   --  sum (window); a result that is not finite (overflow, noise_bandwidth).
   procedure Noise_Bandwidth
     (Window : Real_Array; Value : out Real; Result : out Outcome);

   --  Count Slepian tapers (DPSS) of length n = Out_Buf'Length / Count, one
   --  after the other, each with sum of squares 1, and their energy ratios
   --  (the share of energy inside the half bandwidth, in 0 .. 1).
   --  Half_Bandwidth is in bins (the product of time and half bandwidth).
   --  Work needs 3 * n values. Errors: count (zero, or above n); out (length
   --  not Count times a positive length); half_bandwidth (not finite, or not
   --  in 0 .. n / 2 exclusive); ratios and work (too short, a length error);
   --  overflow in dpss.
   procedure Dpss
     (Half_Bandwidth : Real;
      Count          : Natural;
      Out_Buf        : in out Real_Array;
      Ratios         : in out Real_Array;
      Work           : in out F64_Array;
      Result         : out Outcome);

end Ricemath_Spectral_Est.Taper;
