with Ada.Numerics;
with Ricemath_Spectral_Est.Float_Ops;

package body Ricemath_Spectral_Est.Tone
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Ops is new Ricemath_Spectral_Est.Float_Ops (Real);
   package Long_Ops is new Ricemath_Spectral_Est.Float_Ops (Long_Float);

   Tau : constant Long_Float := 2.0 * Ada.Numerics.Pi;

   function Real_Of (N : Natural) return Long_Float
   is (Long_Float (N));

   function Hann (J, N : Natural) return Long_Float
   is (0.5 - 0.5 * Long_Ops.Cos (Tau * Real_Of (J) / Real_Of (N)));

   function Finite (C : CT.Complex) return Boolean
   is (Ops.Is_Finite (C.Re) and then Ops.Is_Finite (C.Im));

   procedure Check
     (X : Complex_Array; Work : Complex_Array; Result : out Outcome) is
   begin
      Result := (Ok => True);
      if X'Length < 4 then
         Result := Length_Of ("x", 4, X'Length);
      elsif Work'Length < X'Length then
         Result := Length_Of ("work", X'Length, Work'Length);
      elsif not (for all V of X => Finite (V)) then
         Result := Invalid ("x", "each sample must be finite");
      end if;
   end Check;

   --  Put the windowed samples in W (W'Length = X'Length).
   procedure Load (X : Complex_Array; W : in out Complex_Array) is
      N : constant Natural := X'Length;
   begin
      for J in 0 .. N - 1 loop
         declare
            H : constant Long_Float := Hann (J, N);
            V : constant CT.Complex := X (X'First + J);
         begin
            W (W'First + J) :=
              (Re => Ops.From_F64 (H * Ops.To_F64 (V.Re)),
               Im => Ops.From_F64 (H * Ops.To_F64 (V.Im)));
         end;
      end loop;
   end Load;

   --  The transform at the bin K, as a squared size.
   function Bin_Power (W : Complex_Array; K : Natural) return Long_Float is
      N      : constant Natural := W'Length;
      Re, Im : Long_Float := 0.0;
      S, C   : Long_Float;
   begin
      for J in 0 .. N - 1 loop
         declare
            R : constant Natural :=
              Natural
                ((Long_Long_Integer (J) * Long_Long_Integer (K))
                 mod Long_Long_Integer (N));
            A : constant Long_Float := Ops.To_F64 (W (W'First + J).Re);
            B : constant Long_Float := Ops.To_F64 (W (W'First + J).Im);
         begin
            Long_Ops.Sin_Cos (-Tau * Real_Of (R) / Real_Of (N), S, C);
            Re := Re + (A * C - B * S);
            Im := Im + (A * S + B * C);
         end;
      end loop;
      return Re * Re + Im * Im;
   end Bin_Power;

   type Pair is record
      A, B : Long_Float := 0.0;
   end record;

   --  The transform, its first and its second derivative at f.
   type Sums is record
      X, D1, D2 : Pair;
   end record;

   function Make_Sums (W : Complex_Array; F : Long_Float) return Sums is
      Result : Sums;
      S, C   : Long_Float;
   begin
      for J in 0 .. W'Length - 1 loop
         Long_Ops.Sin_Cos (-Tau * F * Real_Of (J), S, C);
         declare
            A  : constant Long_Float := Ops.To_F64 (W (W'First + J).Re);
            B  : constant Long_Float := Ops.To_F64 (W (W'First + J).Im);
            Tr : constant Long_Float := A * C - B * S;
            Ti : constant Long_Float := A * S + B * C;
            T  : constant Long_Float := Tau * Real_Of (J);
         begin
            Result.X.A := Result.X.A + Tr;
            Result.X.B := Result.X.B + Ti;
            Result.D1.A := Result.D1.A + T * Ti;
            Result.D1.B := Result.D1.B - T * Tr;
            Result.D2.A := Result.D2.A - T * T * Tr;
            Result.D2.B := Result.D2.B - T * T * Ti;
         end;
      end loop;
      return Result;
   end Make_Sums;

   --  The slope and the curvature of the squared size.
   procedure Slopes (S : Sums; Slope, Curve : out Long_Float) is
   begin
      Slope := 2.0 * (S.X.A * S.D1.A + S.X.B * S.D1.B);
      Curve :=
        2.0
        * (S.D1.A
           * S.D1.A
           + S.D1.B * S.D1.B
           + S.X.A * S.D2.A
           + S.X.B * S.D2.B);
   end Slopes;

   function Wrap (F : Long_Float) return Long_Float
   is (if F > 0.5 then F - 1.0 elsif F < -0.5 then F + 1.0 else F);

   --  Newton steps in a bracket; a step out of it gives a bisection step.
   procedure Refine (W : Complex_Array; Start : Long_Float; F : out Long_Float)
   is
      Limit              : constant Long_Float := 1.0 / Real_Of (W'Length);
      Lo                 : Long_Float := Start - Limit;
      Hi                 : Long_Float := Start + Limit;
      Slope, Curve       : Long_Float;
      Newton, Next, Step : Long_Float;
   begin
      F := Start;
      for Unused in 1 .. 100 loop
         Slopes (Make_Sums (W, F), Slope, Curve);
         if Slope > 0.0 then
            Lo := F;
         else
            Hi := F;
         end if;
         exit when Slope = 0.0;
         Newton := F - Slope / Curve;
         if Curve < 0.0 and then Newton >= Lo and then Newton <= Hi then
            Next := Newton;
         else
            Next := (Lo + Hi) / 2.0;
         end if;
         Step := Next - F;
         F := Next;
         exit when not Long_Ops.Is_Finite (Step) or else abs Step < 1.0E-15;
      end loop;
   end Refine;

   --  The frequency of the strongest tone in the windowed samples W.
   procedure Peak (W : Complex_Array; F : out Long_Float; Result : out Outcome)
   is
      N      : constant Natural := W'Length;
      Best_K : Natural := 0;
      Best_P : Long_Float := -1.0;
      P      : Long_Float;
      K      : Long_Float;
   begin
      F := 0.0;
      Result := (Ok => True);
      for B in 0 .. N - 1 loop
         P := Bin_Power (W, B);
         if P > Best_P then
            Best_K := B;
            Best_P := P;
         end if;
      end loop;
      if Best_P <= 0.0 or else not Long_Ops.Is_Finite (Best_P) then
         Result :=
           Invalid ("x", "has no tone: the spectrum is zero or too large");
         return;
      end if;
      K := Real_Of (Best_K);
      Refine
        (W,
         (if Best_K * 2 > N
          then (K - Real_Of (N)) / Real_Of (N)
          else K / Real_Of (N)),
         F);
      F := Wrap (F);
   end Peak;

   procedure Tone_Frequency
     (X      : Complex_Array;
      Work   : in out Complex_Array;
      Value  : out Real;
      Result : out Outcome)
   is
      F : Long_Float;
   begin
      Value := 0.0;
      Check (X, Work, Result);
      if not Result.Ok then
         return;
      end if;
      declare
         W : Complex_Array renames
           Work (Work'First .. Work'First + X'Length - 1);
      begin
         Load (X, W);
         Peak (W, F, Result);
      end;
      if Result.Ok then
         Value := Ops.From_F64 (F);
      end if;
   end Tone_Frequency;

   function Sigma (S : Complex_Array; J : Natural) return Pair
   is (if J < S'Length
       then (Ops.To_F64 (S (S'First + J).Re), Ops.To_F64 (S (S'First + J).Im))
       else (Ops.To_F64 (S (S'First).Re), Ops.To_F64 (S (S'First).Im)));

   procedure Check_Std_Dev
     (X : Complex_Array; Std_Dev : Complex_Array; Result : out Outcome)
   is
      function Ok (V : Real) return Boolean
      is (Ops.Is_Finite (V) and then V >= 0.0);
   begin
      Result := (Ok => True);
      if Std_Dev'Length /= 1 and then Std_Dev'Length /= X'Length then
         Result := Length_Of ("std_dev", X'Length, Std_Dev'Length);
      elsif not (for all S of Std_Dev => Ok (S.Re) and then Ok (S.Im)) then
         Result :=
           Invalid ("std_dev", "each value must be finite and not negative");
      end if;
   end Check_Std_Dev;

   --  The first-order variance of the peak, over the squared curvature.
   function Variance_Sum
     (W : Complex_Array; Std_Dev : Complex_Array; F : Long_Float; S : Sums)
      return Long_Float
   is
      N        : constant Natural := W'Length;
      Variance : Long_Float := 0.0;
      Sn, Cs   : Long_Float;
   begin
      for J in 0 .. N - 1 loop
         Long_Ops.Sin_Cos (-Tau * F * Real_Of (J), Sn, Cs);
         declare
            H  : constant Long_Float := Hann (J, N);
            Cr : constant Long_Float := H * Cs;
            Ci : constant Long_Float := H * Sn;
            T  : constant Long_Float := Tau * Real_Of (J);
            Dr : constant Long_Float := T * Ci;
            Di : constant Long_Float := -T * Cr;
            Gu : constant Long_Float :=
              2.0 * ((Cr * S.D1.A + Ci * S.D1.B) + (S.X.A * Dr + S.X.B * Di));
            Gv : constant Long_Float :=
              2.0 * ((Cr * S.D1.B - Ci * S.D1.A) - (S.X.A * Di - S.X.B * Dr));
            Sg : constant Pair := Sigma (Std_Dev, J);
         begin
            Variance :=
              Variance + Sg.A * Sg.A * Gu * Gu + Sg.B * Sg.B * Gv * Gv;
         end;
      end loop;
      return Variance;
   end Variance_Sum;

   procedure Tone_Frequency_U
     (X           : Complex_Array;
      Std_Dev     : Complex_Array;
      Work        : in out Complex_Array;
      Value       : out Real;
      Uncertainty : out Real;
      Result      : out Outcome)
   is
      F, Slope, Curve, U : Long_Float;
   begin
      Value := 0.0;
      Uncertainty := 0.0;
      Check (X, Work, Result);
      if not Result.Ok then
         return;
      end if;
      Check_Std_Dev (X, Std_Dev, Result);
      if not Result.Ok then
         return;
      end if;
      declare
         W : Complex_Array renames
           Work (Work'First .. Work'First + X'Length - 1);
         S : Sums;
      begin
         Load (X, W);
         Peak (W, F, Result);
         if not Result.Ok then
            return;
         end if;
         S := Make_Sums (W, F);
         Slopes (S, Slope, Curve);
         U := Long_Ops.Sqrt (Variance_Sum (W, Std_Dev, F, S)) / abs Curve;
      end;
      if not Long_Ops.Is_Finite (U) then
         Result := Overflow_In ("tone_frequency_u");
         return;
      end if;
      Value := Ops.From_F64 (F);
      Uncertainty := Ops.From_F64 (U);
   end Tone_Frequency_U;

   --  Remove the tone of frequency F from W by its windowed projection.
   procedure Remove (W : in out Complex_Array; F : Long_Float) is
      N      : constant Natural := W'Length;
      S      : constant Sums := Make_Sums (W, F);
      Area   : constant Long_Float := Real_Of (N) * 0.5;
      Ar     : constant Long_Float := S.X.A / Area;
      Ai     : constant Long_Float := S.X.B / Area;
      Sn, Cs : Long_Float;
   begin
      for J in 0 .. N - 1 loop
         Long_Ops.Sin_Cos (Tau * F * Real_Of (J), Sn, Cs);
         declare
            H  : constant Long_Float := Hann (J, N);
            Pr : constant Long_Float := H * (Ar * Cs - Ai * Sn);
            Pi : constant Long_Float := H * (Ar * Sn + Ai * Cs);
            V  : constant CT.Complex := W (W'First + J);
         begin
            W (W'First + J) :=
              (Re => Ops.From_F64 (Ops.To_F64 (V.Re) - Pr),
               Im => Ops.From_F64 (Ops.To_F64 (V.Im) - Pi));
         end;
      end loop;
   end Remove;

   procedure Naff
     (X       : Complex_Array;
      Count   : Natural;
      Out_Buf : in out Real_Array;
      Work    : in out Complex_Array;
      Result  : out Outcome)
   is
      F : Long_Float;
   begin
      Check (X, Work, Result);
      if not Result.Ok then
         return;
      end if;
      if Count = 0 then
         Result := Invalid ("count", "must be at least 1");
         return;
      end if;
      if Out_Buf'Length < Count then
         Result := Length_Of ("out", Count, Out_Buf'Length);
         return;
      end if;
      declare
         W : Complex_Array renames
           Work (Work'First .. Work'First + X'Length - 1);
      begin
         Load (X, W);
         for I in 0 .. Count - 1 loop
            Peak (W, F, Result);
            if not Result.Ok then
               return;
            end if;
            Out_Buf (Out_Buf'First + I) := Ops.From_F64 (F);
            exit when I + 1 = Count;
            Remove (W, F);
         end loop;
      end;
   end Naff;

end Ricemath_Spectral_Est.Tone;
