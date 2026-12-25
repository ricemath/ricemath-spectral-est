with Interfaces;
with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
use type Interfaces.Unsigned_64;

package body Ricemath_Spectral_Est.Lightcurve
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Fun renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := Ada.Numerics.Pi;

   function C_Expm1 (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "expm1";

   function F (A : Real_Array; I : Natural) return Long_Float
   is (Long_Float (A (A'First + I)));

   function Fin (X : Long_Float) return Boolean
   is (abs X <= Long_Float'Last);

   function All_Finite (A : Real_Array) return Boolean is
   begin
      for I in A'Range loop
         if not Fin (Long_Float (A (I))) then
            return False;
         end if;
      end loop;
      return True;
   end All_Finite;

   function Sigma (S : Real_Array; I : Natural) return Long_Float
   is (if S'Length = 1
       then F (S, 0)
       elsif I < S'Length
       then F (S, I)
       else 0.0);

   function Std_Dev_Ok (S : Real_Array; N : Natural) return Boolean is
   begin
      if S'Length /= 1 and then S'Length /= N then
         return False;
      end if;
      for I in S'Range loop
         if not Fin (Long_Float (S (I))) or else S (I) < 0.0 then
            return False;
         end if;
      end loop;
      return True;
   end Std_Dev_Ok;

   function Strictly_Increasing (T : Real_Array) return Boolean is
   begin
      for I in T'First .. T'Last - 1 loop
         if not (T (I) < T (I + 1)) then
            return False;
         end if;
      end loop;
      return True;
   end Strictly_Increasing;

   --  The bin of a lag, or -1 outside the edges.
   function Bin_Of (Edges : Real_Array; Lag : Long_Float) return Integer is
      Lo  : Natural := 0;
      Hi  : Natural := Edges'Length;
      Mid : Natural;
   begin
      while Lo < Hi loop
         Mid := (Lo + Hi) / 2;
         if F (Edges, Mid) > Lag then
            Hi := Mid;
         else
            Lo := Mid + 1;
         end if;
      end loop;
      return (if Lo = 0 or else Lo >= Edges'Length then -1 else Lo - 1);
   end Bin_Of;

   --  Checks the edges; the message is Ok when they are good.
   function Edges_Outcome
     (E : Real_Array; Allow_Negative : Boolean) return Outcome is
   begin
      if E'Length < 2 then
         return Invalid ("lag_edges", "at least 2 edges are needed");
      elsif not All_Finite (E) then
         return Invalid ("lag_edges", "each edge must be finite");
      elsif not Allow_Negative and then E (E'First) < 0.0 then
         return Invalid ("lag_edges", "each edge must be 0 or more");
      elsif not Strictly_Increasing (E) then
         return Invalid ("lag_edges", "the edges must increase strictly");
      end if;
      return (Ok => True);
   end Edges_Outcome;

   function Series_Outcome
     (Tn : String; T : Real_Array; Yn : String; Y : Real_Array) return Outcome
   is
   begin
      if T'Length /= Y'Length then
         return Length_Of (Yn, T'Length, Y'Length);
      elsif T'Length < 2 then
         return Invalid (Tn, "at least 2 samples are needed");
      elsif not All_Finite (T) then
         return Invalid (Tn, "each value must be finite");
      elsif not All_Finite (Y) then
         return Invalid (Yn, "each value must be finite");
      end if;
      return (Ok => True);
   end Series_Outcome;

   function Structure_Check
     (T, Y, Std_Dev, Lag_Edges : Real_Array;
      Squared                  : Real_Array;
      Pairs                    : Count_Array;
      Work                     : F64_Array) return Outcome
   is
      M      : constant Natural :=
        (if Lag_Edges'Length >= 1 then Lag_Edges'Length - 1 else 0);
      Result : Outcome;
   begin
      Result := Length_Of ("y", T'Length, Y'Length);
      if T'Length = Y'Length then
         Result :=
           (if T'Length < 2
            then Invalid ("t", "at least 2 samples are needed")
            else (Ok => True));
      end if;
      if Result.Ok and then not All_Finite (T) then
         Result := Invalid ("t", "each value must be finite");
      end if;
      if Result.Ok and then not All_Finite (Y) then
         Result := Invalid ("y", "each value must be finite");
      end if;
      if Result.Ok
        and then Std_Dev'Length /= 1
        and then Std_Dev'Length /= T'Length
      then
         Result := Length_Of ("std_dev", T'Length, Std_Dev'Length);
      elsif Result.Ok and then not Std_Dev_Ok (Std_Dev, T'Length) then
         Result :=
           Invalid ("std_dev", "each value must be finite and 0 or more");
      end if;
      if Result.Ok then
         Result := Edges_Outcome (Lag_Edges, False);
      end if;
      if Result.Ok and then Squared'Length /= M then
         Result := Length_Of ("squared", M, Squared'Length);
      end if;
      if Result.Ok and then Pairs'Length /= M then
         Result := Length_Of ("pairs", M, Pairs'Length);
      end if;
      if Result.Ok and then Work'Length < 3 * M then
         Result := Length_Of ("work", 3 * M, Work'Length);
      end if;
      return Result;
   end Structure_Check;

   procedure Structure_Finish
     (Squared   : in out Real_Array;
      Pairs     : Count_Array;
      Work      : F64_Array;
      Estimator : Structure_Estimator)
   is
      M : constant Natural := Squared'Length;
   begin
      for K in 0 .. M - 1 loop
         Squared (Squared'First + K) := 0.0;
         if Pairs (Pairs'First + K) /= 0 then
            declare
               Count : constant Long_Float :=
                 Long_Float (Pairs (Pairs'First + K));
               B     : constant Natural := Work'First + 3 * K;
               Noise : constant Long_Float := Work (B + 2) / Count;
               V     : Long_Float;
               A     : Long_Float;
            begin
               if Estimator = Root_Mean_Square then
                  V := Work (B) / Count - Noise;
               else
                  A := Work (B + 1) / Count;
                  V := Pi / 2.0 * A * A - Noise;
               end if;
               Squared (Squared'First + K) := Real (V);
            end;
         end if;
      end loop;
   end Structure_Finish;

   ------------------------
   -- Structure_Function --
   ------------------------

   procedure Structure_Function
     (T, Y, Std_Dev, Lag_Edges : Real_Array;
      Estimator                : Structure_Estimator;
      Squared                  : in out Real_Array;
      Pairs                    : in out Count_Array;
      Work                     : in out F64_Array;
      Result                   : out Outcome)
   is
      M : constant Natural :=
        (if Lag_Edges'Length >= 1 then Lag_Edges'Length - 1 else 0);
   begin
      Result :=
        Structure_Check (T, Y, Std_Dev, Lag_Edges, Squared, Pairs, Work);
      if not Result.Ok then
         return;
      end if;
      for K in 0 .. 3 * M - 1 loop
         Work (Work'First + K) := 0.0;
      end loop;
      Pairs := [others => 0];
      for I in 0 .. T'Length - 1 loop
         declare
            Si : constant Long_Float := Sigma (Std_Dev, I);
         begin
            for J in I + 1 .. T'Length - 1 loop
               declare
                  Lag : constant Long_Float := abs (F (T, J) - F (T, I));
                  K   : constant Integer := Bin_Of (Lag_Edges, Lag);
                  D   : Long_Float;
                  Sj  : Long_Float;
                  B   : Natural;
               begin
                  if K >= 0 then
                     D := F (Y, J) - F (Y, I);
                     Sj := Sigma (Std_Dev, J);
                     B := Work'First + 3 * K;
                     Pairs (Pairs'First + K) := Pairs (Pairs'First + K) + 1;
                     Work (B) := Work (B) + D * D;
                     Work (B + 1) := Work (B + 1) + abs D;
                     Work (B + 2) := Work (B + 2) + (Si * Si + Sj * Sj);
                  end if;
               end;
            end loop;
         end;
      end loop;
      Structure_Finish (Squared, Pairs, Work, Estimator);
   end Structure_Function;

   ------------------------------------
   -- Interpolated_Cross_Correlation --
   ------------------------------------

   --  The Pearson coefficient of one pass; Good is False when the pass
   --  has too few pairs or no spread.
   procedure Pass
     (Ts, Ys, Tq, Yq : Real_Array;
      Shift          : Long_Float;
      Min_Pairs      : Natural;
      R              : out Long_Float;
      N              : out Natural;
      Good           : out Boolean)
   is
      Us                            : F64_Array (0 .. Tq'Length);
      Vs                            : F64_Array (0 .. Tq'Length);
      Cnt                           : Natural := 0;
      First                         : constant Long_Float := F (Ts, 0);
      Last                          : constant Long_Float :=
        F (Ts, Ts'Length - 1);
      Su, Sv, Mu, Mv, Suu, Svv, Suv : Long_Float := 0.0;
   begin
      R := 0.0;
      N := 0;
      Good := False;
      for K in 0 .. Tq'Length - 1 loop
         declare
            X   : constant Long_Float := F (Tq, K) + Shift;
            Lo  : Natural := 0;
            Hi  : Natural := Ts'Length;
            Mid : Natural;
         begin
            if X >= First and then X <= Last then
               while Lo < Hi loop
                  Mid := (Lo + Hi) / 2;
                  if F (Ts, Mid) > X then
                     Hi := Mid;
                  else
                     Lo := Mid + 1;
                  end if;
               end loop;
               if Lo >= Ts'Length then
                  Us (Cnt) := F (Ys, Ys'Length - 1);
               else
                  declare
                     I  : constant Natural := Lo - 1;
                     T0 : constant Long_Float := F (Ts, I);
                     T1 : constant Long_Float := F (Ts, Lo);
                     Y0 : constant Long_Float := F (Ys, I);
                     Y1 : constant Long_Float := F (Ys, Lo);
                  begin
                     Us (Cnt) := Y0 + (Y1 - Y0) * ((X - T0) / (T1 - T0));
                  end;
               end if;
               Vs (Cnt) := F (Yq, K);
               Cnt := Cnt + 1;
            end if;
         end;
      end loop;
      if Cnt < Min_Pairs then
         return;
      end if;
      for I in 0 .. Cnt - 1 loop
         Su := Su + Us (I);
         Sv := Sv + Vs (I);
      end loop;
      Mu := Su / Long_Float (Cnt);
      Mv := Sv / Long_Float (Cnt);
      for I in 0 .. Cnt - 1 loop
         Suu := Suu + (Us (I) - Mu) * (Us (I) - Mu);
         Svv := Svv + (Vs (I) - Mv) * (Vs (I) - Mv);
         Suv := Suv + (Us (I) - Mu) * (Vs (I) - Mv);
      end loop;
      if Suu <= 0.0 or else Svv <= 0.0 then
         return;
      end if;
      R := Suv / Fun.Sqrt (Suu * Svv);
      N := Cnt;
      Good := True;
   end Pass;

   function Cross_Check
     (T_A, A, T_B, B, Lags : Real_Array;
      Min_Pairs            : Natural;
      Correlation          : Real_Array;
      Pairs                : Count_Array) return Outcome
   is
      Result : Outcome;
   begin
      Result := Series_Outcome ("t_a", T_A, "a", A);
      if Result.Ok then
         Result := Series_Outcome ("t_b", T_B, "b", B);
      end if;
      if Result.Ok and then not Strictly_Increasing (T_A) then
         Result := Invalid ("t_a", "the times must increase strictly");
      end if;
      if Result.Ok and then not Strictly_Increasing (T_B) then
         Result := Invalid ("t_b", "the times must increase strictly");
      end if;
      if Result.Ok and then not All_Finite (Lags) then
         Result := Invalid ("lags", "each value must be finite");
      end if;
      if Result.Ok and then Min_Pairs < 3 then
         Result := Invalid ("min_pairs", "must be 3 or more");
      end if;
      if Result.Ok and then Correlation'Length /= Lags'Length then
         Result := Length_Of ("correlation", Lags'Length, Correlation'Length);
      end if;
      if Result.Ok and then Pairs'Length /= Lags'Length then
         Result := Length_Of ("pairs", Lags'Length, Pairs'Length);
      end if;
      return Result;
   end Cross_Check;

   procedure Interpolated_Cross_Correlation
     (T_A, A, T_B, B, Lags : Real_Array;
      Mode                 : Interpolate;
      Min_Pairs            : Natural;
      Correlation          : in out Real_Array;
      Pairs                : in out Count_Array;
      Result               : out Outcome) is
   begin
      Result :=
        Cross_Check (T_A, A, T_B, B, Lags, Min_Pairs, Correlation, Pairs);
      if not Result.Ok then
         return;
      end if;
      for I in 0 .. Lags'Length - 1 loop
         declare
            Lag       : constant Long_Float := F (Lags, I);
            R1, R2, R : Long_Float := 0.0;
            N1, N2, N : Natural := 0;
            G1, G2, G : Boolean := False;
         begin
            if Mode /= Interpolate_Second then
               Pass (T_A, A, T_B, B, -Lag, Min_Pairs, R1, N1, G1);
            end if;
            if Mode /= Interpolate_First then
               Pass (T_B, B, T_A, A, Lag, Min_Pairs, R2, N2, G2);
            end if;
            case Mode is
               when Interpolate_First  =>
                  R := R1;
                  N := N1;
                  G := G1;

               when Interpolate_Second =>
                  R := R2;
                  N := N2;
                  G := G2;

               when Interpolate_Both   =>
                  if G1 and then G2 then
                     R := (R1 + R2) / 2.0;
                     N := Natural'Min (N1, N2);
                     G := True;
                  end if;
            end case;
            if not G then
               R := 0.0;
               N := 0;
            end if;
            Correlation (Correlation'First + I) := Real (R);
            Pairs (Pairs'First + I) := N;
         end;
      end loop;
   end Interpolated_Cross_Correlation;

   --------------------------
   -- Discrete_Correlation --
   --------------------------

   procedure Moments
     (Name   : String;
      Y, S   : Real_Array;
      Mean   : out Long_Float;
      Dev    : out Long_Float;
      Result : out Outcome)
   is
      N      : constant Long_Float := Long_Float (Y'Length);
      Sum    : Long_Float := 0.0;
      Vs, Ns : Long_Float := 0.0;
      Net    : Long_Float;
   begin
      Mean := 0.0;
      Dev := 0.0;
      for I in 0 .. Y'Length - 1 loop
         Sum := Sum + F (Y, I);
      end loop;
      Mean := Sum / N;
      for I in 0 .. Y'Length - 1 loop
         Vs := Vs + (F (Y, I) - Mean) * (F (Y, I) - Mean);
         Ns := Ns + Sigma (S, I) * Sigma (S, I);
      end loop;
      Net := Vs / N - Ns / N;
      if Net > 0.0 then
         Dev := Fun.Sqrt (Net);
         Result := (Ok => True);
      else
         Mean := 0.0;
         Result :=
           Invalid (Name, "variance minus noise variance must be above 0");
      end if;
   end Moments;

   function Discrete_Check
     (T_A, A, Std_Dev_A, T_B, B, Std_Dev_B, Lag_Edges : Real_Array;
      Correlation, Std_Err                            : Real_Array;
      Pairs                                           : Count_Array;
      Work                                            : F64_Array)
      return Outcome
   is
      M      : constant Natural :=
        (if Lag_Edges'Length >= 1 then Lag_Edges'Length - 1 else 0);
      Result : Outcome;
   begin
      Result := Series_Outcome ("t_a", T_A, "a", A);
      if Result.Ok then
         Result := Series_Outcome ("t_b", T_B, "b", B);
      end if;
      if Result.Ok
        and then Std_Dev_A'Length /= 1
        and then Std_Dev_A'Length /= A'Length
      then
         Result := Length_Of ("std_dev_a", A'Length, Std_Dev_A'Length);
      elsif Result.Ok and then not Std_Dev_Ok (Std_Dev_A, A'Length) then
         Result :=
           Invalid ("std_dev_a", "each value must be finite and 0 or more");
      end if;
      if Result.Ok
        and then Std_Dev_B'Length /= 1
        and then Std_Dev_B'Length /= B'Length
      then
         Result := Length_Of ("std_dev_b", B'Length, Std_Dev_B'Length);
      elsif Result.Ok and then not Std_Dev_Ok (Std_Dev_B, B'Length) then
         Result :=
           Invalid ("std_dev_b", "each value must be finite and 0 or more");
      end if;
      if Result.Ok then
         Result := Edges_Outcome (Lag_Edges, True);
      end if;
      if Result.Ok and then Correlation'Length /= M then
         Result := Length_Of ("correlation", M, Correlation'Length);
      end if;
      if Result.Ok and then Std_Err'Length /= M then
         Result := Length_Of ("std_err", M, Std_Err'Length);
      end if;
      if Result.Ok and then Pairs'Length /= M then
         Result := Length_Of ("pairs", M, Pairs'Length);
      end if;
      if Result.Ok and then Work'Length < 2 * M then
         Result := Length_Of ("work", 2 * M, Work'Length);
      end if;
      return Result;
   end Discrete_Check;

   procedure Correlation_Finish
     (Correlation, Std_Err : in out Real_Array;
      Pairs                : Count_Array;
      Work                 : F64_Array)
   is
      M : constant Natural := Correlation'Length;
   begin
      for K in 0 .. M - 1 loop
         Correlation (Correlation'First + K) := 0.0;
         Std_Err (Std_Err'First + K) := 0.0;
         if Pairs (Pairs'First + K) >= 2 then
            declare
               Count : constant Long_Float :=
                 Long_Float (Pairs (Pairs'First + K));
               W     : constant Natural := Work'First + 2 * K;
            begin
               Correlation (Correlation'First + K) := Real (Work (W));
               Std_Err (Std_Err'First + K) :=
                 Real (Fun.Sqrt (Work (W + 1) / (Count * (Count - 1.0))));
            end;
         end if;
      end loop;
   end Correlation_Finish;

   procedure Discrete_Correlation
     (T_A, A, Std_Dev_A, T_B, B, Std_Dev_B, Lag_Edges : Real_Array;
      Correlation, Std_Err                            : in out Real_Array;
      Pairs                                           : in out Count_Array;
      Work                                            : in out F64_Array;
      Result                                          : out Outcome)
   is
      M                         : constant Natural :=
        (if Lag_Edges'Length >= 1 then Lag_Edges'Length - 1 else 0);
      Abar, Da, Bbar, Db, Scale : Long_Float;
   begin
      Result :=
        Discrete_Check
          (T_A,
           A,
           Std_Dev_A,
           T_B,
           B,
           Std_Dev_B,
           Lag_Edges,
           Correlation,
           Std_Err,
           Pairs,
           Work);
      if Result.Ok then
         Moments ("a", A, Std_Dev_A, Abar, Da, Result);
      end if;
      if Result.Ok then
         Moments ("b", B, Std_Dev_B, Bbar, Db, Result);
      end if;
      if not Result.Ok then
         return;
      end if;
      Scale := Da * Db;
      for K in 0 .. 2 * M - 1 loop
         Work (Work'First + K) := 0.0;
      end loop;
      Pairs := [others => 0];
      for I in 0 .. T_A'Length - 1 loop
         declare
            X : constant Long_Float := F (A, I) - Abar;
         begin
            for J in 0 .. T_B'Length - 1 loop
               declare
                  Lag            : constant Long_Float :=
                    F (T_B, J) - F (T_A, I);
                  K              : constant Integer := Bin_Of (Lag_Edges, Lag);
                  U, Count, Diff : Long_Float;
                  W              : Natural;
               begin
                  if K >= 0 then
                     U := X * (F (B, J) - Bbar) / Scale;
                     Pairs (Pairs'First + K) := Pairs (Pairs'First + K) + 1;
                     Count := Long_Float (Pairs (Pairs'First + K));
                     W := Work'First + 2 * K;
                     --  Welford update of the mean and of the sum of squares.
                     Diff := U - Work (W);
                     Work (W) := Work (W) + Diff / Count;
                     Work (W + 1) := Work (W + 1) + Diff * (U - Work (W));
                  end if;
               end;
            end loop;
         end;
      end loop;
      Correlation_Finish (Correlation, Std_Err, Pairs, Work);
   end Discrete_Correlation;

   ---------------------
   -- Excess_Variance --
   ---------------------

   procedure Excess_Variance
     (Y, Std_Dev : Real_Array;
      Item       : out Excess_Variance_Value;
      Result     : out Outcome)
   is
      N                                                               :
        constant Long_Float := Long_Float (Y'Length);
      Sum, Mean, Vs, Ms, Var, Msq, Excess, M2, Norm, F2, Q1, Q2, Nerr :
        Long_Float := 0.0;
   begin
      Item := (others => <>);
      if Y'Length < 2 then
         Result := Invalid ("y", "at least 2 samples are needed");
         return;
      elsif not All_Finite (Y) then
         Result := Invalid ("y", "each value must be finite");
         return;
      elsif Std_Dev'Length /= 1 and then Std_Dev'Length /= Y'Length then
         Result := Length_Of ("std_dev", Y'Length, Std_Dev'Length);
         return;
      elsif not Std_Dev_Ok (Std_Dev, Y'Length) then
         Result :=
           Invalid ("std_dev", "each value must be finite and 0 or more");
         return;
      end if;
      for I in 0 .. Y'Length - 1 loop
         Sum := Sum + F (Y, I);
      end loop;
      Mean := Sum / N;
      if Mean = 0.0 then
         Result := Invalid ("y", "the mean must not be 0");
         return;
      end if;
      for I in 0 .. Y'Length - 1 loop
         Vs := Vs + (F (Y, I) - Mean) * (F (Y, I) - Mean);
         Ms := Ms + Sigma (Std_Dev, I) * Sigma (Std_Dev, I);
      end loop;
      Var := Vs / (N - 1.0);
      Msq := Ms / N;
      Excess := Var - Msq;
      M2 := Mean * Mean;
      Norm := Excess / M2;
      F2 := Long_Float'Max (Norm, 0.0);
      Q1 := Fun.Sqrt (2.0 / N) * Msq / M2;
      Q2 := Fun.Sqrt (Msq / N) * 2.0 * Fun.Sqrt (F2) / abs Mean;
      Nerr := Fun.Sqrt (Q1 * Q1 + Q2 * Q2);
      Item.Mean := Real (Mean);
      Item.Variance := Real (Var);
      Item.Noise_Variance := Real (Msq);
      Item.Excess_Variance := Real (Excess);
      Item.Normalized := Real (Norm);
      Item.Normalized_Std_Err := Real (Nerr);
      if Excess > 0.0 then
         declare
            Fv : constant Long_Float := Fun.Sqrt (Norm);
            A  : constant Long_Float :=
              Fun.Sqrt (1.0 / (2.0 * N)) * Msq / (M2 * Fv);
            B  : constant Long_Float := Fun.Sqrt (Msq / N) / abs Mean;
         begin
            Item.Has_Fractional := True;
            Item.Fractional_Variability := Real (Fv);
            Item.Fractional_Variability_Std_Err :=
              Real (Fun.Sqrt (A * A + B * B));
         end;
      end if;
      Result := (Ok => True);
   end Excess_Variance;

   --------------------------
   -- Correlation_Interval --
   --------------------------

   procedure Correlation_Interval
     (R      : Real;
      Pairs  : Natural;
      Item   : out Correlation_Interval_Value;
      Result : out Outcome)
   is
      Rv : constant Long_Float := Long_Float (R);
   begin
      Item := (others => <>);
      if not Fin (Rv) or else abs Rv >= 1.0 then
         Result := Invalid ("r", "|r| must be finite and below 1");
      elsif Pairs < 4 then
         Result := Invalid ("pairs", "at least 4 pairs are needed");
      else
         declare
            M    : constant Long_Float := Long_Float (Pairs) - 1.0;
            R2   : constant Long_Float := Rv * Rv;
            Z    : constant Long_Float :=
              0.5 * Fun.Log ((1.0 + Rv) / (1.0 - Rv));
            Zbar : constant Long_Float :=
              Z
              + Rv
                / (2.0 * M)
                * (1.0
                   + (5.0 + R2) / (4.0 * M)
                   + (11.0 + 2.0 * R2 + 3.0 * R2 * R2) / (8.0 * M * M));
            Sz2  : constant Long_Float :=
              1.0
              / M
              * (1.0
                 + (4.0 - R2) / (2.0 * M)
                 + (22.0 - 6.0 * R2 - 3.0 * R2 * R2) / (6.0 * M * M));
            Sz   : constant Long_Float := Fun.Sqrt (Sz2);
         begin
            Item.Lower_Error := Real (abs (Fun.Tanh (Zbar - Sz) - Rv));
            Item.Upper_Error := Real (abs (Fun.Tanh (Zbar + Sz) - Rv));
            Result := (Ok => True);
         end;
      end if;
   end Correlation_Interval;

   ----------------------
   -- Damped random walk --
   ----------------------

   function Positive_Outcome (Name : String; V : Long_Float) return Outcome
   is (if Fin (V) and then V > 0.0
       then Outcome'(Ok => True)
       else Invalid (Name, "must be finite and above 0"));

   function Non_Negative_Outcome (Name : String; V : Long_Float) return Outcome
   is (if Fin (V) and then V >= 0.0
       then Outcome'(Ok => True)
       else Invalid (Name, "must be finite and not negative"));

   procedure Drw_From_Driving_Amplitude
     (Sigma_Hat, Tau : Real; Item : out Walk; Result : out Outcome) is
   begin
      Item := (others => <>);
      Result := Positive_Outcome ("sigma_hat", Long_Float (Sigma_Hat));
      if Result.Ok then
         Result := Positive_Outcome ("tau", Long_Float (Tau));
      end if;
      if Result.Ok then
         Item :=
           (Std_Dev =>
              Real
                (Long_Float (Sigma_Hat) * Fun.Sqrt (Long_Float (Tau) / 2.0)),
            Tau     => Tau);
      end if;
   end Drw_From_Driving_Amplitude;

   procedure Drw_From_Sf_Infinity
     (Sf_Infinity, Tau : Real; Item : out Walk; Result : out Outcome) is
   begin
      Item := (others => <>);
      Result := Positive_Outcome ("sf_infinity", Long_Float (Sf_Infinity));
      if Result.Ok then
         Result := Positive_Outcome ("tau", Long_Float (Tau));
      end if;
      if Result.Ok then
         Item :=
           (Std_Dev => Real (Long_Float (Sf_Infinity) / Fun.Sqrt (2.0)),
            Tau     => Tau);
      end if;
   end Drw_From_Sf_Infinity;

   procedure Parts (W : Walk; S, Tau : out Long_Float; Result : out Outcome) is
   begin
      S := Long_Float (W.Std_Dev);
      Tau := Long_Float (W.Tau);
      Result := Positive_Outcome ("walk.std_dev", S);
      if Result.Ok then
         Result := Positive_Outcome ("walk.tau", Tau);
      end if;
   end Parts;

   procedure Lag_Of (Lag : Real; L : out Long_Float; Result : out Outcome) is
   begin
      L := abs Long_Float (Lag);
      Result :=
        (if Fin (Long_Float (Lag))
         then Outcome'(Ok => True)
         else Invalid ("lag", "must be finite"));
   end Lag_Of;

   procedure Uncertainties
     (Us_In, Ut_In : Real; Us, Ut : out Long_Float; Result : out Outcome) is
   begin
      Us := Long_Float (Us_In);
      Ut := Long_Float (Ut_In);
      Result := Non_Negative_Outcome ("std_dev_u", Us);
      if Result.Ok then
         Result := Non_Negative_Outcome ("tau_u", Ut);
      end if;
   end Uncertainties;

   function Hypot (X, Y : Long_Float) return Long_Float
   is (Fun.Sqrt (X * X + Y * Y));

   procedure Drw_Covariance
     (Lag : Real; W : Walk; Value : out Real; Result : out Outcome)
   is
      L, S, Tau : Long_Float;
   begin
      Value := 0.0;
      Lag_Of (Lag, L, Result);
      if Result.Ok then
         Parts (W, S, Tau, Result);
      end if;
      if Result.Ok then
         Value := Real (S * S * Fun.Exp (-L / Tau));
      end if;
   end Drw_Covariance;

   procedure Drw_Covariance_U
     (Lag                : Real;
      W                  : Walk;
      Std_Dev_U, Tau_U   : Real;
      Value, Uncertainty : out Real;
      Result             : out Outcome)
   is
      L, S, Tau, Us, Ut, E, Ds, Dt : Long_Float;
   begin
      Value := 0.0;
      Uncertainty := 0.0;
      Lag_Of (Lag, L, Result);
      if Result.Ok then
         Parts (W, S, Tau, Result);
      end if;
      if Result.Ok then
         Uncertainties (Std_Dev_U, Tau_U, Us, Ut, Result);
      end if;
      if Result.Ok then
         E := Fun.Exp (-L / Tau);
         Ds := 2.0 * S * E;
         Dt := S * S * E * L / (Tau * Tau);
         Value := Real (S * S * E);
         Uncertainty := Real (Hypot (Ds * Us, Dt * Ut));
      end if;
   end Drw_Covariance_U;

   procedure Drw_Structure_Function
     (Lag : Real; W : Walk; Value : out Real; Result : out Outcome)
   is
      L, S, Tau : Long_Float;
   begin
      Value := 0.0;
      Lag_Of (Lag, L, Result);
      if Result.Ok then
         Parts (W, S, Tau, Result);
      end if;
      if Result.Ok then
         Value := Real (Fun.Sqrt (2.0) * S * Fun.Sqrt (-C_Expm1 (-L / Tau)));
      end if;
   end Drw_Structure_Function;

   procedure Drw_Structure_Function_U
     (Lag                : Real;
      W                  : Walk;
      Std_Dev_U, Tau_U   : Real;
      Value, Uncertainty : out Real;
      Result             : out Outcome)
   is
      L, S, Tau, Us, Ut, U, Root, R2, Ds, Dt : Long_Float;
   begin
      Value := 0.0;
      Uncertainty := 0.0;
      Lag_Of (Lag, L, Result);
      if Result.Ok then
         Parts (W, S, Tau, Result);
      end if;
      if Result.Ok then
         Uncertainties (Std_Dev_U, Tau_U, Us, Ut, Result);
      end if;
      if Result.Ok then
         U := -C_Expm1 (-L / Tau);
         if U /= 0.0 then
            Root := Fun.Sqrt (U);
            R2 := Fun.Sqrt (2.0);
            Ds := R2 * Root;
            Dt :=
              -R2 * S * Fun.Exp (-L / Tau) * L / (Tau * Tau) / (2.0 * Root);
            Value := Real (R2 * S * Root);
            Uncertainty := Real (Hypot (Ds * Us, Dt * Ut));
         end if;
      end if;
   end Drw_Structure_Function_U;

   procedure Frequency_Of
     (Frequency : Real; F_Out : out Long_Float; Result : out Outcome) is
   begin
      F_Out := Long_Float (Frequency);
      Result := Non_Negative_Outcome ("frequency", F_Out);
   end Frequency_Of;

   procedure Drw_Power
     (Frequency : Real; W : Walk; Value : out Real; Result : out Outcome)
   is
      Fr, S, Tau, A : Long_Float;
   begin
      Value := 0.0;
      Frequency_Of (Frequency, Fr, Result);
      if Result.Ok then
         Parts (W, S, Tau, Result);
      end if;
      if Result.Ok then
         A := 2.0 * Pi * Tau * Fr;
         Value := Real (4.0 * S * S * Tau / (1.0 + A * A));
      end if;
   end Drw_Power;

   procedure Drw_Power_U
     (Frequency          : Real;
      W                  : Walk;
      Std_Dev_U, Tau_U   : Real;
      Value, Uncertainty : out Real;
      Result             : out Outcome)
   is
      Fr, S, Tau, Us, Ut, A, D, Ds, Dt : Long_Float;
   begin
      Value := 0.0;
      Uncertainty := 0.0;
      Frequency_Of (Frequency, Fr, Result);
      if Result.Ok then
         Parts (W, S, Tau, Result);
      end if;
      if Result.Ok then
         Uncertainties (Std_Dev_U, Tau_U, Us, Ut, Result);
      end if;
      if Result.Ok then
         A := 2.0 * Pi * Tau * Fr;
         D := 1.0 + A * A;
         Ds := 8.0 * S * Tau / D;
         Dt := 4.0 * S * S * (1.0 - A * A) / (D * D);
         Value := Real (4.0 * S * S * Tau / D);
         Uncertainty := Real (Hypot (Ds * Us, Dt * Ut));
      end if;
   end Drw_Power_U;

   procedure Power_Law_Args
     (Frequency, Amplitude, Bend, Lo, Hi : Real;
      X                                  : out Long_Float;
      Result                             : out Outcome) is
   begin
      X := 0.0;
      Result := Positive_Outcome ("frequency", Long_Float (Frequency));
      if Result.Ok then
         Result := Positive_Outcome ("amplitude", Long_Float (Amplitude));
      end if;
      if Result.Ok then
         Result := Positive_Outcome ("bend_frequency", Long_Float (Bend));
      end if;
      if Result.Ok
        and then not (Fin (Long_Float (Lo)) and then Fin (Long_Float (Hi)))
      then
         Result := Invalid ("slope", "must be finite");
      end if;
      if Result.Ok then
         X := Long_Float (Frequency) / Long_Float (Bend);
      end if;
   end Power_Law_Args;

   procedure Bending_Power_Law
     (Frequency, Amplitude, Bend_Frequency, Slope_Low, Slope_High : Real;
      Value                                                       : out Real;
      Result                                                      :
        out Outcome)
   is
      X  : Long_Float;
      Lo : constant Long_Float := Long_Float (Slope_Low);
      Hi : constant Long_Float := Long_Float (Slope_High);
   begin
      Value := 0.0;
      Power_Law_Args
        (Frequency,
         Amplitude,
         Bend_Frequency,
         Slope_Low,
         Slope_High,
         X,
         Result);
      if Result.Ok and then Hi <= Lo then
         Result := Invalid ("slope_high", "must be above slope_low");
      end if;
      if Result.Ok then
         Value :=
           Real
             (Long_Float (Amplitude)
              * Fun."**" (X, -Lo)
              / (1.0 + Fun."**" (X, Hi - Lo)));
      end if;
   end Bending_Power_Law;

   procedure Broken_Power_Law
     (Frequency, Amplitude, Break_Frequency, Slope_Low, Slope_High : Real;
      Value                                                        : out Real;
      Result                                                       :
        out Outcome)
   is
      X     : Long_Float;
      Slope : Long_Float;
   begin
      Value := 0.0;
      Power_Law_Args
        (Frequency,
         Amplitude,
         Break_Frequency,
         Slope_Low,
         Slope_High,
         X,
         Result);
      if Result.Ok then
         Slope :=
           (if X <= 1.0
            then Long_Float (Slope_Low)
            else Long_Float (Slope_High));
         Value := Real (Long_Float (Amplitude) * Fun."**" (X, -Slope));
      end if;
   end Broken_Power_Law;

   --  Checks the samples of the likelihood functions.
   function Samples_Outcome
     (T, Y, S : Real_Array; Need_Y : Boolean) return Outcome is
   begin
      if T'Length = 0 then
         return Invalid ("t", "needs at least 1 sample");
      elsif Need_Y and then Y'Length /= T'Length then
         return Length_Of ("y", T'Length, Y'Length);
      elsif S'Length /= 1 and then S'Length /= T'Length then
         return Length_Of ("std_dev", T'Length, S'Length);
      elsif not All_Finite (T) or else not Strictly_Increasing (T) then
         return Invalid ("t", "must be finite and strictly increasing");
      elsif Need_Y and then not All_Finite (Y) then
         return Invalid ("y", "must be finite");
      end if;
      for I in S'Range loop
         if not Fin (Long_Float (S (I))) or else S (I) < 0.0 then
            return
              Invalid
                ("std_dev", "each value must be finite and not negative");
         end if;
      end loop;
      return (Ok => True);
   end Samples_Outcome;

   procedure Step_State
     (P, Fv, S2, Sigma2, Dt, Tau : Long_Float; R, Pn : out Long_Float) is
   begin
      R := Fun.Exp (-Dt / Tau);
      Pn := Sigma2 * (-C_Expm1 (-2.0 * Dt / Tau)) + R * R * P * S2 / Fv;
   end Step_State;

   procedure Likelihood
     (T, Y, S            : Real_Array;
      Mean, Sigma_V, Tau : Long_Float;
      Sum                : out Long_Float;
      Result             : out Outcome)
   is
      Sigma2           : constant Long_Float := Sigma_V * Sigma_V;
      H                : Long_Float := 0.0;
      P                : Long_Float := Sigma2;
      Si, Fv, V, R, Pn : Long_Float;
   begin
      Sum := 0.0;
      Result := (Ok => True);
      for I in 0 .. T'Length - 1 loop
         Si := Sigma (S, I);
         Fv := P + Si * Si;
         if not (Fin (Fv) and then Fv > 0.0) then
            Result := Overflow_In ("drw_log_likelihood");
            return;
         end if;
         V := F (Y, I) - Mean - H;
         Sum := Sum - (Fun.Log (2.0 * Pi * Fv) + V * V / Fv) / 2.0;
         if I + 1 < T'Length then
            Step_State
              (P, Fv, Si * Si, Sigma2, F (T, I + 1) - F (T, I), Tau, R, Pn);
            H := R * (H + P / Fv * V);
            P := Pn;
         end if;
      end loop;
   end Likelihood;

   procedure Drw_Log_Likelihood
     (T, Y, Std_Dev : Real_Array;
      Mean          : Real;
      W             : Walk;
      Value         : out Real;
      Result        : out Outcome)
   is
      S, Tau, Ll : Long_Float;
   begin
      Value := 0.0;
      Result := Samples_Outcome (T, Y, Std_Dev, True);
      if Result.Ok and then not Fin (Long_Float (Mean)) then
         Result := Invalid ("mean", "must be finite");
      end if;
      if Result.Ok then
         Parts (W, S, Tau, Result);
      end if;
      if Result.Ok then
         Likelihood (T, Y, Std_Dev, Long_Float (Mean), S, Tau, Ll, Result);
      end if;
      if Result.Ok then
         Value := Real (Ll);
      end if;
   end Drw_Log_Likelihood;

   procedure Drw_Fit_Mean
     (T, Y, Std_Dev : Real_Array;
      W             : Walk;
      Item          : out Drw_Mean_Value;
      Result        : out Outcome)
   is
      S, Tau, Sigma2, Hy, Hw, P, A, B, Si, Fv, V, Wt, R, Pn, Mean, Ll :
        Long_Float;
   begin
      Item := (others => <>);
      Result := Samples_Outcome (T, Y, Std_Dev, True);
      if Result.Ok then
         Parts (W, S, Tau, Result);
      end if;
      if not Result.Ok then
         return;
      end if;
      Sigma2 := S * S;
      Hy := 0.0;
      Hw := 0.0;
      P := Sigma2;
      A := 0.0;
      B := 0.0;
      for I in 0 .. T'Length - 1 loop
         Si := Sigma (Std_Dev, I);
         Fv := P + Si * Si;
         if not (Fin (Fv) and then Fv > 0.0) then
            Result := Overflow_In ("drw_log_likelihood");
            return;
         end if;
         V := F (Y, I) - Hy;
         Wt := 1.0 - Hw;
         A := A + Wt * Wt / Fv;
         B := B + Wt * V / Fv;
         if I + 1 < T'Length then
            Step_State
              (P, Fv, Si * Si, Sigma2, F (T, I + 1) - F (T, I), Tau, R, Pn);
            Hy := R * (Hy + P / Fv * V);
            Hw := R * (Hw + P / Fv * Wt);
            P := Pn;
         end if;
      end loop;
      Mean := B / A;
      Likelihood (T, Y, Std_Dev, Mean, S, Tau, Ll, Result);
      if Result.Ok then
         Item :=
           (Mean           => Real (Mean),
            Std_Err        => Real (1.0 / Fun.Sqrt (A)),
            Log_Likelihood => Real (Ll));
      end if;
   end Drw_Fit_Mean;

   --  SplitMix64 with Box-Muller (the cosine value).
   function Next
     (G : in out Interfaces.Unsigned_64) return Interfaces.Unsigned_64
   is
      Z : Interfaces.Unsigned_64;
   begin
      G := G + 16#9E37_79B9_7F4A_7C15#;
      Z := G;
      Z := (Z xor Interfaces.Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
      Z := (Z xor Interfaces.Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
      return Z xor Interfaces.Shift_Right (Z, 31);
   end Next;

   function Normal (G : in out Interfaces.Unsigned_64) return Long_Float is
      W1    : constant Interfaces.Unsigned_64 := Next (G);
      W2    : constant Interfaces.Unsigned_64 := Next (G);
      Scale : constant Long_Float := 1.0 / 9007199254740992.0;
      U1    : constant Long_Float :=
        Long_Float (Interfaces.Shift_Right (W1, 11) + 1) * Scale;
      U2    : constant Long_Float :=
        Long_Float (Interfaces.Shift_Right (W2, 11)) * Scale;
   begin
      return Fun.Sqrt (-2.0 * Fun.Log (U1)) * Fun.Cos (2.0 * Pi * U2);
   end Normal;

   procedure Drw_Simulate
     (T, Std_Dev : Real_Array;
      Mean       : Real;
      W          : Walk;
      Seed       : Interfaces.Unsigned_64;
      Out_Buf    : in out Real_Array;
      Result     : out Outcome)
   is
      S, Tau, Q, G, E, Dt, R : Long_Float;
      Rng                    : Interfaces.Unsigned_64 := Seed;
      Empty                  : constant Real_Array (0 .. -1) := [];
   begin
      Result := Samples_Outcome (T, Empty, Std_Dev, False);
      if Result.Ok and then Out_Buf'Length /= T'Length then
         Result := Length_Of ("out", T'Length, Out_Buf'Length);
      end if;
      if Result.Ok and then not Fin (Long_Float (Mean)) then
         Result := Invalid ("mean", "must be finite");
      end if;
      if Result.Ok then
         Parts (W, S, Tau, Result);
      end if;
      if not Result.Ok then
         return;
      end if;
      Q := 0.0;
      for I in 0 .. T'Length - 1 loop
         G := Normal (Rng);
         E := Normal (Rng);
         if I = 0 then
            Q := S * G;
         else
            Dt := F (T, I) - F (T, I - 1);
            R := Fun.Exp (-Dt / Tau);
            Q := R * Q + S * Fun.Sqrt (-C_Expm1 (-2.0 * Dt / Tau)) * G;
         end if;
         Out_Buf (Out_Buf'First + I) :=
           Real (Long_Float (Mean) + Q + Sigma (Std_Dev, I) * E);
      end loop;
   end Drw_Simulate;

end Ricemath_Spectral_Est.Lightcurve;
