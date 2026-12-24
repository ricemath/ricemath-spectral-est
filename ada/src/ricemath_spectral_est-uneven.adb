with Ada.Numerics;
with Ricemath_Spectral_Est.Float_Ops;
with Ricemath_Spectral_Est.Spread;

package body Ricemath_Spectral_Est.Uneven
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Ops is new Ricemath_Spectral_Est.Float_Ops (Real);
   package Long_Ops is new Ricemath_Spectral_Est.Float_Ops (Long_Float);
   package Sp is new Ricemath_Spectral_Est.Spread (Real, Real_Array);

   Tau : constant Long_Float := 2.0 * Ada.Numerics.Pi;

   Max_Terms : constant := 4;
   Max_Cols  : constant := 2 * Max_Terms;

   --  A pivot below this part of its diagonal marks a dependent column.
   Pivot : constant Long_Float := 1.0E-12;

   Real_Max : constant Long_Float := Long_Float (Real'Last);

   subtype Col_Index is Natural range 0 .. Max_Cols - 1;
   type Col_Vector is array (Col_Index) of Long_Float;
   type Col_Matrix is array (Col_Index, Col_Index) of Long_Float;
   type Mult_Array is array (0 .. Max_Cols) of Long_Float;
   type Term_Array is array (0 .. Max_Terms) of Long_Float;
   type Flags is array (Col_Index) of Boolean;

   function Is_Fin (V : Long_Float) return Boolean
   is (abs V <= Long_Float'Last);

   function Real_Of (N : Natural) return Long_Float
   is (Long_Float (N));

   --  Sample J of V in Long_Float, or NaN past the end.
   function Value (V : Real_Array; J : Natural) return Long_Float is
      Nan : constant Long_Float :=
        Long_Float'Last * 2.0 - Long_Float'Last * 2.0;
   begin
      if J < V'Length then
         return Long_Float (V (V'First + J));
      end if;
      return Nan;
   end Value;

   --  Standard uncertainty of sample J, or the first one, or NaN.
   function Sigma (S : Real_Array; J : Natural) return Long_Float is
   begin
      if J < S'Length then
         return Value (S, J);
      end if;
      return Value (S, 0);
   end Sigma;

   function Weight (S : Real_Array; J : Natural) return Long_Float is
      V : constant Long_Float := Sigma (S, J);
   begin
      return 1.0 / (V * V);
   end Weight;

   function Fits (V : Long_Float) return Boolean
   is (abs V <= Real_Max);

   function Overflow return Outcome
   is (Overflow_In ("lomb_scargle"));

   function Options_Ok (O : Lomb_Scargle_Options) return Boolean
   is (O.Terms in 1 .. Max_Terms);

   function Mean_Columns (O : Lomb_Scargle_Options) return Natural
   is (if O.Fit_Mean then 1 else 0);

   function Power_Len (Name : String; Needed, Found : Natural) return Outcome
   is (if Found < Needed
       then Length_Of (Name, Needed, Found)
       else (Ok => True));

   --  The checked inputs and the sums that do not depend on the frequency.
   type Prep_Data is record
      Ybar  : Long_Float := 0.0;   --  weighted mean of y, or 0
      Base  : Long_Float := 0.0;   --  chi2 without waves
      Total : Long_Float := 0.0;   --  sum of the weights
   end record;

   --  The length and value checks of the inputs, in the Rust order.
   function Check_Inputs
     (T, Y, Std_Dev, Frequencies : Real_Array; O : Lomb_Scargle_Options)
      return Outcome
   is
      N      : constant Natural := T'Length;
      Needed : constant Natural := 2 * O.Terms + Mean_Columns (O) + 1;
   begin
      if not Options_Ok (O) then
         return Invalid ("options", "terms must be from 1 to 4");
      elsif Y'Length /= N then
         return Length_Of ("y", N, Y'Length);
      elsif N < Needed then
         return Length_Of ("t", Needed, N);
      elsif Std_Dev'Length /= 1 and then Std_Dev'Length /= N then
         return Length_Of ("std_dev", N, Std_Dev'Length);
      elsif not (for all S of Std_Dev => Ops.Is_Finite (S) and then S > 0.0)
      then
         return Invalid ("std_dev", "each value must be finite and above 0");
      elsif not (for all V of T => Ops.Is_Finite (V)) then
         return Invalid ("t", "each time must be finite");
      elsif not (for all V of Y => Ops.Is_Finite (V)) then
         return Invalid ("y", "each value must be finite");
      elsif not (for all F of Frequencies =>
                   Ops.Is_Finite (F) and then F >= 0.0)
      then
         return
           Invalid
             ("frequencies", "each frequency must be finite and not negative");
      end if;
      return (Ok => True);
   end Check_Inputs;

   procedure Prepare
     (T, Y, Std_Dev, Frequencies : Real_Array;
      O                          : Lomb_Scargle_Options;
      Prep                       : out Prep_Data;
      Result                     : out Outcome)
   is
      Total, Weighted, W, D : Long_Float := 0.0;
   begin
      Prep := (others => 0.0);
      Result := Check_Inputs (T, Y, Std_Dev, Frequencies, O);
      if not Result.Ok then
         return;
      end if;
      for J in 0 .. T'Length - 1 loop
         W := Weight (Std_Dev, J);
         Total := Total + W;
         Weighted := Weighted + W * Value (Y, J);
      end loop;
      if not (Is_Fin (Total) and then Total > 0.0 and then Is_Fin (Weighted))
      then
         Result := Invalid ("std_dev", "the weights do not fit in f64");
         return;
      end if;
      Prep.Total := Total;
      Prep.Ybar := (if O.Fit_Mean then Weighted / Total else 0.0);
      for J in 0 .. T'Length - 1 loop
         D := Value (Y, J) - Prep.Ybar;
         Prep.Base := Prep.Base + Weight (Std_Dev, J) * D * D;
      end loop;
      if not (Is_Fin (Prep.Base) and then Prep.Base > 0.0) then
         Result := Invalid ("y", "the samples have no variance to explain");
      end if;
   end Prepare;

   --  Weighted sums at one frequency, by harmonic multiple.
   type Sums_Data is record
      C  : Mult_Array :=
        [others => 0.0];  --  sum w cos (2 pi m f t); C (0) = sum w
      S  : Mult_Array := [others => 0.0];  --  sum w sin (2 pi m f t)
      Yc : Term_Array := [others => 0.0];  --  sum w yc cos (2 pi j f t)
      Ys : Term_Array := [others => 0.0];  --  sum w yc sin (2 pi j f t)
   end record;

   --  The sum of the weights times the column A (even: cosine, odd: sine).
   function Column (S : Sums_Data; A : Natural) return Long_Float
   is (if A mod 2 = 0 then S.C (A / 2 + 1) else S.S (A / 2 + 1));

   --  The same times yc.
   function Cross (S : Sums_Data; A : Natural) return Long_Float
   is (if A mod 2 = 0 then S.Yc (A / 2 + 1) else S.Ys (A / 2 + 1));

   --  The sum of the weights times the columns A and B, by the
   --  product-to-sum rules.
   function Gram (S : Sums_Data; A, B : Natural) return Long_Float is
      Ja   : constant Natural := A / 2 + 1;
      Jb   : constant Natural := B / 2 + 1;
      Sum  : constant Natural := Ja + Jb;
      Diff : constant Natural := abs (Ja - Jb);
      Sgn  : constant Long_Float :=
        (if Ja >= Jb then S.S (Diff) else -S.S (Diff));
      Cd   : constant Long_Float := S.C (Diff);
      Cs   : constant Long_Float := S.C (Sum);
      Ss   : constant Long_Float := S.S (Sum);
   begin
      if A mod 2 = 0 then
         return (if B mod 2 = 0 then (Cd + Cs) / 2.0 else 0.5 * (Ss - Sgn));
      end if;
      return (if B mod 2 = 1 then 0.5 * (Cd - Cs) else (Ss + Sgn) / 2.0);
   end Gram;

   --  The result of the weighted fit at one frequency.
   type Fit_Data is record
      Power     : Long_Float := 0.0;
      Explained : Long_Float := 0.0;
      Base      : Long_Float := 0.0;
      Beta      : Col_Vector := [others => 0.0];  --  centred wave columns
      Centre    : Col_Vector := [others => 0.0];  --  weighted column means
      Rank      : Natural := 0;
   end record;

   --  Cholesky factor of G (rows 0 .. Q - 1); a dependent column is dropped.
   procedure Factor
     (G : Col_Matrix; Q : Natural; L : out Col_Matrix; Dropped : out Flags)
   is
      Sm : Long_Float;
   begin
      L := [others => [others => 0.0]];
      Dropped := [others => False];
      for I in 0 .. Q - 1 loop
         for J in 0 .. I loop
            Sm := G (I, J);
            for K in 0 .. J - 1 loop
               Sm := Sm - L (I, K) * L (J, K);
            end loop;
            if I = J then
               if Sm > Pivot * G (I, I) and then G (I, I) > 0.0 then
                  L (I, I) := Long_Ops.Sqrt (Sm);
               else
                  L (I, I) := 1.0;
                  Dropped (I) := True;
                  for K in 0 .. I - 1 loop
                     L (I, K) := 0.0;
                  end loop;
               end if;
            elsif Dropped (J) then
               L (I, J) := 0.0;
            else
               L (I, J) := Sm / L (J, J);
            end if;
         end loop;
      end loop;
   end Factor;

   procedure Compute_Fit
     (S    : Sums_Data;
      Base : Long_Float;
      O    : Lomb_Scargle_Options;
      F    : out Fit_Data)
   is
      Q       : constant Natural := 2 * O.Terms;
      W       : constant Long_Float := S.C (0);
      G, L    : Col_Matrix := [others => [others => 0.0]];
      Dropped : Flags;
      Z       : Col_Vector := [others => 0.0];
      Sm, Zi  : Long_Float;
   begin
      F := (Base => Base, others => <>);
      if O.Fit_Mean then
         for A in 0 .. Q - 1 loop
            F.Centre (A) := Column (S, A) / W;
         end loop;
      end if;
      for A in 0 .. Q - 1 loop
         for B in 0 .. Q - 1 loop
            G (A, B) := Gram (S, A, B) - W * F.Centre (A) * F.Centre (B);
         end loop;
      end loop;
      Factor (G, Q, L, Dropped);
      for I in 0 .. Q - 1 when not Dropped (I) loop
         F.Rank := F.Rank + 1;
         Sm := Cross (S, I);
         for K in 0 .. I - 1 loop
            Sm := Sm - L (I, K) * Z (K);
         end loop;
         Zi := Sm / L (I, I);
         Z (I) := Zi;
         F.Explained := F.Explained + Zi * Zi;
      end loop;
      for I in reverse 0 .. Q - 1 when not Dropped (I) loop
         Sm := Z (I);
         for K in I + 1 .. Q - 1 loop
            Sm := Sm - L (K, I) * F.Beta (K);
         end loop;
         F.Beta (I) := Sm / L (I, I);
      end loop;
      F.Power := F.Explained / Base;
      if F.Power < 0.0 then
         F.Power := 0.0;
      elsif F.Power > 1.0 then
         F.Power := 1.0;
      end if;
   end Compute_Fit;

   function Direct_Sums
     (T, Y, Std_Dev : Real_Array;
      Prep          : Prep_Data;
      F             : Long_Float;
      Terms         : Natural) return Sums_Data
   is
      Sums     : Sums_Data;
      W, D, Tj : Long_Float;
      Sn, Cs   : Long_Float;
   begin
      for J in 0 .. T'Length - 1 loop
         W := Weight (Std_Dev, J);
         D := Value (Y, J) - Prep.Ybar;
         Tj := Value (T, J);
         Sums.C (0) := Sums.C (0) + W;
         for M in 1 .. 2 * Terms loop
            Long_Ops.Sin_Cos (Tau * Real_Of (M) * F * Tj, Sn, Cs);
            Sums.C (M) := Sums.C (M) + W * Cs;
            Sums.S (M) := Sums.S (M) + W * Sn;
            if M <= Terms then
               Sums.Yc (M) := Sums.Yc (M) + W * D * Cs;
               Sums.Ys (M) := Sums.Ys (M) + W * D * Sn;
            end if;
         end loop;
      end loop;
      return Sums;
   end Direct_Sums;

   procedure Lomb_Scargle
     (T           : Real_Array;
      Y           : Real_Array;
      Std_Dev     : Real_Array;
      Frequencies : Real_Array;
      Options     : Lomb_Scargle_Options;
      Power       : in out Real_Array;
      Result      : out Outcome)
   is
      Prep : Prep_Data;
      Fit  : Fit_Data;
   begin
      Prepare (T, Y, Std_Dev, Frequencies, Options, Prep, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Power_Len ("power", Frequencies'Length, Power'Length);
      if not Result.Ok then
         return;
      end if;
      --  Check every result before the first write.
      for Pass in 1 .. 2 loop
         for K in 0 .. Frequencies'Length - 1 loop
            Compute_Fit
              (Direct_Sums
                 (T, Y, Std_Dev, Prep, Value (Frequencies, K), Options.Terms),
               Prep.Base,
               Options,
               Fit);
            if not Fits (Fit.Power) then
               Result := Overflow;
               return;
            elsif Pass = 2 then
               Power (Power'First + K) := Ops.From_F64 (Fit.Power);
            end if;
         end loop;
      end loop;
   end Lomb_Scargle;

   procedure Fast_Scratch_Len
     (Count   : Natural;
      Options : Lomb_Scargle_Options;
      Len     : out Natural;
      Result  : out Outcome)
   is
      Grid : Natural;
      Step : Natural;
   begin
      Len := 0;
      Result := (Ok => True);
      if not Options_Ok (Options) then
         Result := Invalid ("options", "terms must be from 1 to 4");
         return;
      elsif Count < 2 then
         Result :=
           Invalid ("frequencies", "the fast method needs 2 frequencies");
         return;
      end if;
      Sp.Grid_Len (Count, Grid, Result);
      if not Result.Ok then
         return;
      end if;
      Step := 6 * Options.Terms;
      if Grid > Natural'Last / 2
        or else Count > (Natural'Last - 2 * Grid) / Step
      then
         Result := Overflow;
         return;
      end if;
      Len := 2 * Grid + Count * Step;
   end Fast_Scratch_Len;

   --  The first frequency and the step of an evenly spaced list.
   procedure Even_Grid
     (Frequencies : Real_Array;
      First, Step : out Long_Float;
      Result      : out Outcome)
   is
      K     : constant Natural := Frequencies'Length;
      Last  : Long_Float;
      Limit : Long_Float;
   begin
      Result := (Ok => True);
      First := (if K > 0 then Value (Frequencies, 0) else 0.0);
      Last := (if K > 0 then Value (Frequencies, K - 1) else 0.0);
      Step := (Last - First) / Real_Of (Natural'Max (K - 1, 1));
      if not (Is_Fin (Step) and then Step > 0.0) then
         Result :=
           Invalid
             ("frequencies", "the frequencies must rise by an equal step");
         return;
      end if;
      Limit := 16.0 * Ops.To_F64 (Ops.Epsilon) * Long_Float'Max (Step, Last);
      for I in 0 .. K - 1 loop
         if abs (Value (Frequencies, I) - (First + Real_Of (I) * Step)) > Limit
         then
            Result :=
              Invalid
                ("frequencies", "the frequencies must rise by an equal step");
            return;
         end if;
      end loop;
   end Even_Grid;

   --  The 3 * terms transforms of the weights and of the weighted y.
   procedure Spread_Blocks
     (T, Y, Std_Dev : Real_Array;
      Prep          : Prep_Data;
      Count         : Natural;
      Terms         : Natural;
      First, Step   : Long_Float;
      Scratch       : in out F64_Array;
      Grid          : Natural)
   is
      Rest   : constant Natural := Scratch'First + 2 * Grid;
      T0     : Long_Float := Long_Float'Last;
      With_Y : Boolean := False;

      function Coeff (J : Natural) return Long_Float is
         W : constant Long_Float := Weight (Std_Dev, J);
      begin
         return (if With_Y then W * (Value (Y, J) - Prep.Ybar) else W);
      end Coeff;

      Multiple : Natural;
      Base     : Natural;
      M        : Long_Float;
   begin
      for J in 0 .. T'Length - 1 loop
         T0 := Long_Float'Min (T0, Value (T, J));
      end loop;
      for Block in 0 .. 3 * Terms - 1 loop
         Multiple :=
           (if Block < 2 * Terms then Block + 1 else Block - 2 * Terms + 1);
         With_Y := Block >= 2 * Terms;
         M := Real_Of (Multiple);
         Base := Rest + Block * 2 * Count;
         Sp.Transform
           (T,
            T0,
            Coeff'Access,
            M * First,
            M * Step,
            Scratch (Scratch'First .. Scratch'First + Grid - 1),
            Scratch (Scratch'First + Grid .. Scratch'First + 2 * Grid - 1),
            Scratch (Base .. Base + Count - 1),
            Scratch (Base + Count .. Base + 2 * Count - 1));
      end loop;
   end Spread_Blocks;

   --  The sums at frequency number K from the transforms.
   function Fast_Sums
     (Scratch        : F64_Array;
      Rest, Count, K : Natural;
      Prep           : Prep_Data;
      Terms          : Natural) return Sums_Data
   is
      Sums : Sums_Data;
      Base : Natural;
   begin
      Sums.C (0) := Prep.Total;
      for M in 1 .. 2 * Terms loop
         Base := Rest + (M - 1) * 2 * Count;
         Sums.C (M) := Scratch (Base + K);
         Sums.S (M) := Scratch (Base + Count + K);
      end loop;
      for J in 1 .. Terms loop
         Base := Rest + (2 * Terms + J - 1) * 2 * Count;
         Sums.Yc (J) := Scratch (Base + K);
         Sums.Ys (J) := Scratch (Base + Count + K);
      end loop;
      return Sums;
   end Fast_Sums;

   procedure Lomb_Scargle_Fast
     (T           : Real_Array;
      Y           : Real_Array;
      Std_Dev     : Real_Array;
      Frequencies : Real_Array;
      Options     : Lomb_Scargle_Options;
      Power       : in out Real_Array;
      Scratch     : in out F64_Array;
      Result      : out Outcome)
   is
      Prep         : Prep_Data;
      Count        : constant Natural := Frequencies'Length;
      Needed, Grid : Natural;
      First, Step  : Long_Float;
      Fit          : Fit_Data;
   begin
      Prepare (T, Y, Std_Dev, Frequencies, Options, Prep, Result);
      if not Result.Ok then
         return;
      end if;
      Fast_Scratch_Len (Count, Options, Needed, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Power_Len ("power", Count, Power'Length);
      if not Result.Ok then
         return;
      end if;
      Even_Grid (Frequencies, First, Step, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Power_Len ("scratch", Needed, Scratch'Length);
      if not Result.Ok then
         return;
      end if;
      Sp.Grid_Len (Count, Grid, Result);
      if not Result.Ok then
         return;
      end if;
      Spread_Blocks
        (T,
         Y,
         Std_Dev,
         Prep,
         Count,
         Options.Terms,
         First,
         Step,
         Scratch,
         Grid);
      for Pass in 1 .. 2 loop
         for K in 0 .. Count - 1 loop
            Compute_Fit
              (Fast_Sums
                 (Scratch,
                  Scratch'First + 2 * Grid,
                  Count,
                  K,
                  Prep,
                  Options.Terms),
               Prep.Base,
               Options,
               Fit);
            if not Fits (Fit.Power) then
               Result := Overflow;
               return;
            elsif Pass = 2 then
               Power (Power'First + K) := Ops.From_F64 (Fit.Power);
            end if;
         end loop;
      end loop;
   end Lomb_Scargle_Fast;

   --  The first-derivative standard uncertainty of the power at F.
   function Derivative_Std
     (T, Y, Std_Dev : Real_Array;
      Prep          : Prep_Data;
      F             : Long_Float;
      Options       : Lomb_Scargle_Options;
      R             : Fit_Data) return Long_Float
   is
      Q                                : constant Natural := 2 * Options.Terms;
      Residual                         : constant Long_Float :=
        Long_Float'Max (R.Base - R.Explained, 0.0);
      Variance                         : Long_Float := 0.0;
      S, W, Yc, Tj, Model, Sn, Cs, Phi : Long_Float;
      D_Residual, D_Base, Slope        : Long_Float;
   begin
      for J in 0 .. T'Length - 1 loop
         S := Sigma (Std_Dev, J);
         W := 1.0 / (S * S);
         Yc := Value (Y, J) - Prep.Ybar;
         Tj := Value (T, J);
         Model := 0.0;
         for A in 0 .. Q - 1 loop
            Long_Ops.Sin_Cos (Tau * Real_Of (A / 2 + 1) * F * Tj, Sn, Cs);
            Phi := (if A mod 2 = 0 then Cs else Sn);
            Model := Model + R.Beta (A) * (Phi - R.Centre (A));
         end loop;
         D_Residual := 2.0 * W * (Yc - Model);
         D_Base := 2.0 * W * Yc;
         Slope :=
           (Residual * D_Base - R.Base * D_Residual) / (R.Base * R.Base);
         Variance := Variance + Slope * Slope * S * S;
      end loop;
      return Long_Ops.Sqrt (Variance);
   end Derivative_Std;

   procedure Lomb_Scargle_U
     (T           : Real_Array;
      Y           : Real_Array;
      Std_Dev     : Real_Array;
      Frequencies : Real_Array;
      Options     : Lomb_Scargle_Options;
      Power       : in out Real_Array;
      U_Std_Dev   : in out Real_Array;
      Bias        : in out Real_Array;
      Result      : out Outcome)
   is
      Prep      : Prep_Data;
      Count     : constant Natural := Frequencies'Length;
      Dof       : constant Long_Float :=
        Real_Of (T'Length) - Real_Of (Mean_Columns (Options));
      Fit       : Fit_Data;
      F, Spr, B : Long_Float;
   begin
      Prepare (T, Y, Std_Dev, Frequencies, Options, Prep, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Power_Len ("power", Count, Power'Length);
      if Result.Ok then
         Result := Power_Len ("uncertainty.std_dev", Count, U_Std_Dev'Length);
      end if;
      if Result.Ok then
         Result := Power_Len ("uncertainty.bias", Count, Bias'Length);
      end if;
      if not Result.Ok then
         return;
      end if;
      for K in 0 .. Count - 1 loop
         F := Value (Frequencies, K);
         Compute_Fit
           (Direct_Sums (T, Y, Std_Dev, Prep, F, Options.Terms),
            Prep.Base,
            Options,
            Fit);
         Spr := Derivative_Std (T, Y, Std_Dev, Prep, F, Options, Fit);
         B := Real_Of (Fit.Rank) / Dof;
         if not (Fits (Fit.Power) and then Fits (Spr) and then Fits (B)) then
            Result := Overflow;
            return;
         end if;
         Power (Power'First + K) := Ops.From_F64 (Fit.Power);
         U_Std_Dev (U_Std_Dev'First + K) := Ops.From_F64 (Spr);
         Bias (Bias'First + K) := Ops.From_F64 (B);
      end loop;
   end Lomb_Scargle_U;

   --  ln Gamma (x) for x > 0: the Stirling series after a shift above 15.
   function Lgamma (X : Long_Float) return Long_Float is
      Z           : Long_Float := X;
      Prod        : Long_Float := 1.0;
      Inv         : Long_Float;
      Inv2        : Long_Float;
      Half_Ln_Tau : constant Long_Float := 0.9189385332046727;
   begin
      while Z < 15.0 loop
         Prod := Prod * Z;
         Z := Z + 1.0;
      end loop;
      Inv := 1.0 / Z;
      Inv2 := Inv * Inv;
      return
        (Z - 0.5)
        * Long_Ops.Ln (Z)
        - Z
        + Half_Ln_Tau
        + Inv
          * (1.0
             / 12.0
             - Inv2
               * (1.0
                  / 360.0
                  - Inv2
                    * (1.0
                       / 1260.0
                       - Inv2
                         * (1.0
                            / 1680.0
                            - Inv2
                              * (1.0 / 1188.0 - Inv2 * 691.0 / 360360.0)))))
        - Long_Ops.Ln (Prod);
   end Lgamma;

   --  The continued fraction of the incomplete beta function (modified
   --  Lentz method).
   function Beta_Fraction (X, A, B : Long_Float) return Long_Float is
      Tiny : constant Long_Float := 1.0E-300;

      function Guard (V : Long_Float) return Long_Float
      is (if abs V < Tiny then Tiny else V);

      Qab              : constant Long_Float := A + B;
      Qap              : constant Long_Float := A + 1.0;
      Qam              : constant Long_Float := A - 1.0;
      C                : Long_Float := 1.0;
      D                : Long_Float := 1.0 / Guard (1.0 - Qab * X / Qap);
      H                : Long_Float := D;
      M, M2            : Long_Float;
      Even, Odd, Ratio : Long_Float;
   begin
      for I in 1 .. 500 loop
         M := Real_Of (I);
         M2 := 2.0 * M;
         Even := M * (B - M) * X / ((Qam + M2) * (A + M2));
         D := 1.0 / Guard (1.0 + Even * D);
         C := Guard (1.0 + Even / C);
         H := H * (D * C);
         Odd := -(A + M) * (Qab + M) * X / ((A + M2) * (Qap + M2));
         D := 1.0 / Guard (1.0 + Odd * D);
         C := Guard (1.0 + Odd / C);
         Ratio := D * C;
         H := H * Ratio;
         exit when abs (Ratio - 1.0) < 1.0E-16;
      end loop;
      return H;
   end Beta_Fraction;

   --  The regularised incomplete beta function I_x (a, b).
   function Inc_Beta (X, A, B : Long_Float) return Long_Float is
      Front : Long_Float;
   begin
      if X <= 0.0 then
         return 0.0;
      elsif X >= 1.0 then
         return 1.0;
      end if;
      Front :=
        Long_Ops.Exp
          (Lgamma (A + B)
           - Lgamma (A)
           - Lgamma (B)
           + A * Long_Ops.Ln (X)
           + B * Long_Ops.Ln (1.0 - X));
      if X < (A + 1.0) / (A + B + 2.0) then
         return Front * Beta_Fraction (X, A, B) / A;
      end if;
      return 1.0 - Front * Beta_Fraction (1.0 - X, B, A) / B;
   end Inc_Beta;

   procedure False_Alarm_Probability
     (Power   : Real;
      Samples : Natural;
      Options : Lomb_Scargle_Options;
      Value   : out Real;
      Result  : out Outcome)
   is
      P    : constant Long_Float := Long_Float (Power);
      Used : constant Natural := 2 * Options.Terms + Mean_Columns (Options);
      R    : Long_Float;
   begin
      Value := 0.0;
      Result := (Ok => True);
      if not Options_Ok (Options) then
         Result := Invalid ("options", "terms must be from 1 to 4");
      elsif not (Ops.Is_Finite (Power) and then P >= 0.0 and then P <= 1.0)
      then
         Result := Invalid ("power", "the power must be from 0 to 1");
      elsif Samples <= Used then
         Result := Length_Of ("samples", Used + 1, Samples);
      else
         R :=
           Inc_Beta
             (1.0 - P,
              (Real_Of (Samples) - Real_Of (Used)) / 2.0,
              Real_Of (Options.Terms));
         if Fits (R) then
            Value := Ops.From_F64 (R);
         else
            Result := Overflow;
         end if;
      end if;
   end False_Alarm_Probability;

end Ricemath_Spectral_Est.Uneven;
