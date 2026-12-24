with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Spectral_Est.Float_Ops;

package body Ricemath_Spectral_Est.Frames
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Ops is new Ricemath_Spectral_Est.Float_Ops (Real);
   package Long_Ops is new Ricemath_Spectral_Est.Float_Ops (Long_Float);
   package Fun is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Tau : constant Long_Float := 2.0 * Ada.Numerics.Pi;

   type Long_Float_Pair is record
      S, C : Long_Float;
   end record;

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

   procedure Samples (Name : String; X : Real_Array; Result : in out Outcome)
   is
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
     (Target : out CT.Complex; Re, Im : Long_Float; Fail : in out Boolean) is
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
      R    : constant Long_Long_Integer :=
        (Long_Long_Integer (K) * Long_Long_Integer (J))
        mod Long_Long_Integer (N);
      M    : constant Long_Long_Integer := Long_Long_Integer (N);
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
               Put
                 (Data (IA),
                  (D (A.Re) + Re) * Scale,
                  (D (A.Im) + Im) * Scale,
                  Fail);
               Put
                 (Data (IB),
                  (D (A.Re) - Re) * Scale,
                  (D (A.Im) - Im) * Scale,
                  Fail);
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
         Data : Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + N - 1);
         Work : Complex_Array renames
           Scratch (Scratch'First + N .. Scratch'First + 2 * N - 1);
      begin
         for Frame in 0 .. Count - 1 loop
            for J in 0 .. N - 1 loop
               Put
                 (Data (Data'First + J),
                  D (X (X'First + Frame * Hop + J))
                  * D (Window (Window'First + J)),
                  0.0,
                  Fail);
            end loop;
            Transform (Data, Work, False, Fail);
            for K in 0 .. Bins - 1 loop
               Out_Buf (Out_Buf'First + Frame * Bins + K) :=
                 Data (Data'First + K);
            end loop;
            Check_Fail (Fail, Result);
            exit when not Result.Ok;
         end loop;
      end;
   end Stft;

   --  The sum of the squared window values that cover sample I.
   function Weight
     (Window : Real_Array; Hop, Count, I : Natural) return Long_Float
   is
      Past  : constant Long_Long_Integer :=
        Long_Long_Integer'Max
          (0, Long_Long_Integer (I) + 1 - Long_Long_Integer (Window'Length));
      First : constant Long_Long_Integer :=
        (Past + Long_Long_Integer (Hop) - 1) / Long_Long_Integer (Hop);
      Last  : constant Long_Long_Integer :=
        Long_Long_Integer'Min
          (Long_Long_Integer (I / Hop), Long_Long_Integer (Count - 1));
      Sum   : Long_Float := 0.0;
      Index : Long_Long_Integer;
   begin
      for Frame in First .. Last loop
         Index := Long_Long_Integer (I) - Frame * Long_Long_Integer (Hop);
         if Index < Long_Long_Integer (Window'Length) then
            declare
               W : constant Long_Float :=
                 D (Window (Window'First + Natural (Index)));
            begin
               Sum := Sum + W * W;
            end;
         end if;
      end loop;
      return Sum;
   end Weight;

   procedure Inverse_Layout
     (X       : Complex_Array;
      Window  : Real_Array;
      Hop     : Natural;
      Out_Len : Natural;
      Scr_Len : Natural;
      Count   : out Natural;
      Covered : out Natural;
      Result  : in out Outcome)
   is
      N    : constant Natural := Window'Length;
      Bins : constant Natural := N / 2 + 1;
      W    : Long_Float;
      Need : Long_Long_Integer;
   begin
      Count := 0;
      Covered := 0;
      Window_Hop (Window, Hop, Result);
      if not Result.Ok then
         return;
      end if;
      if X'Length = 0 or else X'Length mod Bins /= 0 then
         Result := Invalid ("x", "must contain whole one-sided frames");
      elsif not (for all V of X =>
                   Ops.Is_Finite (V.Re) and then Ops.Is_Finite (V.Im))
      then
         Result := Invalid ("x", "each part must be finite");
      elsif Hop > N and then X'Length > Bins then
         Result := Invalid ("hop", "leaves samples without a frame");
      end if;
      if not Result.Ok then
         return;
      end if;
      Count := X'Length / Bins;
      Need :=
        Long_Long_Integer (Count - 1)
        * Long_Long_Integer (Hop)
        + Long_Long_Integer (N);
      if Need > Long_Long_Integer (Natural'Last) then
         Result := Overflow_In ("frames");
         return;
      end if;
      Covered := Natural (Need);
      Buffer ("out", Covered, Out_Len, Result);
      Buffer ("scratch", Work_Size (N, 2, Result), Scr_Len, Result);
      for I in 0 .. Covered - 1 loop
         exit when not Result.Ok;
         W := Weight (Window, Hop, Count, I);
         if W = 0.0 then
            Result :=
              Invalid
                ("window", "window and hop leave a sample with zero weight");
         elsif not Long_Ops.Is_Finite (W) then
            Result := Overflow_In ("frames");
         end if;
      end loop;
   end Inverse_Layout;

   --  Rebuild the full spectrum of a one-sided frame.
   procedure Inverse_Frame
     (Frame : Complex_Array;
      Data  : in out Complex_Array;
      Fail  : in out Boolean)
   is
      N : constant Natural := Data'Length;
   begin
      for K in 0 .. N - 1 loop
         declare
            Z  : constant CT.Complex :=
              Frame (Frame'First + (if K <= N / 2 then K else N - K));
            Im : constant Long_Float :=
              (if K = 0 or else (N mod 2 = 0 and then K = N / 2)
               then 0.0
               elsif K > N / 2
               then -D (Z.Im)
               else D (Z.Im));
         begin
            Put (Data (Data'First + K), D (Z.Re), Im, Fail);
         end;
      end loop;
   end Inverse_Frame;

   procedure Istft
     (X       : Complex_Array;
      Window  : Real_Array;
      Hop     : Natural;
      Out_Buf : in out Real_Array;
      Scratch : in out Complex_Array;
      Covered : out Natural;
      Result  : out Outcome)
   is
      N     : constant Natural := Window'Length;
      Bins  : constant Natural := N / 2 + 1;
      Count : Natural;
      Fail  : Boolean := False;
   begin
      Result := (Ok => True);
      Inverse_Layout
        (X,
         Window,
         Hop,
         Out_Buf'Length,
         Scratch'Length,
         Count,
         Covered,
         Result);
      if not Result.Ok then
         Covered := 0;
         return;
      end if;
      for I in 0 .. Covered - 1 loop
         Out_Buf (Out_Buf'First + I) := 0.0;
      end loop;
      declare
         Data : Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + N - 1);
         Work : Complex_Array renames
           Scratch (Scratch'First + N .. Scratch'First + 2 * N - 1);
      begin
         for Index in 0 .. Count - 1 loop
            Inverse_Frame
              (X (X'First + Index * Bins .. X'First + Index * Bins + Bins - 1),
               Data,
               Fail);
            Transform (Data, Work, True, Fail);
            for J in 0 .. N - 1 loop
               declare
                  Pos : constant Natural := Out_Buf'First + Index * Hop + J;
                  V   : constant Long_Float := D (Out_Buf (Pos));
                  Z   : constant Long_Float := D (Data (Data'First + J).Re);
                  Q   : constant Long_Float :=
                    V
                    + Z
                      * D (Window (Window'First + J))
                      / Weight (Window, Hop, Count, Index * Hop + J);
               begin
                  Out_Buf (Pos) := Ops.From_F64 (Q);
                  if not Ops.Is_Finite (Out_Buf (Pos)) then
                     Fail := True;
                  end if;
               end;
            end loop;
            Check_Fail (Fail, Result);
            if not Result.Ok then
               Covered := 0;
               return;
            end if;
         end loop;
      end;
   end Istft;

   procedure Noise (Std_Dev : Real_Array; N : Natural; Result : in out Outcome)
   is
   begin
      if Std_Dev'Length /= 1 and then Std_Dev'Length /= N then
         Result := Length_Of ("std_dev", N, Std_Dev'Length);
      elsif not (for all V of Std_Dev => Ops.Is_Finite (V) and then V >= 0.0)
      then
         Result :=
           Invalid ("std_dev", "each value must be finite and nonnegative");
      end if;
   end Noise;

   function Sigma (Std_Dev : Real_Array; J : Natural) return Long_Float
   is (D (Std_Dev (Std_Dev'First + (if Std_Dev'Length = 1 then 0 else J))));

   procedure Fill_Variance
     (Data   : Complex_Array;
      Target : in out Variance_Array;
      Total  : Long_Float;
      Fail   : in out Boolean)
   is
      N : constant Natural := Data'Length;
   begin
      for K in 0 .. Target'Length - 1 loop
         declare
            Index    : constant Natural := (if K * 2 = N then 0 else K * 2);
            V        : constant CT.Complex := Data (Data'First + Index);
            Endpoint : constant Boolean :=
              K = 0 or else (N mod 2 = 0 and then K = N / 2);
            Re       : constant Long_Float :=
              (if Endpoint
               then Total
               else Long_Float'Max ((Total + D (V.Re)) / 2.0, 0.0));
            Im       : constant Long_Float :=
              (if Endpoint
               then 0.0
               else Long_Float'Max ((Total + (-D (V.Re))) / 2.0, 0.0));
            Cov      : constant Long_Float :=
              (if Endpoint then 0.0 else 0.5 * D (V.Im));
            T        : CT.Complex_Variance renames Target (Target'First + K);
         begin
            T :=
              (Re         => Ops.From_F64 (Re),
               Im         => Ops.From_F64 (Im),
               Covariance => Ops.From_F64 (Cov));
            if not (Ops.Is_Finite (T.Re)
                    and then Ops.Is_Finite (T.Im)
                    and then Ops.Is_Finite (T.Covariance))
            then
               Fail := True;
            end if;
         end;
      end loop;
   end Fill_Variance;

   procedure Stft_U
     (X        : Real_Array;
      Std_Dev  : Real_Array;
      Window   : Real_Array;
      Hop      : Natural;
      Out_Buf  : in out Complex_Array;
      Variance : in out Variance_Array;
      Scratch  : in out Complex_Array;
      Count    : out Natural;
      Result   : out Outcome)
   is
      N     : constant Natural := Window'Length;
      Bins  : constant Natural := N / 2 + 1;
      Fail  : Boolean := False;
      Total : Long_Float;
   begin
      Result := (Ok => True);
      Noise (Std_Dev, X'Length, Result);
      Layout (X, Window, Hop, Out_Buf'Length, Scratch'Length, Count, Result);
      if not Result.Ok then
         return;
      end if;
      Buffer
        ("variance", Work_Size (Count, Bins, Result), Variance'Length, Result);
      if not Result.Ok then
         return;
      end if;
      Stft (X, Window, Hop, Out_Buf, Scratch, Count, Result);
      if not Result.Ok then
         return;
      end if;
      declare
         Data : Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + N - 1);
         Work : Complex_Array renames
           Scratch (Scratch'First + N .. Scratch'First + 2 * N - 1);
      begin
         for Frame in 0 .. Count - 1 loop
            Total := 0.0;
            for J in 0 .. N - 1 loop
               declare
                  S      : constant Long_Float :=
                    Sigma (Std_Dev, Frame * Hop + J)
                    * D (Window (Window'First + J));
                  Square : constant Long_Float := S * S;
               begin
                  Total := Total + Square;
                  Put (Data (Data'First + J), Square, 0.0, Fail);
               end;
            end loop;
            Transform (Data, Work, False, Fail);
            Fill_Variance
              (Data,
               Variance
                 (Variance'First
                  + Frame * Bins
                  .. Variance'First + Frame * Bins + Bins - 1),
               Total,
               Fail);
            Check_Fail (Fail, Result);
            exit when not Result.Ok;
         end loop;
      end;
   end Stft_U;

   procedure Analytic_Layout
     (X                        : Real_Array;
      Out_Len, Scr_Len, Factor : Natural;
      Result                   : in out Outcome) is
   begin
      Size ("x", X'Length, Result);
      Samples ("x", X, Result);
      Buffer ("out", X'Length, Out_Len, Result);
      Buffer
        ("scratch", Work_Size (X'Length, Factor, Result), Scr_Len, Result);
   end Analytic_Layout;

   procedure Analytic_Signal
     (X       : Real_Array;
      Out_Buf : in out Complex_Array;
      Scratch : in out Complex_Array;
      Result  : out Outcome)
   is
      N    : constant Natural := X'Length;
      Fail : Boolean := False;
   begin
      Result := (Ok => True);
      Analytic_Layout (X, Out_Buf'Length, Scratch'Length, 2, Result);
      if not Result.Ok then
         return;
      end if;
      declare
         Data : Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + N - 1);
         Work : Complex_Array renames
           Scratch (Scratch'First + N .. Scratch'First + 2 * N - 1);
      begin
         for J in 0 .. N - 1 loop
            Data (Data'First + J) := (Re => X (X'First + J), Im => 0.0);
         end loop;
         Transform (Data, Work, False, Fail);
         for K in 0 .. N - 1 loop
            declare
               Factor : constant Long_Float :=
                 (if K = 0 or else (N mod 2 = 0 and then K = N / 2)
                  then 1.0
                  elsif K <= (N - 1) / 2
                  then 2.0
                  else 0.0);
               V      : constant CT.Complex := Data (Data'First + K);
            begin
               Put
                 (Data (Data'First + K),
                  D (V.Re) * Factor,
                  D (V.Im) * Factor,
                  Fail);
            end;
         end loop;
         Transform (Data, Work, True, Fail);
         for J in 0 .. N - 1 loop
            Out_Buf (Out_Buf'First + J) :=
              (Re => X (X'First + J), Im => Data (Data'First + J).Im);
         end loop;
      end;
      Check_Fail (Fail, Result);
   end Analytic_Signal;

   --  The Hilbert kernel of the periodic mask, for the index J.
   function Hilbert (J, N : Natural) return Long_Float is
      Reflect : constant Boolean := J > N / 2;
      K       : constant Natural := (if Reflect then N - J else J);
      Angle   : constant Long_Float :=
        Ada.Numerics.Pi * Long_Float (K) / Long_Float (N);
      S, C    : Long_Float;
      Value   : Long_Float;
   begin
      if J = 0 or else (N mod 2 = 0 and then J mod 2 = 0) then
         return 0.0;
      end if;
      Long_Ops.Sin_Cos (Angle, S, C);
      if N mod 2 = 0 then
         Value := 2.0 * C / (Long_Float (N) * S);
      elsif K mod 2 = 0 then
         Value := -Fun.Tan (Angle / 2.0) / Long_Float (N);
      else
         Value := 1.0 / (Long_Float (N) * Fun.Tan (Angle / 2.0));
      end if;
      return (if Reflect then -Value else Value);
   end Hilbert;

   procedure Analytic_Variance
     (Std_Dev  : Real_Array;
      Variance : in out Variance_Array;
      Scratch  : in out Complex_Array;
      N        : Natural;
      Fail     : in out Boolean)
   is
      S0    : constant Natural := Scratch'First;
      Data  : Complex_Array renames Scratch (S0 .. S0 + N - 1);
      Work  : Complex_Array renames Scratch (S0 + N .. S0 + 2 * N - 1);
      Saved : Complex_Array renames Scratch (S0 + 2 * N .. S0 + 3 * N - 1);
   begin
      for J in 0 .. N - 1 loop
         Put (Data (Data'First + J), Sigma (Std_Dev, J)**2, 0.0, Fail);
      end loop;
      Transform (Data, Work, False, Fail);
      Saved := Data;
      for J in 0 .. N - 1 loop
         Put (Data (Data'First + J), Hilbert (J, N)**2, 0.0, Fail);
      end loop;
      Transform (Data, Work, False, Fail);
      for J in 0 .. N - 1 loop
         declare
            A : constant CT.Complex := Data (Data'First + J);
            B : constant CT.Complex := Saved (Saved'First + J);
         begin
            Put
              (Data (Data'First + J),
               D (A.Re) * D (B.Re) - D (A.Im) * D (B.Im),
               D (A.Re) * D (B.Im) + D (A.Im) * D (B.Re),
               Fail);
         end;
      end loop;
      Transform (Data, Work, True, Fail);
      for J in 0 .. N - 1 loop
         declare
            S : constant Long_Float := Sigma (Std_Dev, J);
            T : CT.Complex_Variance renames Variance (Variance'First + J);
         begin
            T :=
              (Re         => Ops.From_F64 (S * S),
               Im         =>
                 Ops.From_F64
                   (Long_Float'Max (D (Data (Data'First + J).Re), 0.0)),
               Covariance => 0.0);
            if not (Ops.Is_Finite (T.Re) and then Ops.Is_Finite (T.Im)) then
               Fail := True;
            end if;
         end;
      end loop;
   end Analytic_Variance;

   procedure Analytic_Signal_U
     (X        : Real_Array;
      Std_Dev  : Real_Array;
      Out_Buf  : in out Complex_Array;
      Variance : in out Variance_Array;
      Scratch  : in out Complex_Array;
      Result   : out Outcome)
   is
      Fail : Boolean := False;
   begin
      Result := (Ok => True);
      Noise (Std_Dev, X'Length, Result);
      Analytic_Layout (X, Out_Buf'Length, Scratch'Length, 3, Result);
      Buffer ("variance", X'Length, Variance'Length, Result);
      if not Result.Ok then
         return;
      end if;
      Analytic_Signal (X, Out_Buf, Scratch, Result);
      if not Result.Ok then
         return;
      end if;
      Analytic_Variance
        (Std_Dev,
         Variance (Variance'First .. Variance'First + X'Length - 1),
         Scratch,
         X'Length,
         Fail);
      Check_Fail (Fail, Result);
   end Analytic_Signal_U;

end Ricemath_Spectral_Est.Frames;
