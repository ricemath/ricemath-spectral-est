with Ada.Numerics;
with Ricemath_Spectral_Est.Float_Ops;
with Ricemath_Spectral_Est.Welch;

package body Ricemath_Spectral_Est.Cross
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package LF is new Ricemath_Spectral_Est.Float_Ops (Long_Float);
   package RO is new Ricemath_Spectral_Est.Float_Ops (Real);
   package WE is new Ricemath_Spectral_Est.Welch (Real, Real_Array);

   Tau : constant Long_Float := 2.0 * Long_Float (Ada.Numerics.Pi);

   --  The places that hold one f64 value of the table (as in Welch).
   Parts : constant Natural := (if Real'Size >= Long_Float'Size then 1 else 3);

   --  The sums over the segments for one bin.
   type Sums is record
      Xx, Yy, Re, Im : Long_Float := 0.0;
   end record;

   function Scratch_Len (N : Natural) return Natural
   is (2 * N * Parts);

   function Real_Of (N : Natural) return Long_Float
   is (Long_Float (N));

   procedure Finite (Value : Long_Float; To : out Real; Bad : in out Boolean)
   is
   begin
      To := RO.From_F64 (Value);
      if not (LF.Is_Finite (Value) and then RO.Is_Finite (To)) then
         Bad := True;
      end if;
   end Finite;

   function Buffer (Name : String; Needed, Found : Natural) return Outcome
   is (if Found < Needed
       then Length_Of (Name, Needed, Found)
       else Outcome'(Ok => True));

   function Side (K, N : Natural) return Long_Float
   is (if K = 0 or else (N mod 2 = 0 and then K = N / 2) then 1.0 else 2.0);

   function Segment_Mean
     (X : Real_Array; First, N : Natural; Mode : Detrend) return Long_Float
   is
      Sum : Long_Float := 0.0;
   begin
      if Mode = Constant_Mean then
         for I in First .. First + N - 1 loop
            Sum := Sum + RO.To_F64 (X (I)) / Real_Of (N);
         end loop;
      end if;
      return Sum;
   end Segment_Mean;

   procedure Exact (R, N : Natural; Sin, Cos : out Long_Float) is
      S, C : Long_Float;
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
         LF.Sin_Cos (Tau * Real_Of (R) / Real_Of (N), S, C);
         Sin := S;
         Cos := C;
      end if;
   end Exact;

   procedure Put (Tab : in out Real_Array; Base : Natural; V : Long_Float) is
      A    : constant Real := RO.From_F64 (V);
      Rest : constant Long_Float := V - RO.To_F64 (A);
      B    : constant Real := RO.From_F64 (Rest);
      C    : constant Real := RO.From_F64 (Rest - RO.To_F64 (B));
   begin
      Tab (Base) := A;
      if Parts = 3 then
         Tab (Base + 1) := B;
         Tab (Base + 2) := C;
      end if;
   end Put;

   function Get (Tab : Real_Array; Base : Natural) return Long_Float
   is (if Parts = 1
       then RO.To_F64 (Tab (Base))
       else
         RO.To_F64 (Tab (Base))
         + RO.To_F64 (Tab (Base + 1))
         + RO.To_F64 (Tab (Base + 2)));

   procedure Fill (Tab : in out Real_Array; From, N : Natural) is
      S, C : Long_Float;
      Base : Natural;
   begin
      for R in 0 .. N - 1 loop
         Exact (R, N, S, C);
         Base := From + 2 * Parts * R;
         Put (Tab, Base, S);
         Put (Tab, Base + Parts, C);
      end loop;
   end Fill;

   function Advance (R, Step, N : Natural) return Natural
   is (if R + Step < N then R + Step else R + Step - N);

   --  The transform at bin K of the N places of X from XF.
   procedure Transform
     (X      : Real_Array;
      XF     : Natural;
      Window : Real_Array;
      Mean   : Long_Float;
      Tab    : Real_Array;
      TF     : Natural;
      K      : Natural;
      Re, Im : out Long_Float)
   is
      N        : constant Natural := Window'Length;
      Step     : constant Natural := K mod N;
      R        : Natural := 0;
      S, C, Wt : Long_Float;
      Base     : Natural;
   begin
      Re := 0.0;
      Im := 0.0;
      for J in 0 .. N - 1 loop
         Base := TF + 2 * Parts * R;
         S := Get (Tab, Base);
         C := Get (Tab, Base + Parts);
         R := Advance (R, Step, N);
         Wt :=
           (RO.To_F64 (X (XF + J)) - Mean)
           * RO.To_F64 (Window (Window'First + J));
         Re := Re + Wt * C;
         Im := Im + Wt * S;
      end loop;
   end Transform;

   --  Checks the inputs, fills the table and gives the denominator and the
   --  number of segments.
   procedure Setup
     (X, Y        : Real_Array;
      Rate        : Real;
      Window      : Real_Array;
      Options     : Welch_Options;
      Scratch     : in out Real_Array;
      Denominator : out Long_Float;
      Count       : out Natural;
      Result      : out Outcome)
   is
      N           : constant Natural := Window'Length;
      Sum, Energy : Long_Float := 0.0;
   begin
      Denominator := 1.0;
      Count := 0;
      Result := (Ok => True);
      if not RO.Is_Finite (Rate) or else Rate <= 0.0 then
         Result := Invalid ("rate", "must be finite and positive");
         return;
      elsif N = 0 then
         Result := Invalid ("window", "length must be in 1..=u32::MAX");
         return;
      elsif Options.Overlap >= N then
         Result := Invalid ("overlap", "must be less than the window length");
         return;
      end if;
      for W of Window loop
         if not RO.Is_Finite (W) then
            Result := Invalid ("window", "each value must be finite");
            return;
         end if;
         Sum := Sum + RO.To_F64 (W);
         Energy := Energy + RO.To_F64 (W) * RO.To_F64 (W);
      end loop;
      Denominator :=
        (if Options.Scaling = Density
         then RO.To_F64 (Rate) * Energy
         else Sum * Sum);
      if Denominator <= 0.0 or else not LF.Is_Finite (Denominator) then
         Result :=
           Invalid ("window", "normalization must be finite and positive");
         return;
      end if;
      Result := Buffer ("x", N, X'Length);
      if not Result.Ok then
         return;
      end if;
      if Y'Length /= X'Length then
         Result := Length_Of ("y", X'Length, Y'Length);
         return;
      end if;
      for V of X loop
         if not RO.Is_Finite (V) then
            Result := Invalid ("x", "each sample must be finite");
            return;
         end if;
      end loop;
      for V of Y loop
         if not RO.Is_Finite (V) then
            Result := Invalid ("y", "each sample must be finite");
            return;
         end if;
      end loop;
      if N > Natural'Last / (2 * Parts) then
         Result := Overflow_In ("welch");
         return;
      end if;
      Result := Buffer ("scratch", Scratch_Len (N), Scratch'Length);
      if not Result.Ok then
         return;
      end if;
      Fill (Scratch, Scratch'First, N);
      Count := (X'Length - N) / (N - Options.Overlap) + 1;
   end Setup;

   function Bin
     (X, Y    : Real_Array;
      Window  : Real_Array;
      Options : Welch_Options;
      Scratch : Real_Array;
      Count   : Natural;
      K       : Natural) return Sums
   is
      N              : constant Natural := Window'Length;
      Hop            : constant Natural := N - Options.Overlap;
      S              : Sums;
      Xr, Xi, Yr, Yi : Long_Float;
      XF, YF         : Natural;
   begin
      for I in 0 .. Count - 1 loop
         XF := X'First + I * Hop;
         YF := Y'First + I * Hop;
         Transform
           (X,
            XF,
            Window,
            Segment_Mean (X, XF, N, Options.Detrend),
            Scratch,
            Scratch'First,
            K,
            Xr,
            Xi);
         Transform
           (Y,
            YF,
            Window,
            Segment_Mean (Y, YF, N, Options.Detrend),
            Scratch,
            Scratch'First,
            K,
            Yr,
            Yi);
         S.Xx := S.Xx + (Xr * Xr + Xi * Xi);
         S.Yy := S.Yy + (Yr * Yr + Yi * Yi);
         --  Transform has the kernel exp (+i ...); the kernel exp (-i ...)
         --  is its conjugate: conj (X) * Y with X = xr - i xi, Y = yr - i yi.
         S.Re := S.Re + (Xr * Yr + Xi * Yi);
         S.Im := S.Im + (Xi * Yr - Xr * Yi);
      end loop;
      return S;
   end Bin;

   procedure Periodogram
     (X       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Scaling : Ricemath_Spectral_Est.Scaling;
      Detrend : Ricemath_Spectral_Est.Detrend;
      Power   : in out Real_Array;
      Scratch : in out Real_Array;
      Result  : out Outcome) is
   begin
      if X'Length /= Window'Length then
         Result := Invalid ("x", "length must equal the window length");
         return;
      end if;
      WE.Welch
        (X,
         Rate,
         Window,
         (Overlap => 0, Detrend => Detrend, Scaling => Scaling),
         Power,
         Scratch,
         Result);
   end Periodogram;

   procedure Cross_Spectrum
     (X       : Real_Array;
      Y       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Output  : in out Complex_Array;
      Scratch : in out Real_Array;
      Count   : out Natural;
      Result  : out Outcome)
   is
      Den  : Long_Float;
      Bins : constant Natural := Window'Length / 2 + 1;
      S    : Sums;
      F    : Long_Float;
      Bad  : Boolean := False;
   begin
      Setup (X, Y, Rate, Window, Options, Scratch, Den, Count, Result);
      if not Result.Ok then
         Count := 0;
         return;
      end if;
      Result := Buffer ("out", Bins, Output'Length);
      if not Result.Ok then
         Count := 0;
         return;
      end if;
      for K in 0 .. Bins - 1 loop
         S := Bin (X, Y, Window, Options, Scratch, Count, K);
         F := Side (K, Window'Length) / (Real_Of (Count) * Den);
         Finite (S.Re * F, Output (Output'First + K).Re, Bad);
         Finite (S.Im * F, Output (Output'First + K).Im, Bad);
         if Bad then
            Result := Overflow_In ("welch");
            Count := 0;
            return;
         end if;
      end loop;
   end Cross_Spectrum;

   procedure Coherence
     (X       : Real_Array;
      Y       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Output  : in out Real_Array;
      Scratch : in out Real_Array;
      Count   : out Natural;
      Result  : out Outcome)
   is
      Den   : Long_Float;
      Bins  : constant Natural := Window'Length / 2 + 1;
      S     : Sums;
      Value : Long_Float;
      Bad   : Boolean := False;
   begin
      Setup (X, Y, Rate, Window, Options, Scratch, Den, Count, Result);
      if not Result.Ok then
         Count := 0;
         return;
      end if;
      if Count < 2 then
         Result :=
           Invalid
             ("x",
              "coherence needs two or more segments; one segment always gives 1");
         Count := 0;
         return;
      end if;
      Result := Buffer ("out", Bins, Output'Length);
      if not Result.Ok then
         Count := 0;
         return;
      end if;
      for K in 0 .. Bins - 1 loop
         S := Bin (X, Y, Window, Options, Scratch, Count, K);
         if S.Xx > 0.0 and then S.Yy > 0.0 then
            Value := (S.Re * S.Re + S.Im * S.Im) / (S.Xx * S.Yy);
            if Value > 1.0 then
               Value := 1.0;
            end if;
         else
            Value := 0.0;
         end if;
         Finite (Value, Output (Output'First + K), Bad);
         if Bad then
            Result := Overflow_In ("welch");
            Count := 0;
            return;
         end if;
      end loop;
   end Coherence;

   procedure Transfer_H1
     (X       : Real_Array;
      Y       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Output  : in out Complex_Array;
      Scratch : in out Real_Array;
      Count   : out Natural;
      Result  : out Outcome)
   is
      Den  : Long_Float;
      Bins : constant Natural := Window'Length / 2 + 1;
      S    : Sums;
      Bad  : Boolean := False;
   begin
      Setup (X, Y, Rate, Window, Options, Scratch, Den, Count, Result);
      if not Result.Ok then
         Count := 0;
         return;
      end if;
      Result := Buffer ("out", Bins, Output'Length);
      if not Result.Ok then
         Count := 0;
         return;
      end if;
      for K in 0 .. Bins - 1 loop
         S := Bin (X, Y, Window, Options, Scratch, Count, K);
         if S.Xx > 0.0 then
            Finite (S.Re / S.Xx, Output (Output'First + K).Re, Bad);
            Finite (S.Im / S.Xx, Output (Output'First + K).Im, Bad);
         else
            Output (Output'First + K) := Complex_Pkg.Zero;
         end if;
         if Bad then
            Result := Overflow_In ("welch");
            Count := 0;
            return;
         end if;
      end loop;
   end Transfer_H1;

   procedure Transfer_H2
     (X       : Real_Array;
      Y       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Output  : in out Complex_Array;
      Scratch : in out Real_Array;
      Count   : out Natural;
      Result  : out Outcome)
   is
      Den  : Long_Float;
      Bins : constant Natural := Window'Length / 2 + 1;
      S    : Sums;
      M    : Long_Float;
      Bad  : Boolean := False;
   begin
      Setup (X, Y, Rate, Window, Options, Scratch, Den, Count, Result);
      if not Result.Ok then
         Count := 0;
         return;
      end if;
      Result := Buffer ("out", Bins, Output'Length);
      if not Result.Ok then
         Count := 0;
         return;
      end if;
      for K in 0 .. Bins - 1 loop
         S := Bin (X, Y, Window, Options, Scratch, Count, K);
         M := S.Re * S.Re + S.Im * S.Im;
         if M > 0.0 then
            Finite (S.Yy * S.Re / M, Output (Output'First + K).Re, Bad);
            Finite (S.Yy * S.Im / M, Output (Output'First + K).Im, Bad);
         else
            Output (Output'First + K) := Complex_Pkg.Zero;
         end if;
         if Bad then
            Result := Overflow_In ("welch");
            Count := 0;
            return;
         end if;
      end loop;
   end Transfer_H2;

end Ricemath_Spectral_Est.Cross;
