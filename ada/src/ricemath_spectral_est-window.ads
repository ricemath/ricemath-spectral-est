--  Windows that are a short sum of cosines (port of src/window.rs).
--  Each subprogram sets Result to Ok, or to the error of the Rust function.

generic
   type Real is digits <>;
   type Real_Array is array (Natural range <>) of Real;
package Ricemath_Spectral_Est.Window with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  Fills Out_Buf with a window made from a short sum of cosines.
   --  Formula: w (i) = sum over j of (-1) ** j * a (j) * cos (2 pi j i / m),
   --  where m is Out_Buf'Length - 1 (Symmetric) or Out_Buf'Length
   --  (Periodic). A window of one point is 1. The two halves have the same
   --  bits. Units: none.
   --  Errors: out (length) when Out_Buf is empty. The buffer is unchanged
   --  on an error.
   procedure Cosine_Window
     (Kind    : Ricemath_Spectral_Est.Cosine_Window;
      Form    : Symmetry;
      Out_Buf : in out Real_Array;
      Result  : out Outcome);

end Ricemath_Spectral_Est.Window;
