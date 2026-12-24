with Ada.Numerics;
with Ricemath_Spectral_Est.Float_Ops;
with Ricemath_Spectral_Est.Taper;

package body Ricemath_Spectral_Est.Multitaper
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package LF is new Ricemath_Spectral_Est.Float_Ops (Long_Float);
   package RO is new Ricemath_Spectral_Est.Float_Ops (Real);
   package TP is new Ricemath_Spectral_Est.Taper (Long_Float, F64_Array);

   Tau : constant Long_Float := 2.0 * Long_Float (Ada.Numerics.Pi);

   --  Where each part of the scratch starts (an index into the scratch).
   type Layout is record
      N, Count : Natural;
      Tapers   : Natural;  --  Count tapers of N values
      Ratios   : Natural;  --  Count energy ratios
      Dpss     : Natural;  --  3 * N values of work
      Re, Im   : Natural;  --  Count values each
      Weight   : Natural;  --  Count values
      Table    : Natural;  --  sin and cos of 2 pi r / n, 2 values for r
   end record;

   function Real_Of (N : Natural) return Long_Float
   is (Long_Float (N));

   function Overflow_Multi return Outcome
   is (Overflow_In ("multitaper"));

   --  A value of the result type, or the overflow error.
   procedure To_Real
     (Value : Long_Float; Item : out Real; Result : in out Outcome) is
   begin
      Item := 0.0;
      if Value - Value = 0.0 and then abs Value <= Long_Float (Real'Last) then
         Item := RO.From_F64 (Value);
      else
         Result := Overflow_Multi;
      end if;
   end To_Real;

   --  Checks of the inputs, in the order of the Rust function.
   procedure Check
     (X      : Real_Array;
      Rate   : Real;
      Set    : Tapers;
      Bins   : out Natural;
      Result : out Outcome)
   is
      N    : constant Natural := X'Length;
      Half : constant Long_Float := RO.To_F64 (Set.Half_Bandwidth);
   begin
      Bins := N / 2 + 1;
      Result := (Ok => True);
      if not RO.Is_Finite (Rate) or else Rate <= 0.0 then
         Result := Invalid ("rate", "must be finite and positive");
      elsif N = 0 then
         Result := Invalid ("x", "length must be in 1..=u32::MAX");
      elsif not (for all V of X => RO.Is_Finite (V)) then
         Result := Invalid ("x", "each sample must be finite");
      elsif Set.Count = 0 or else Set.Count > N then
         Result := Invalid ("tapers", "count must be in 1..=n");
      elsif not (RO.Is_Finite (Set.Half_Bandwidth)
                 and then Half > 0.0
                 and then Half < Real_Of (N) / 2.0)
      then
         Result := Invalid ("tapers", "half_bandwidth must be in (0, n/2)");
      end if;
   end Check;

   function Buffer (Name : String; Needed, Found : Natural) return Outcome
   is (if Found < Needed
       then Length_Of (Name, Needed, Found)
       else (Ok => True));

   --  The values (sin, cos) of 2 pi r / n; exact at the quarter turns.
   procedure Exact (R, N : Natural; Sin, Cos : out Long_Float) is
   begin
      if R = 0 then
         Sin := 0.0;
         Cos := 1.0;
      elsif 2 * R = N then
         Sin := 0.0;
         Cos := -1.0;
      elsif 4 * R = N then
         Sin := 1.0;
         Cos := 0.0;
      elsif 4 * R = 3 * N then
         Sin := -1.0;
         Cos := 0.0;
      else
         LF.Sin_Cos (Tau * Real_Of (R) / Real_Of (N), Sin, Cos);
      end if;
   end Exact;

   --  Sets the layout, fills the table and computes the tapers.
   procedure Prepare
     (N       : Natural;
      Set     : Tapers;
      Scratch : in out F64_Array;
      L       : out Layout;
      Result  : out Outcome)
   is
      Count : constant Natural := Set.Count;
      Total : constant Long_Long_Integer :=
        Long_Long_Integer (Count)
        * Long_Long_Integer (N + 4)
        + 5 * Long_Long_Integer (N);
      F     : constant Natural := Scratch'First;
   begin
      L := (others => 0);
      if Total > Long_Long_Integer (Natural'Last) then
         Result := Overflow_Multi;
         return;
      end if;
      Result := Buffer ("scratch", Natural (Total), Scratch'Length);
      if not Result.Ok then
         return;
      end if;
      L.N := N;
      L.Count := Count;
      L.Tapers := F;
      L.Ratios := L.Tapers + N * Count;
      L.Dpss := L.Ratios + Count;
      L.Re := L.Dpss + 3 * N;
      L.Im := L.Re + Count;
      L.Weight := L.Im + Count;
      L.Table := L.Weight + Count;
      for R in 0 .. N - 1 loop
         Exact
           (R, N, Scratch (L.Table + 2 * R), Scratch (L.Table + 2 * R + 1));
      end loop;
      TP.Dpss
        (RO.To_F64 (Set.Half_Bandwidth),
         Count,
         Scratch (L.Tapers .. L.Ratios - 1),
         Scratch (L.Ratios .. L.Dpss - 1),
         Scratch (L.Dpss .. L.Re - 1),
         Result);
   end Prepare;

   --  The tapered transforms of X at bin K, in the Re and Im parts.
   procedure Transforms
     (X : Real_Array; L : Layout; S : in out F64_Array; K : Natural)
   is
      N    : constant Natural := L.N;
      Step : constant Natural := K mod N;
   begin
      for T in 0 .. L.Count - 1 loop
         declare
            Sum_Re : Long_Float := 0.0;
            Sum_Im : Long_Float := 0.0;
            R      : Natural := 0;
         begin
            for J in 0 .. N - 1 loop
               declare
                  Weighted : constant Long_Float :=
                    RO.To_F64 (X (X'First + J)) * S (L.Tapers + T * N + J);
               begin
                  Sum_Re := Sum_Re + Weighted * S (L.Table + 2 * R + 1);
                  Sum_Im := Sum_Im + Weighted * S (L.Table + 2 * R);
               end;
               R := (if R + Step < N then R + Step else R + Step - N);
            end loop;
            S (L.Re + T) := Sum_Re;
            S (L.Im + T) := Sum_Im;
         end;
      end loop;
   end Transforms;

   function Single (Re, Im, Rate : Long_Float) return Long_Float
   is ((Re * Re + Im * Im) / Rate);

   --  The weights for the spectrum S; returns the sum of the weights.
   function Set_Weights
     (L : Layout; S : in out F64_Array; Spec, Noise : Long_Float)
      return Long_Float
   is
      Bottom : Long_Float := 0.0;
   begin
      for T in 0 .. L.Count - 1 loop
         declare
            Lambda      : constant Long_Float := S (L.Ratios + T);
            Denominator : constant Long_Float :=
              Lambda * Spec + (1.0 - Lambda) * Noise;
            D           : constant Long_Float :=
              (if Denominator > 0.0
               then LF.Sqrt (Lambda) * Spec / Denominator
               else 0.0);
            W           : constant Long_Float :=
              (if Denominator > 0.0 then D * D else 0.0);
         begin
            S (L.Weight + T) := W;
            Bottom := Bottom + W;
         end;
      end loop;
      return Bottom;
   end Set_Weights;

   function Weighted_Mean
     (L : Layout; S : F64_Array; Rate : Long_Float) return Long_Float
   is
      Top    : Long_Float := 0.0;
      Bottom : Long_Float := 0.0;
   begin
      for T in 0 .. L.Count - 1 loop
         Top :=
           Top + S (L.Weight + T) * Single (S (L.Re + T), S (L.Im + T), Rate);
      end loop;
      for T in 0 .. L.Count - 1 loop
         Bottom := Bottom + S (L.Weight + T);
      end loop;
      return Top / Bottom;
   end Weighted_Mean;

   --  The spectrum value of the current bin; the weights stay in the scratch.
   function Adapt
     (L        : Layout;
      S        : in out F64_Array;
      Noise    : Long_Float;
      Rate     : Long_Float;
      Adaptive : Boolean) return Long_Float
   is
      Spec  : Long_Float := 0.0;
      Using : constant Natural := Natural'Min (L.Count, 2);
   begin
      if not Adaptive then
         for T in 0 .. L.Count - 1 loop
            S (L.Weight + T) := 1.0;
         end loop;
         return Weighted_Mean (L, S, Rate);
      end if;
      for T in 0 .. Using - 1 loop
         Spec := Spec + Single (S (L.Re + T), S (L.Im + T), Rate);
      end loop;
      Spec := Spec / Real_Of (Using);
      for Pass in 1 .. 2000 loop
         exit when Set_Weights (L, S, Spec, Noise) <= 0.0;
         declare
            Next   : constant Long_Float := Weighted_Mean (L, S, Rate);
            Change : constant Long_Float := abs (Next - Spec);
         begin
            Spec := Next;
            exit when Change <= 1.0e-13 * abs Spec;
         end;
      end loop;
      --  The weights of the final value are the ones the derivative holds.
      if Set_Weights (L, S, Spec, Noise) > 0.0 then
         return Weighted_Mean (L, S, Rate);
      end if;
      return Spec;
   end Adapt;

   function Mean_Square (X : Real_Array; Rate : Long_Float) return Long_Float
   is
      Sum : Long_Float := 0.0;
   begin
      for V of X loop
         Sum := Sum + RO.To_F64 (V) * RO.To_F64 (V);
      end loop;
      return Sum / Real_Of (X'Length) / Rate;
   end Mean_Square;

   procedure Run
     (X        : Real_Array;
      Rate     : Real;
      Set      : Tapers;
      Adaptive : Boolean;
      Power    : in out Real_Array;
      Scratch  : in out F64_Array;
      Result   : out Outcome)
   is
      Bins : Natural;
      L    : Layout;
   begin
      Check (X, Rate, Set, Bins, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Buffer ("power", Bins, Power'Length);
      if not Result.Ok then
         return;
      end if;
      Prepare (X'Length, Set, Scratch, L, Result);
      if not Result.Ok then
         return;
      end if;
      declare
         Rate64 : constant Long_Float := RO.To_F64 (Rate);
         Noise  : constant Long_Float := Mean_Square (X, Rate64);
      begin
         for K in 0 .. Bins - 1 loop
            Transforms (X, L, Scratch, K);
            To_Real
              (Adapt (L, Scratch, Noise, Rate64, Adaptive),
               Power (Power'First + K),
               Result);
            exit when not Result.Ok;
         end loop;
      end;
   end Run;

   procedure Multitaper
     (X       : Real_Array;
      Rate    : Real;
      Set     : Tapers;
      Power   : in out Real_Array;
      Scratch : in out F64_Array;
      Result  : out Outcome) is
   begin
      Run (X, Rate, Set, False, Power, Scratch, Result);
   end Multitaper;

   procedure Multitaper_Adaptive
     (X       : Real_Array;
      Rate    : Real;
      Set     : Tapers;
      Power   : in out Real_Array;
      Scratch : in out F64_Array;
      Result  : out Outcome) is
   begin
      Run (X, Rate, Set, True, Power, Scratch, Result);
   end Multitaper_Adaptive;

   function Taper_Sum
     (L : Layout; S : F64_Array; T : Natural) return Long_Float
   is
      Sum : Long_Float := 0.0;
   begin
      for J in 0 .. L.N - 1 loop
         Sum := Sum + S (L.Tapers + T * L.N + J);
      end loop;
      return Sum;
   end Taper_Sum;

   --  The F statistic at the bin of the current transforms.
   function F_Value
     (L : Layout; S : F64_Array; Flats : Long_Float) return Long_Float
   is
      Line_Re : Long_Float := 0.0;
      Line_Im : Long_Float := 0.0;
      Rest    : Long_Float := 0.0;
   begin
      for T in 0 .. L.Count - 1 loop
         Line_Re := Line_Re + Taper_Sum (L, S, T) * S (L.Re + T) / Flats;
         Line_Im := Line_Im + Taper_Sum (L, S, T) * S (L.Im + T) / Flats;
      end loop;
      for T in 0 .. L.Count - 1 loop
         declare
            Sum : constant Long_Float := Taper_Sum (L, S, T);
            Dr  : constant Long_Float := S (L.Re + T) - Line_Re * Sum;
            Di  : constant Long_Float := S (L.Im + T) - Line_Im * Sum;
         begin
            Rest := Rest + (Dr * Dr + Di * Di);
         end;
      end loop;
      declare
         Top : constant Long_Float :=
           Real_Of (L.Count - 1)
           * (Line_Re * Line_Re + Line_Im * Line_Im)
           * Flats;
      begin
         return (if Top = 0.0 then 0.0 else Top / Rest);
      end;
   end F_Value;

   procedure Multitaper_F_Test
     (X       : Real_Array;
      Rate    : Real;
      Set     : Tapers;
      F       : in out Real_Array;
      Scratch : in out F64_Array;
      Result  : out Outcome)
   is
      Bins  : Natural;
      L     : Layout;
      Flats : Long_Float := 0.0;
   begin
      Check (X, Rate, Set, Bins, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Buffer ("f", Bins, F'Length);
      if not Result.Ok then
         return;
      end if;
      if Set.Count < 2 then
         Result := Invalid ("tapers", "the F-test needs at least 2 tapers");
         return;
      end if;
      Prepare (X'Length, Set, Scratch, L, Result);
      if not Result.Ok then
         return;
      end if;
      for T in 0 .. Set.Count - 1 loop
         Flats :=
           Flats + Taper_Sum (L, Scratch, T) * Taper_Sum (L, Scratch, T);
      end loop;
      for K in 0 .. Bins - 1 loop
         Transforms (X, L, Scratch, K);
         To_Real (F_Value (L, Scratch, Flats), F (F'First + K), Result);
         exit when not Result.Ok;
      end loop;
   end Multitaper_F_Test;

   function Sigma (Std_Dev : Real_Array; I : Natural) return Long_Float
   is (if Std_Dev'Length = 0
       then 0.0
       elsif I < Std_Dev'Length
       then RO.To_F64 (Std_Dev (Std_Dev'First + I))
       else RO.To_F64 (Std_Dev (Std_Dev'First)));

   --  The variance of the power from the sample noise, and the bias sum.
   procedure Variance_Terms
     (Std_Dev  : Real_Array;
      L        : Layout;
      S        : F64_Array;
      K        : Natural;
      Rate     : Long_Float;
      Total    : Long_Float;
      Variance : out Long_Float;
      Expected : out Long_Float)
   is
      Step : constant Natural := K mod L.N;
      R    : Natural := 0;
   begin
      Variance := 0.0;
      Expected := 0.0;
      for J in 0 .. L.N - 1 loop
         declare
            Sin      : constant Long_Float := S (L.Table + 2 * R);
            Cos      : constant Long_Float := S (L.Table + 2 * R + 1);
            Sg       : constant Long_Float := Sigma (Std_Dev, J);
            Gradient : Long_Float := 0.0;
         begin
            R := (if R + Step < L.N then R + Step else R + Step - L.N);
            for T in 0 .. L.Count - 1 loop
               declare
                  W : constant Long_Float := S (L.Weight + T);
                  H : constant Long_Float := S (L.Tapers + T * L.N + J);
               begin
                  Gradient :=
                    Gradient
                    + W * 2.0 * H * (S (L.Re + T) * Cos + S (L.Im + T) * Sin);
                  Expected := Expected + W * H * H * Sg * Sg;
               end;
            end loop;
            declare
               G : constant Long_Float := Gradient * Sg / Total / Rate;
            begin
               Variance := Variance + G * G;
            end;
         end;
      end loop;
   end Variance_Terms;

   --  The checks of Multitaper_U that come after Check.
   procedure Check_U
     (N       : Natural;
      Std_Dev : Real_Array;
      Bins    : Natural;
      Lengths : Natural;
      Result  : out Outcome) is
   begin
      Result := (Ok => True);
      if Std_Dev'Length /= 1 and then Std_Dev'Length /= N then
         Result := Length_Of ("std_dev", N, Std_Dev'Length);
      elsif not (for all V of Std_Dev => RO.Is_Finite (V) and then V >= 0.0)
      then
         Result :=
           Invalid ("std_dev", "each value must be finite and nonnegative");
      elsif Lengths < Bins then
         Result := Length_Of ("uncertainty.std_dev", Bins, Lengths);
      end if;
   end Check_U;

   --  The power and its uncertainty at bin K, after Transforms.
   procedure Power_Bin
     (Std_Dev   : Real_Array;
      L         : Layout;
      S         : in out F64_Array;
      K         : Natural;
      Rate      : Long_Float;
      Noise     : Long_Float;
      Adaptive  : Boolean;
      Power     : out Real;
      Power_Std : out Real;
      Bias      : out Real;
      Dof       : out Real;
      Result    : in out Outcome)
   is
      Value                              : constant Long_Float :=
        Adapt (L, S, Noise, Rate, Adaptive);
      Total, Squares, Variance, Expected : Long_Float := 0.0;
      Edge                               : constant Boolean :=
        K = 0 or else (L.N mod 2 = 0 and then K = L.N / 2);
   begin
      Power_Std := 0.0;
      Bias := 0.0;
      Dof := 0.0;
      To_Real (Value, Power, Result);
      for T in 0 .. L.Count - 1 loop
         Total := Total + S (L.Weight + T);
      end loop;
      for T in 0 .. L.Count - 1 loop
         Squares := Squares + S (L.Weight + T) * S (L.Weight + T);
      end loop;
      Variance_Terms (Std_Dev, L, S, K, Rate, Total, Variance, Expected);
      if Result.Ok then
         To_Real (LF.Sqrt (Variance), Power_Std, Result);
      end if;
      if Result.Ok then
         To_Real (Expected / Total / Rate, Bias, Result);
      end if;
      if Result.Ok then
         To_Real
           ((if Edge then 1.0 else 2.0) * Total * Total / Squares,
            Dof,
            Result);
      end if;
   end Power_Bin;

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
      Result    : out Outcome)
   is
      Bins : Natural;
      L    : Layout;
      N    : constant Natural := X'Length;
   begin
      Check (X, Rate, Set, Bins, Result);
      if Result.Ok then
         Result := Buffer ("power", Bins, Power'Length);
      end if;
      if Result.Ok then
         Check_U (N, Std_Dev, Bins, Power_Std'Length, Result);
      end if;
      if Result.Ok then
         Result := Buffer ("uncertainty.bias", Bins, Bias'Length);
      end if;
      if Result.Ok then
         Result := Buffer ("uncertainty.degrees_of_freedom", Bins, Dof'Length);
      end if;
      if Result.Ok then
         Prepare (N, Set, Scratch, L, Result);
      end if;
      if not Result.Ok then
         return;
      end if;
      declare
         Rate64 : constant Long_Float := RO.To_F64 (Rate);
         Noise  : constant Long_Float := Mean_Square (X, Rate64);
      begin
         for K in 0 .. Bins - 1 loop
            Transforms (X, L, Scratch, K);
            Power_Bin
              (Std_Dev,
               L,
               Scratch,
               K,
               Rate64,
               Noise,
               Mode = Adaptive,
               Power (Power'First + K),
               Power_Std (Power_Std'First + K),
               Bias (Bias'First + K),
               Dof (Dof'First + K),
               Result);
            exit when not Result.Ok;
         end loop;
      end;
   end Multitaper_U;

end Ricemath_Spectral_Est.Multitaper;
