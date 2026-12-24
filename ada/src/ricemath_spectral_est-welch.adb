with Ada.Numerics;
with Ricemath_Spectral_Est.Float_Ops;

package body Ricemath_Spectral_Est.Welch
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package LF is new Ricemath_Spectral_Est.Float_Ops (Long_Float);
   package RO is new Ricemath_Spectral_Est.Float_Ops (Real);

   Tau : constant Long_Float := 2.0 * Long_Float (Ada.Numerics.Pi);

   --  The places that hold one f64 value of the table: a Float scratch
   --  keeps all 53 bits in three places.
   Parts : constant Natural := (if Real'Size >= Long_Float'Size then 1 else 3);

   function Real_Of (N : Natural) return Long_Float
   is (Long_Float (N));

   function Is_Fin (V : Long_Float) return Boolean
   is (LF.Is_Finite (V));

   --  The value as Real, or an overflow when it or its f64 is not finite.
   procedure Finite (Value : Long_Float; To : out Real; Bad : in out Boolean)
   is
   begin
      To := RO.From_F64 (Value);
      if not (Is_Fin (Value) and then RO.Is_Finite (To)) then
         Bad := True;
      end if;
   end Finite;

   function Buffer (Name : String; Needed, Found : Natural) return Outcome
   is (if Found < Needed
       then Length_Of (Name, Needed, Found)
       else Outcome'(Ok => True));

   function Samples (X : Real_Array) return Outcome is
   begin
      for V of X loop
         if not RO.Is_Finite (V) then
            return Invalid ("x", "each sample must be finite");
         end if;
      end loop;
      return (Ok => True);
   end Samples;

   --  The denominator, or the error of the options and the window.
   procedure Normalization
     (Rate        : Real;
      Window      : Real_Array;
      Options     : Welch_Options;
      Denominator : out Long_Float;
      Result      : out Outcome)
   is
      Sum, Energy : Long_Float := 0.0;
   begin
      Denominator := 1.0;
      Result := (Ok => True);
      if not RO.Is_Finite (Rate) or else Rate <= 0.0 then
         Result := Invalid ("rate", "must be finite and positive");
      elsif Window'Length = 0 then
         Result := Invalid ("window", "length must be in 1..=u32::MAX");
      elsif Options.Overlap >= Window'Length then
         Result := Invalid ("overlap", "must be less than the window length");
      else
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
         if Denominator <= 0.0 or else not Is_Fin (Denominator) then
            Result :=
              Invalid ("window", "normalization must be finite and positive");
         end if;
      end if;
   end Normalization;

   --  The weight of the bin k of n: 1 at zero and at Nyquist, else 2.
   function Side (K, N : Natural) return Long_Float
   is (if K = 0 or else (N mod 2 = 0 and then K = N / 2) then 1.0 else 2.0);

   --  The mean of the N places of X from First, or 0 without detrending.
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

   --  The sin and cos at the position r of the circle of n steps.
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

   --  Stores one f64 as Parts places of Real from Base.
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

   --  Fills the table of n entries at Tab'First + From.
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

   procedure Look
     (Tab : Real_Array; From, R : Natural; Sin, Cos : out Long_Float)
   is
      Base : constant Natural := From + 2 * Parts * R;
   begin
      Sin := Get (Tab, Base);
      Cos := Get (Tab, Base + Parts);
   end Look;

   function Advance (R, Step, N : Natural) return Natural
   is (if R + Step < N then R + Step else R + Step - N);

   --  The transform at bin K of the N places of X from XF, weighted by the
   --  window, with the table of Tab from TF.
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
   begin
      Re := 0.0;
      Im := 0.0;
      for J in 0 .. N - 1 loop
         Look (Tab, TF, R, S, C);
         R := Advance (R, Step, N);
         Wt :=
           (RO.To_F64 (X (XF + J)) - Mean)
           * RO.To_F64 (Window (Window'First + J));
         Re := Re + Wt * C;
         Im := Im + Wt * S;
      end loop;
   end Transform;

   --  Needed scratch places: the frame and the table.
   function Frame_Table (N : Natural) return Natural
   is (N + 2 * N * Parts);

   procedure Start
     (State   : out Welch_State;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Power   : in out Real_Array;
      Scratch : in out Real_Array;
      Result  : out Outcome)
   is
      N    : constant Natural := Window'Length;
      Bins : constant Natural := N / 2 + 1;
      Den  : Long_Float;
   begin
      State := (Options => Options, others => <>);
      Normalization (Rate, Window, Options, Den, Result);
      if not Result.Ok then
         return;
      end if;
      State.Denominator := Den;
      State.N := N;
      Result := Buffer ("power", Bins, Power'Length);
      if not Result.Ok then
         return;
      end if;
      Result := Buffer ("scratch", Frame_Table (N), Scratch'Length);
      if not Result.Ok then
         return;
      end if;
      Fill (Scratch, Scratch'First + N, N);
      for I in 0 .. Bins - 1 loop
         Power (Power'First + I) := 0.0;
      end loop;
   end Start;

   --  Adds the full frame to the sums.
   procedure Add_Segment
     (State   : in out Welch_State;
      Window  : Real_Array;
      Power   : in out Real_Array;
      Scratch : Real_Array;
      Result  : out Outcome)
   is
      N      : constant Natural := Window'Length;
      Mean   : Long_Float;
      Re, Im : Long_Float;
      Bad    : Boolean := False;
   begin
      Result := (Ok => True);
      if State.Segments = Natural'Last then
         Result := Overflow_In ("welch");
         return;
      end if;
      State.Segments := State.Segments + 1;
      Mean := Segment_Mean (Scratch, Scratch'First, N, State.Options.Detrend);
      for K in 0 .. N / 2 loop
         Transform
           (Scratch,
            Scratch'First,
            Window,
            Mean,
            Scratch,
            Scratch'First + N,
            K,
            Re,
            Im);
         Finite
           (RO.To_F64 (Power (Power'First + K)) + Re * Re + Im * Im,
            Power (Power'First + K),
            Bad);
         if Bad then
            Result := Overflow_In ("welch");
            return;
         end if;
      end loop;
   end Add_Segment;

   procedure Push
     (State   : in out Welch_State;
      X       : Real_Array;
      Window  : Real_Array;
      Power   : in out Real_Array;
      Scratch : in out Real_Array;
      Result  : out Outcome)
   is
      N   : constant Natural := Window'Length;
      Hop : constant Natural := N - State.Options.Overlap;
   begin
      Result := Samples (X);
      if not Result.Ok then
         return;
      end if;
      for V of X loop
         Scratch (Scratch'First + State.Filled) := V;
         State.Filled := State.Filled + 1;
         if State.Filled = N then
            Add_Segment (State, Window, Power, Scratch, Result);
            if not Result.Ok then
               return;
            end if;
            for I in 0 .. State.Options.Overlap - 1 loop
               Scratch (Scratch'First + I) :=
                 Scratch (Scratch'First + Hop + I);
            end loop;
            State.Filled := State.Options.Overlap;
         end if;
      end loop;
   end Push;

   procedure Finish
     (State  : in out Welch_State;
      Power  : in out Real_Array;
      Count  : out Natural;
      Result : out Outcome)
   is
      Bad : Boolean := False;
   begin
      Count := 0;
      Result := (Ok => True);
      if State.Segments = 0 then
         Result := Invalid ("x", "needs one complete segment");
         return;
      end if;
      for K in 0 .. State.N / 2 loop
         Finite
           (RO.To_F64 (Power (Power'First + K))
            / Real_Of (State.Segments)
            * Side (K, State.N)
            / State.Denominator,
            Power (Power'First + K),
            Bad);
         if Bad then
            Result := Overflow_In ("welch");
            return;
         end if;
      end loop;
      Count := State.Segments;
   end Finish;

   procedure Welch
     (X       : Real_Array;
      Rate    : Real;
      Window  : Real_Array;
      Options : Welch_Options;
      Power   : in out Real_Array;
      Scratch : in out Real_Array;
      Result  : out Outcome)
   is
      State : Welch_State;
      Den   : Long_Float;
      Count : Natural;
   begin
      Normalization (Rate, Window, Options, Den, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Buffer ("x", Window'Length, X'Length);
      if not Result.Ok then
         return;
      end if;
      Result := Samples (X);
      if not Result.Ok then
         return;
      end if;
      Start (State, Rate, Window, Options, Power, Scratch, Result);
      if not Result.Ok then
         return;
      end if;
      Push (State, X, Window, Power, Scratch, Result);
      if not Result.Ok then
         return;
      end if;
      Finish (State, Power, Count, Result);
   end Welch;

   --  The kernels a and b of the bin K: the window times cos and sin, less
   --  their means when detrending. They are stored at AF and BF of Scratch.
   procedure Kernels
     (Window  : Real_Array;
      Mode    : Detrend;
      K       : Natural;
      Scratch : in out Real_Array;
      AF, BF  : Natural;
      TF      : Natural;
      Bad     : in out Boolean)
   is
      N        : constant Natural := Window'Length;
      Step     : constant Natural := K mod N;
      R        : Natural := 0;
      Sum_A    : Long_Float := 0.0;
      Sum_B    : Long_Float := 0.0;
      S, C, Wt : Long_Float;
   begin
      for J in 0 .. N - 1 loop
         Look (Scratch, TF, R, S, C);
         R := Advance (R, Step, N);
         Wt := RO.To_F64 (Window (Window'First + J));
         Finite (Wt * C, Scratch (AF + J), Bad);
         Finite (Wt * S, Scratch (BF + J), Bad);
         Sum_A := Sum_A + RO.To_F64 (Scratch (AF + J));
         Sum_B := Sum_B + RO.To_F64 (Scratch (BF + J));
      end loop;
      if Mode = Constant_Mean then
         for J in 0 .. N - 1 loop
            Finite
              (RO.To_F64 (Scratch (AF + J)) - Sum_A / Real_Of (N),
               Scratch (AF + J),
               Bad);
            Finite
              (RO.To_F64 (Scratch (BF + J)) - Sum_B / Real_Of (N),
               Scratch (BF + J),
               Bad);
         end loop;
      end if;
   end Kernels;

   --  tr (A) ** 2 / tr (A ** 2), with all real and imaginary cross terms.
   --  This includes the noncircular bins of finite windows and the effects
   --  of detrending.
   function Degrees
     (S : Real_Array; AF, BF, N, Hop, Count : Natural) return Long_Float
   is
      Trace, Square_Trace : Long_Float := 0.0;
      Last                : constant Natural :=
        Natural'Min (Count - 1, (N - 1) / Hop);
   begin
      for I in 0 .. N - 1 loop
         Trace :=
           Trace
           + RO.To_F64 (S (AF + I)) * RO.To_F64 (S (AF + I))
           + RO.To_F64 (S (BF + I)) * RO.To_F64 (S (BF + I));
      end loop;
      if Trace = 0.0 then
         return 0.0;
      end if;
      for Lag in 0 .. Last loop
         declare
            Offset         : constant Natural := Lag * Hop;
            AA, AB, BA, BB : Long_Float := 0.0;
            A1, B1, A2, B2 : Long_Float;
            Pairs          : Long_Float;
         begin
            for I in 0 .. N - Offset - 1 loop
               A1 := RO.To_F64 (S (AF + Offset + I));
               B1 := RO.To_F64 (S (BF + Offset + I));
               A2 := RO.To_F64 (S (AF + I));
               B2 := RO.To_F64 (S (BF + I));
               AA := AA + A1 * A2;
               AB := AB + A1 * B2;
               BA := BA + B1 * A2;
               BB := BB + B1 * B2;
            end loop;
            Pairs := Real_Of (Count - Lag) * (if Lag = 0 then 1.0 else 2.0);
            Square_Trace :=
              Square_Trace + Pairs * (AA * AA + AB * AB + BA * BA + BB * BB);
         end;
      end loop;
      return Real_Of (Count) * Real_Of (Count) * Trace * Trace / Square_Trace;
   end Degrees;

   --  The standard deviation of the sample I (the first when only one).
   function Sigma (Std_Dev : Real_Array; I : Natural) return Long_Float
   is (if I < Std_Dev'Length
       then RO.To_F64 (Std_Dev (Std_Dev'First + I))
       else RO.To_F64 (Std_Dev (Std_Dev'First)));

   --  The standard deviation and the bias of the bin K. The gradient is
   --  at GF of Scratch.
   procedure Moments
     (X, Std_Dev : Real_Array;
      Window     : Real_Array;
      Options    : Welch_Options;
      K          : Natural;
      Scratch    : in out Real_Array;
      GF, AF, BF : Natural;
      TF         : Natural;
      Std, Bias  : out Long_Float;
      Bad        : in out Boolean)
   is
      N        : constant Natural := Window'Length;
      Hop      : constant Natural := N - Options.Overlap;
      Start    : Natural := 0;
      Mean     : Long_Float;
      Re, Im   : Long_Float;
      A, B, Sd : Long_Float;
      Variance : Long_Float := 0.0;
      V        : Long_Float;
   begin
      Bias := 0.0;
      Std := 0.0;
      for I in 0 .. X'Length - 1 loop
         Scratch (GF + I) := 0.0;
      end loop;
      while Start + N <= X'Length loop
         Mean := Segment_Mean (X, X'First + Start, N, Options.Detrend);
         Transform (X, X'First + Start, Window, Mean, Scratch, TF, K, Re, Im);
         for J in 0 .. N - 1 loop
            A := RO.To_F64 (Scratch (AF + J));
            B := RO.To_F64 (Scratch (BF + J));
            Finite
              (RO.To_F64 (Scratch (GF + Start + J)) + 2.0 * (Re * A + Im * B),
               Scratch (GF + Start + J),
               Bad);
            Sd := Sigma (Std_Dev, Start + J);
            Bias := Bias + Sd * Sd * (A * A + B * B);
         end loop;
         Start := Start + Hop;
      end loop;
      for I in 0 .. X'Length - 1 loop
         V := RO.To_F64 (Scratch (GF + I)) * Sigma (Std_Dev, I);
         Variance := Variance + V * V;
      end loop;
      Std := LF.Sqrt (Variance);
   end Moments;

   --  The checks of the noise arguments.
   function Validate_Noise
     (X, Std_Dev : Real_Array;
      Bins       : Natural;
      U_Std_Dev  : Real_Array;
      U_Bias     : Real_Array;
      U_Dof      : Real_Array) return Outcome is
   begin
      if Std_Dev'Length /= 1 and then Std_Dev'Length /= X'Length then
         return Length_Of ("std_dev", X'Length, Std_Dev'Length);
      end if;
      for V of Std_Dev loop
         if not RO.Is_Finite (V) or else V < 0.0 then
            return
              Invalid ("std_dev", "each value must be finite and nonnegative");
         end if;
      end loop;
      return
        (if U_Std_Dev'Length < Bins
         then Length_Of ("uncertainty.std_dev", Bins, U_Std_Dev'Length)
         elsif U_Bias'Length < Bins
         then Length_Of ("uncertainty.bias", Bins, U_Bias'Length)
         elsif U_Dof'Length < Bins
         then Length_Of ("uncertainty.degrees_of_freedom", Bins, U_Dof'Length)
         else Outcome'(Ok => True));
   end Validate_Noise;

   procedure Welch_U
     (X         : Real_Array;
      Std_Dev   : Real_Array;
      Rate      : Real;
      Window    : Real_Array;
      Options   : Welch_Options;
      Power     : in out Real_Array;
      U_Std_Dev : in out Real_Array;
      U_Bias    : in out Real_Array;
      U_Dof     : in out Real_Array;
      Scratch   : in out Real_Array;
      Result    : out Outcome)
   is
      N                    : constant Natural := Window'Length;
      Bins                 : constant Natural := N / 2 + 1;
      Den                  : Long_Float;
      Bad                  : Boolean := False;
      Count                : Natural;
      Needed               : Natural;
      GF, AF, BF, TF       : Natural;
      Std, Expected, Scale : Long_Float;
   begin
      Normalization (Rate, Window, Options, Den, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Buffer ("x", N, X'Length);
      if Result.Ok then
         Result := Samples (X);
      end if;
      if Result.Ok then
         Result := Buffer ("power", Bins, Power'Length);
      end if;
      if Result.Ok then
         Result := Validate_Noise (X, Std_Dev, Bins, U_Std_Dev, U_Bias, U_Dof);
      end if;
      if not Result.Ok then
         return;
      end if;
      Count := 1 + (X'Length - N) / (N - Options.Overlap);
      Needed := 2 * N + X'Length + 2 * N * Parts;
      Result := Buffer ("scratch", Needed, Scratch'Length);
      if Result.Ok then
         Welch (X, Rate, Window, Options, Power, Scratch, Result);
      end if;
      if not Result.Ok then
         return;
      end if;
      GF := Scratch'First;
      AF := GF + X'Length;
      BF := AF + N;
      TF := BF + N;
      Fill (Scratch, TF, N);
      for K in 0 .. Bins - 1 loop
         Kernels (Window, Options.Detrend, K, Scratch, AF, BF, TF, Bad);
         if Bad then
            Result := Overflow_In ("welch");
            return;
         end if;
         Moments
           (X,
            Std_Dev,
            Window,
            Options,
            K,
            Scratch,
            GF,
            AF,
            BF,
            TF,
            Std,
            Expected,
            Bad);
         Scale := Side (K, N) / Den / Real_Of (Count);
         Finite (Std * Scale, U_Std_Dev (U_Std_Dev'First + K), Bad);
         Finite (Expected * Scale, U_Bias (U_Bias'First + K), Bad);
         Finite
           (Degrees (Scratch, AF, BF, N, N - Options.Overlap, Count),
            U_Dof (U_Dof'First + K),
            Bad);
         if Bad then
            Result := Overflow_In ("welch");
            return;
         end if;
      end loop;
   end Welch_U;

end Ricemath_Spectral_Est.Welch;
