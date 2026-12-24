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
   procedure Finite
     (Value : Long_Float; To : out Real; Bad : in out Boolean) is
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
           (RO.To_F64 (X (XF + J)) - Mean) * RO.To_F64 (Window (Window'First + J));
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
      Mean :=
        Segment_Mean (Scratch, Scratch'First, N, State.Options.Detrend);
      for K in 0 .. N / 2 loop
         Transform
           (Scratch, Scratch'First, Window, Mean, Scratch,
            Scratch'First + N, K, Re, Im);
         Finite
           (RO.To_F64 (Power (Power'First + K)) + Re * Re + Im * Im,
            Power (Power'First + K), Bad);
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
               Scratch (Scratch'First + I) := Scratch (Scratch'First + Hop + I);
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
           (RO.To_F64 (Power (Power'First + K)) / Real_Of (State.Segments)
            * Side (K, State.N) / State.Denominator,
            Power (Power'First + K), Bad);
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

end Ricemath_Spectral_Est.Welch;
