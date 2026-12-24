with Ada.Numerics;
with Ricemath_Spectral_Est.Float_Ops;

package body Ricemath_Spectral_Est.Taper
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package LF is new Ricemath_Spectral_Est.Float_Ops (Long_Float);
   package RO is new Ricemath_Spectral_Est.Float_Ops (Real);

   Pi  : constant Long_Float := Long_Float (Ada.Numerics.Pi);
   Tau : constant Long_Float := 2.0 * Pi;

   --  The f64 epsilon. A Natural is below 2**32, so the Rust u32 length
   --  checks have no case here.
   Eps : constant Long_Float := 2.0**(-52);

   function Real_Of (N : Natural) return Long_Float
   is (Long_Float (N));

   function Sine (X : Long_Float) return Long_Float is
      S, C : Long_Float;
   begin
      LF.Sin_Cos (X, S, C);
      return S;
   end Sine;

   --  Log of exp (-x) I0 (x). The positive series has no cancellation.
   function Log_Scaled_I0 (X : Long_Float) return Long_Float is
      Term : Long_Float := 1.0;
      Sum  : Long_Float := 1.0;
   begin
      if X <= 600.0 then
         for K in 1 .. 1023 loop
            declare
               Factor : constant Long_Float := X / (2.0 * Long_Float (K));
            begin
               Term := Term * (Factor * Factor);
               Sum := Sum + Term;
               exit when Term <= Eps * Sum;
            end;
         end loop;
         return LF.Ln (Sum) - X;
      end if;
      --  The large-argument expansion avoids overflow in the series.
      for K in 1 .. 16 loop
         declare
            Odd : constant Long_Float := Long_Float (2 * K - 1);
         begin
            Term := Term * ((Odd / X) * (Odd / (8.0 * Long_Float (K))));
            Sum := Sum + Term;
         end;
      end loop;
      return -0.5 * (LF.Ln (Tau) + LF.Ln (X)) + LF.Ln (Sum);
   end Log_Scaled_I0;

   procedure Kaiser
     (Beta : Real; Out_Buf : in out Real_Array; Result : out Outcome)
   is
      B : constant Long_Float := RO.To_F64 (Beta);
      N : constant Natural := Out_Buf'Length;
   begin
      if not RO.Is_Finite (Beta) or else B < 0.0 then
         Result := Invalid ("beta", "must be finite and nonnegative");
         return;
      end if;
      if N = 0 then
         Result := Length_Of ("out", 1, N);
         return;
      end if;
      declare
         Denominator : constant Long_Float := Log_Scaled_I0 (B);
         Span        : constant Long_Float := Real_Of (Natural'Max (N - 1, 1));
      begin
         for I in 0 .. N - 1 loop
            declare
               R         : constant Long_Float :=
                 Real_Of (Natural'Min (I, N - 1 - I)) * 2.0 / Span - 1.0;
               Root      : constant Long_Float :=
                 LF.Sqrt ((1.0 - R) * (1.0 + R));
               Log_Ratio : constant Long_Float :=
                 B * (Root - 1.0) + Log_Scaled_I0 (B * Root) - Denominator;
               Value     : constant Long_Float :=
                 (if N = 1
                  then 1.0
                  else Long_Float'Min (LF.Exp (Log_Ratio), 1.0));
            begin
               Out_Buf (Out_Buf'First + I) := RO.From_F64 (Value);
            end;
         end loop;
      end;
      Result := (Ok => True);
   end Kaiser;

   --  Scale each sample before summation to avoid overflow.
   procedure Window_Sums
     (Window  : Real_Array;
      Scale   : out Long_Float;
      Sum     : out Long_Float;
      Squares : out Long_Float;
      Result  : out Outcome) is
   begin
      Scale := 0.0;
      Sum := 0.0;
      Squares := 0.0;
      if Window'Length = 0 then
         Result := Length_Of ("window", 1, Window'Length);
         return;
      end if;
      for X of Window loop
         if not RO.Is_Finite (X) then
            Result := Invalid ("window", "each value must be finite");
            return;
         end if;
         Scale := Long_Float'Max (Scale, abs RO.To_F64 (X));
      end loop;
      if Scale /= 0.0 then
         for X of Window loop
            declare
               Y : constant Long_Float := RO.To_F64 (X) / Scale;
            begin
               Sum := Sum + Y;
               Squares := Squares + Y * Y;
            end;
         end loop;
      end if;
      Result := (Ok => True);
   end Window_Sums;

   procedure Coherent_Gain
     (Window : Real_Array; Value : out Real; Result : out Outcome)
   is
      Scale, Sum, Squares : Long_Float;
   begin
      Value := 0.0;
      Window_Sums (Window, Scale, Sum, Squares, Result);
      if Result.Ok then
         Value := RO.From_F64 (Scale * (Sum / Real_Of (Window'Length)));
      end if;
   end Coherent_Gain;

   procedure Noise_Bandwidth
     (Window : Real_Array; Value : out Real; Result : out Outcome)
   is
      Scale, Sum, Squares : Long_Float;
   begin
      Value := 0.0;
      Window_Sums (Window, Scale, Sum, Squares, Result);
      if not Result.Ok then
         return;
      end if;
      if Sum = 0.0 then
         Result := Invalid ("window", "sum must be nonzero");
         return;
      end if;
      declare
         Wide : constant Long_Float :=
           (Squares / Sum) * (Real_Of (Window'Length) / Sum);
      begin
         if abs Wide > Long_Float (Real'Last) or else Wide /= Wide then
            Result := Overflow_In ("noise_bandwidth");
            return;
         end if;
         Value := RO.From_F64 (Wide);
      end;
   end Noise_Bandwidth;

   --  The tridiagonal matrix that commutes with the concentration operator.
   type Tridiagonal is record
      N      : Natural;
      Cosine : Long_Float;
   end record;

   function Diagonal (M : Tridiagonal; I : Natural) return Long_Float is
      X : constant Long_Float :=
        (Real_Of (M.N - 1) - 2.0 * Real_Of (I)) / Real_Of (M.N);
   begin
      return 0.25 * X * X * M.Cosine;
   end Diagonal;

   --  Entry between rows i-1 and i. The endpoints are zero.
   function Off (M : Tridiagonal; I : Natural) return Long_Float
   is (0.5
       * (Real_Of (I) / Real_Of (M.N))
       * (Real_Of (M.N - I) / Real_Of (M.N)));

   --  The eigenvalue of the given rank, by bisection on the pivot signs.
   function Eigenvalue (M : Tridiagonal; Rank : Natural) return Long_Float is
      Lower : Long_Float := -1.0;
      Upper : Long_Float := 1.0;
   begin
      for Step in 1 .. 64 loop
         declare
            Mid   : constant Long_Float := (Lower + Upper) / 2.0;
            Pivot : Long_Float := 0.0;
            Below : Natural := 0;
         begin
            exit when Mid <= Lower or else Mid >= Upper;
            for I in 0 .. M.N - 1 loop
               Pivot :=
                 Diagonal (M, I)
                 - Mid
                 - (if I = 0 then 0.0 else Off (M, I) * Off (M, I) / Pivot);
               if abs Pivot < 1.0e-30 then
                  Pivot := -1.0e-30;
               end if;
               if Pivot < 0.0 then
                  Below := Below + 1;
               end if;
            end loop;
            if Below <= Rank then
               Lower := Mid;
            else
               Upper := Mid;
            end if;
         end;
      end loop;
      return (Lower + Upper) / 2.0;
   end Eigenvalue;

   procedure Factor
     (M          : Tridiagonal;
      Eigen      : Long_Float;
      Pivots     : in out F64_Array;
      Upper_Part : in out F64_Array)
   is
      Previous_Upper : Long_Float := 0.0;
   begin
      for I in 0 .. M.N - 1 loop
         declare
            P : constant Long_Float :=
              Diagonal (M, I) - Eigen - Off (M, I) * Previous_Upper;
            Q : constant Long_Float :=
              (if abs P < 1.0e-18 then 1.0e-18 else P);
         begin
            Pivots (Pivots'First + I) := Q;
            Upper_Part (Upper_Part'First + I) := Off (M, I + 1) / Q;
            Previous_Upper := Upper_Part (Upper_Part'First + I);
         end;
      end loop;
   end Factor;

   procedure Solve
     (M          : Tridiagonal;
      Vector     : in out F64_Array;
      Pivots     : F64_Array;
      Upper_Part : F64_Array)
   is
      Previous : Long_Float := 0.0;
      Next     : Long_Float := 0.0;
      V        : constant Natural := Vector'First;
   begin
      for I in 0 .. M.N - 1 loop
         Vector (V + I) :=
           (Vector (V + I) - Off (M, I) * Previous)
           / Pivots (Pivots'First + I);
         Previous := Vector (V + I);
      end loop;
      for I in reverse 0 .. M.N - 1 loop
         Vector (V + I) :=
           Vector (V + I) - Upper_Part (Upper_Part'First + I) * Next;
         Next := Vector (V + I);
      end loop;
   end Solve;

   --  Remove the part along each earlier taper, twice.
   procedure Orthogonalize
     (Vector : in out F64_Array;
      Tapers : Real_Array;
      Count  : Natural;
      N      : Natural) is
   begin
      for Pass in 1 .. 2 loop
         for J in 0 .. Count - 1 loop
            declare
               Base : constant Natural := Tapers'First + J * N;
               Dot  : Long_Float := 0.0;
            begin
               for I in 0 .. N - 1 loop
                  Dot :=
                    Dot
                    + Vector (Vector'First + I)
                      * RO.To_F64 (Tapers (Base + I));
               end loop;
               for I in 0 .. N - 1 loop
                  Vector (Vector'First + I) :=
                    Vector (Vector'First + I)
                    - Dot * RO.To_F64 (Tapers (Base + I));
               end loop;
            end;
         end loop;
      end loop;
   end Orthogonalize;

   --  Make the vector even (Odd False) or odd (Odd True) about its center.
   procedure Parity (Vector : in out F64_Array; Odd : Boolean) is
      N    : constant Natural := Vector'Length;
      F    : constant Natural := Vector'First;
      Sign : constant Long_Float := (if Odd then -1.0 else 1.0);
   begin
      for I in 0 .. N / 2 - 1 loop
         declare
            A    : constant Long_Float := Vector (F + I);
            B    : constant Long_Float := Vector (F + N - 1 - I);
            Mean : constant Long_Float := (A + Sign * B) / 2.0;
         begin
            Vector (F + I) := Mean;
            Vector (F + N - 1 - I) := Sign * Mean;
         end;
      end loop;
      if Odd and then N mod 2 = 1 then
         Vector (F + N / 2) := 0.0;
      end if;
   end Parity;

   --  The share of the energy of the vector inside the bandwidth.
   function Concentration
     (Vector : F64_Array; Bandwidth : Long_Float) return Long_Float
   is
      F      : constant Natural := Vector'First;
      Result : Long_Float := 2.0 * Bandwidth;
   begin
      for Lag in 1 .. Vector'Length - 1 loop
         declare
            Corr  : Long_Float := 0.0;
            Angle : constant Long_Float := Tau * Bandwidth * Real_Of (Lag);
            S, C  : Long_Float;
         begin
            for I in 0 .. Vector'Length - 1 - Lag loop
               Corr := Corr + Vector (F + I) * Vector (F + I + Lag);
            end loop;
            LF.Sin_Cos (Angle, S, C);
            Result := Result + 2.0 * S / (Pi * Real_Of (Lag)) * Corr;
         end;
      end loop;
      return Long_Float'Min (Long_Float'Max (Result, 0.0), 1.0);
   end Concentration;

   --  The checks of Dpss, in the order of the Rust function.
   procedure Check_Dpss
     (Half   : Real;
      Count  : Natural;
      Total  : Natural;
      Ratios : Natural;
      Work   : Natural;
      Result : out Outcome)
   is
      N : constant Natural := (if Count = 0 then 0 else Total / Count);
      H : constant Long_Float := RO.To_F64 (Half);
   begin
      Result := (Ok => True);
      if Count = 0 then
         Result := Invalid ("count", "must be positive");
      elsif N = 0 or else Total mod Count /= 0 then
         Result :=
           Invalid ("out", "length must be count times a positive u32 length");
      elsif Count > N then
         Result := Invalid ("count", "must not exceed the taper length");
      elsif not RO.Is_Finite (Half)
        or else H <= 0.0
        or else H >= Real_Of (N) / 2.0
      then
         Result :=
           Invalid ("half_bandwidth", "must be finite and in (0, n/2)");
      elsif Ratios < Count then
         Result := Length_Of ("ratios", Count, Ratios);
      elsif Long_Long_Integer (N) * 3 > Long_Long_Integer (Natural'Last) then
         Result := Overflow_In ("dpss");
      elsif Work < 3 * N then
         Result := Length_Of ("work", 3 * N, Work);
      end if;
   end Check_Dpss;

   procedure Dpss
     (Half_Bandwidth : Real;
      Count          : Natural;
      Out_Buf        : in out Real_Array;
      Ratios         : in out Real_Array;
      Work           : in out F64_Array;
      Result         : out Outcome)
   is
      Half : constant Long_Float := RO.To_F64 (Half_Bandwidth);
   begin
      Check_Dpss
        (Half_Bandwidth,
         Count,
         Out_Buf'Length,
         Ratios'Length,
         Work'Length,
         Result);
      if not Result.Ok then
         return;
      end if;
      declare
         N      : constant Natural := Out_Buf'Length / Count;
         W      : constant Natural := Work'First;
         Vector : F64_Array renames Work (W .. W + N - 1);
         Pivots : F64_Array renames Work (W + N .. W + 2 * N - 1);
         Upper  : F64_Array renames Work (W + 2 * N .. W + 3 * N - 1);
         Matrix : constant Tridiagonal :=
           (N => N, Cosine => LF.Cos (Tau * Half / Real_Of (N)));
      begin
         for K in 0 .. Count - 1 loop
            declare
               Eigen : constant Long_Float := Eigenvalue (Matrix, N - 1 - K);
               Start : constant Natural := Out_Buf'First + K * N;
               Sum   : Long_Float;
            begin
               Factor (Matrix, Eigen, Pivots, Upper);
               for I in 0 .. N - 1 loop
                  Vector (W + I) :=
                    Sine
                      (Pi
                       * (Real_Of (I) + 0.5)
                       * (Real_Of (K) + 1.0)
                       / Real_Of (N));
               end loop;
               for Pass in 1 .. 8 loop
                  Solve (Matrix, Vector, Pivots, Upper);
                  Parity (Vector, K mod 2 = 1);
                  Orthogonalize (Vector, Out_Buf, K, N);
                  Sum := 0.0;
                  for X of Vector loop
                     Sum := Sum + X * X;
                  end loop;
                  declare
                     Norm : constant Long_Float := LF.Sqrt (Sum);
                  begin
                     if not (Norm <= Long_Float'Last) or else Norm = 0.0 then
                        Result := Overflow_In ("dpss");
                        return;
                     end if;
                     for X of Vector loop
                        X := X / Norm;
                     end loop;
                  end;
               end loop;
               Sum := 0.0;
               for X of Vector loop
                  Sum := Sum + X;
               end loop;
               declare
                  Sign_Test : constant Long_Float :=
                    (if K mod 2 = 0 then Sum else Vector (W));
                  Sign      : constant Long_Float :=
                    (if Sign_Test < 0.0 then -1.0 else 1.0);
               begin
                  for I in 0 .. N - 1 loop
                     Out_Buf (Start + I) :=
                       RO.From_F64 (Sign * Vector (W + I));
                  end loop;
               end;
               Ratios (Ratios'First + K) :=
                 RO.From_F64 (Concentration (Vector, Half / Real_Of (N)));
            end;
         end loop;
      end;
   end Dpss;

end Ricemath_Spectral_Est.Taper;
