with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Spectral_Est.Float_Ops;

package body Ricemath_Spectral_Est.Frames with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Ops is new Ricemath_Spectral_Est.Float_Ops (Real);
   package Long_Ops is new Ricemath_Spectral_Est.Float_Ops (Long_Float);
   package Fun is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Tau : constant Long_Float := 2.0 * Ada.Numerics.Pi;

   function D (V : Real) return Long_Float renames Ops.To_F64;

   function Is_Pow2 (N : Natural) return Boolean is
      P : Long_Long_Integer := 1;
   begin
      while P < Long_Long_Integer (N) loop
         P := P * 2;
      end loop;
      return P = Long_Long_Integer (N);
   end Is_Pow2;

   --  Checks. Each does nothing when Result already holds an error.

   procedure Buffer
     (Name : String; Needed, Found : Natural; Result : in out Outcome) is
   begin
      if Result.Ok and then Found < Needed then
         Result := Length_Of (Name, Needed, Found);
      end if;
   end Buffer;

   procedure Size (Name : String; N : Natural; Result : in out Outcome) is
   begin
      if Result.Ok and then N = 0 then
         Result := Invalid (Name, "length must be in 1..=u32::MAX");
      end if;
   end Size;

   procedure Samples
     (Name : String; X : Real_Array; Result : in out Outcome) is
   begin
      if Result.Ok and then not (for all V of X => Ops.Is_Finite (V)) then
         Result := Invalid (Name, "each value must be finite");
      end if;
   end Samples;

   procedure Window_Hop
     (Window : Real_Array; Hop : Natural; Result : in out Outcome) is
   begin
      Size ("window", Window'Length, Result);
      Samples ("window", Window, Result);
      if Result.Ok and then Hop = 0 then
         Result := Invalid ("hop", "must be positive");
      end if;
   end Window_Hop;

   --  The product N * Factor; an overflow sets the error.
   function Work_Size
     (N, Factor : Natural; Result : in out Outcome) return Natural is
   begin
      if Long_Long_Integer (N) * Long_Long_Integer (Factor)
        > Long_Long_Integer (Natural'Last)
      then
         if Result.Ok then
            Result := Overflow_In ("frames");
         end if;
         return 0;
      end if;
      return N * Factor;
   end Work_Size;

   procedure Layout
     (X       : Real_Array;
      Window  : Real_Array;
      Hop     : Natural;
      Out_Len : Natural;
      Scr_Len : Natural;
      Count   : out Natural;
      Result  : in out Outcome)
   is
      Need : Natural;
   begin
      Count := 0;
      Window_Hop (Window, Hop, Result);
      Buffer ("x", Window'Length, X'Length, Result);
      Samples ("x", X, Result);
      if not Result.Ok then
         return;
      end if;
      Count := 1 + (X'Length - Window'Length) / Hop;
      Need := Work_Size (Count, Window'Length / 2 + 1, Result);
      Buffer ("out", Need, Out_Len, Result);
      Need := Work_Size (Window'Length, 2, Result);
      Buffer ("scratch", Need, Scr_Len, Result);
   end Layout;

   --  Store a complex value; Fail is set when a part is not finite.
   procedure Put
     (Target : out CT.Complex;
      Re, Im : Long_Float;
      Fail   : in out Boolean) is
   begin
      Target := (Re => Ops.From_F64 (Re), Im => Ops.From_F64 (Im));
      if not (Ops.Is_Finite (Target.Re) and then Ops.Is_Finite (Target.Im))
      then
         Fail := True;
      end if;
   end Put;

   procedure Check_Fail (Fail : Boolean; Result : in out Outcome) is
   begin
      if Fail and then Result.Ok then
         Result := Overflow_In ("frames");
      end if;
   end Check_Fail;

   --  The (sine, cosine) of 2 pi (k j mod n) / n, exact at quarter turns.
   function Phase (K, J, N : Natural) return Long_Float_Pair is
      R : constant Long_Long_Integer :=
        (Long_Long_Integer (K) * Long_Long_Integer (J))
        mod Long_Long_Integer (N);
      M : constant Long_Long_Integer := Long_Long_Integer (N);
      S, C : Long_Float;
   begin
      if R = 0 then
         return (0.0, 1.0);
      elsif 2 * R = M then
         return (0.0, -1.0);
      elsif 4 * R = M then
         return (1.0, 0.0);
      elsif 4 * R = 3 * M then
         return (-1.0, 0.0);
      end if;
      Long_Ops.Sin_Cos (Tau * Long_Float (R) / Long_Float (N), S, C);
      return (S, C);
   end Phase;

   procedure Direct
     (Data    : in out Complex_Array;
      Work    : in out Complex_Array;
      Inverse : Boolean;
      Fail    : in out Boolean)
   is
      N      : constant Natural := Data'Length;
      Sign   : constant Long_Float := (if Inverse then 1.0 else -1.0);
      Scale  : constant Long_Float :=
        (if Inverse then 1.0 / Long_Float (N) else 1.0);
      Re, Im : Long_Float;
      P      : Long_Float_Pair;
   begin
      for K in 0 .. N - 1 loop
         Re := 0.0;
         Im := 0.0;
         for J in 0 .. N - 1 loop
            P := Phase (K, J, N);
            declare
               V : constant CT.Complex := Data (Data'First + J);
            begin
               Re := Re + (D (V.Re) * P.C - Sign * D (V.Im) * P.S) * Scale;
               Im := Im + (D (V.Im) * P.C + Sign * D (V.Re) * P.S) * Scale;
            end;
         end loop;
         Put (Work (Work'First + K), Re, Im, Fail);
      end loop;
      for K in 0 .. N - 1 loop
         Data (Data'First + K) := Work (Work'First + K);
      end loop;
   end Direct;

   procedure Butterfly
     (Data    : in out Complex_Array;
      Width   : Positive;
      Inverse : Boolean;
      Fail    : in out Boolean)
   is
      Half  : constant Natural := Width / 2;
      Scale : constant Long_Float := (if Inverse then 0.5 else 1.0);
      Start : Natural := 0;
   begin
      while Start + Width <= Data'Length loop
         for J in 0 .. Half - 1 loop
            declare
               P  : constant Long_Float_Pair := Phase (1, J, Width);
               S  : constant Long_Float := (if Inverse then P.S else -P.S);
               IA : constant Natural := Data'First + Start + J;
               IB : constant Natural := IA + Half;
               A  : constant CT.Complex := Data (IA);
               B  : constant CT.Complex := Data (IB);
               Re : constant Long_Float := D (B.Re) * P.C - D (B.Im) * S;
               Im : constant Long_Float := D (B.Re) * S + D (B.Im) * P.C;
            begin
               Put (Data (IA), (D (A.Re) + Re) * Scale, (D (A.Im) + Im) * Scale, Fail);
               Put (Data (IB), (D (A.Re) - Re) * Scale, (D (A.Im) - Im) * Scale, Fail);
            end;
         end loop;
         Start := Start + Width;
      end loop;
   end Butterfly;

   --  Radix two butterflies, or a direct sum for other lengths.
   procedure Transform
     (Data    : in out Complex_Array;
      Work    : in out Complex_Array;
      Inverse : Boolean;
      Fail    : in out Boolean)
   is
      N     : constant Natural := Data'Length;
      J     : Natural := 0;
      Bit   : Natural;
      Width : Positive := 2;
      Tmp   : CT.Complex;
   begin
      if not Is_Pow2 (N) then
         Direct (Data, Work, Inverse, Fail);
         return;
      end if;
      for I in 1 .. N - 1 loop
         Bit := N / 2;
         while (J / Bit) mod 2 = 1 loop
            J := J - Bit;
            Bit := Bit / 2;
         end loop;
         J := J + Bit;
         if I < J then
            Tmp := Data (Data'First + I);
            Data (Data'First + I) := Data (Data'First + J);
            Data (Data'First + J) := Tmp;
         end if;
      end loop;
      while Width <= N loop
         Butterfly (Data, Width, Inverse, Fail);
         exit when Width = N;
         Width := Width * 2;
      end loop;
   end Transform;

   procedure Stft
     (X       : Real_Array;
      Window  : Real_Array;
      Hop     : Natural;
      Out_Buf : in out Complex_Array;
      Scratch : in out Complex_Array;
      Count   : out Natural;
      Result  : out Outcome)
   is
      N    : constant Natural := Window'Length;
      Bins : constant Natural := N / 2 + 1;
      Fail : Boolean := False;
   begin
      Result := (Ok => True);
      Layout (X, Window, Hop, Out_Buf'Length, Scratch'Length, Count, Result);
      if not Result.Ok then
         return;
      end if;
      declare
         Data : Complex_Array renames Scratch (Scratch'First .. Scratch'First + N - 1);
         Work : Complex_Array renames
           Scratch (Scratch'First + N .. Scratch'First + 2 * N - 1);
      begin
         for Frame in 0 .. Count - 1 loop
            for J in 0 .. N - 1 loop
               Put (Data (Data'First + J),
                    D (X (X'First + Frame * Hop + J)) * D (Window (Window'First + J)),
                    0.0, Fail);
            end loop;
            Transform (Data, Work, False, Fail);
            for K in 0 .. Bins - 1 loop
               Out_Buf (Out_Buf'First + Frame * Bins + K) := Data (Data'First + K);
            end loop;
            Check_Fail (Fail, Result);
            exit when not Result.Ok;
         end loop;
      end;
   end Stft;
