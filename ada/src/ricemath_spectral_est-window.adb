with Ada.Numerics;
with Ricemath_Spectral_Est.Float_Ops;

package body Ricemath_Spectral_Est.Window
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package LF is new Ricemath_Spectral_Est.Float_Ops (Long_Float);
   package RO is new Ricemath_Spectral_Est.Float_Ops (Real);

   Tau : constant Long_Float := 2.0 * Long_Float (Ada.Numerics.Pi);

   type Term_Array is array (Positive range <>) of Long_Float;

   --  The size of each cosine term; the signs change from term to term.
   function Terms (Kind : Ricemath_Spectral_Est.Cosine_Window) return Term_Array
   is (case Kind is
         when Rectangular     => [1.0],
         when Hann            => [0.5, 0.5],
         when Hamming         => [0.54, 0.46],
         when Blackman        => [0.42, 0.5, 0.08],
         when Blackman_Harris => [0.35875, 0.48829, 0.14128, 0.01168],
         when Flat_Top        =>
           [0.21557895, 0.41663158, 0.277263158, 0.083578947, 0.006947368]);

   procedure Cosine_Window
     (Kind    : Ricemath_Spectral_Est.Cosine_Window;
      Form    : Symmetry;
      Out_Buf : in out Real_Array;
      Result  : out Outcome)
   is
      N      : constant Natural := Out_Buf'Length;
      Period : constant Natural :=
        (if N = 0 then 0 elsif Form = Symmetric then N - 1 else N);
      A      : constant Term_Array := Terms (Kind);
   begin
      if N = 0 then
         Result := Length_Of ("out", 1, 0);
         return;
      end if;
      Result := (Ok => True);
      for I in 0 .. N - 1 loop
         declare
            --  The distance from the middle keeps both halves equal and
            --  the angle small.
            From_Middle : constant Natural := abs (2 * I - Period);
            Turns       : constant Long_Float :=
              Long_Float (From_Middle)
              / (2.0 * Long_Float (Natural'Max (Period, 1)));
            Sum         : Long_Float := 0.0;
         begin
            for J in A'Range loop
               Sum :=
                 Sum + A (J) * LF.Cos (Tau * Long_Float (J - 1) * Turns);
            end loop;
            Out_Buf (Out_Buf'First + I) :=
              RO.From_F64 (if N = 1 then 1.0 else Sum);
         end;
      end loop;
   end Cosine_Window;

end Ricemath_Spectral_Est.Window;
