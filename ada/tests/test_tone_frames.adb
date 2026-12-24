with AUnit.Assertions;
with Fixture_Reader;
with Test_Taper;
with Ricemath_Spectral_Est.Complex_Types;
with Ricemath_Spectral_Est.Float_Ops;
with Ricemath_Spectral_Est.Frames;
with Ricemath_Spectral_Est.Tone;
with Ricemath_Spectral_Est.Uncertainty;

package body Test_Tone_Frames is

   package FR renames Fixture_Reader;
   use Ricemath_Spectral_Est;

   Tau : constant Long_Float := 6.283185307179586;

   package Long_Ops is new Ricemath_Spectral_Est.Float_Ops (Long_Float);

   overriding function Name (T : Tone_Frames_Test) return AUnit.Message_String
   is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("tone, uncertainty and frames");
   end Name;

   function Num (S : String) return Long_Float is
      V   : Long_Float;
      Has : Boolean;
   begin
      FR.Parse_Float (S, V, Has);
      return V;
   end Num;

   procedure Check (Cond : Boolean; Message : String) is
   begin
      AUnit.Assertions.Assert (Cond, Message);
   end Check;

   generic
      type Real is digits <>;
      type Real_Array is array (Natural range <>) of Real;
   package Suite_For is
      procedure Replay_Tone (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Replay_Polar (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Replay_Frames (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Naff_Two_Tones (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Tone_Properties
        (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Tone_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Polar_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Frame_Round_Trip
        (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Frame_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Uncertainties (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Suite_For;

   package body Suite_For is
      package CT is new Ricemath_Spectral_Est.Complex_Types (Real);
      use type CT.Complex;
      use type CT.Complex_Variance;
      type Complex_Array is array (Natural range <>) of CT.Complex;
      type Variance_Array is array (Natural range <>) of CT.Complex_Variance;
      package TN is new
        Ricemath_Spectral_Est.Tone (Real, Real_Array, CT, Complex_Array);
      package FM is new
        Ricemath_Spectral_Est.Frames
          (Real, Real_Array, CT, Complex_Array, Variance_Array);
      package UN is new Ricemath_Spectral_Est.Uncertainty (Real, CT);
      package Ops is new Ricemath_Spectral_Est.Float_Ops (Real);

      Eps  : constant Long_Float := Ops.To_F64 (Ops.Epsilon);
      Wide : constant Boolean := Real'Digits > 10;

      function R (V : Long_Float) return Real renames Ops.From_F64;
      Inf : constant Real := Ops.Exp (R (1000.0));
      function G (V : Real) return Long_Float renames Ops.To_F64;

      function Names (O : Outcome; Arg : String) return Boolean
      is (not O.Ok
          and then
            (case O.Failure.Kind is
               when Invalid_Input => Image (O.Failure.Input_Name) = Arg,
               when Length => Image (O.Failure.Length_Name) = Arg,
               when others => False));

      function Signal
        (N : Natural; Amp, Phase, F : Long_Float) return Complex_Array
      is
         Result : Complex_Array (0 .. N - 1);
         S, C   : Long_Float;
      begin
         for J in Result'Range loop
            Long_Ops.Sin_Cos (Tau * (F * Long_Float (J) + Phase), S, C);
            Result (J) := (Re => R (Amp * C), Im => R (Amp * S));
         end loop;
         return Result;
      end Signal;

      function List (Text : String) return Real_Array is
         Items : constant FR.Field_Vectors.Vector := FR.Split_On (Text, ',');
         Out_V : Real_Array (0 .. Natural (Items.Length) - 1);
      begin
         for I in Out_V'Range loop
            Out_V (I) := R (Num (Items.Element (I + 1)));
         end loop;
         return Out_V;
      end List;

      procedure Replay_Tone (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Tab  : constant FR.Table := FR.Read (Test_Taper.Fixture_Path);
         Rows : Natural := 0;
         Res  : Outcome;
      begin
         for Row of Tab.Rows loop
            if Row.Fields.Element (1) = "tone" then
               declare
                  Args  : constant FR.Field_Vectors.Vector :=
                    FR.Split_On (Row.Fields.Element (2), ';');
                  N     : constant Natural := Natural (Num (Args.Element (1)));
                  Want  : constant Long_Float := Num (Row.Fields.Element (4));
                  Bound : constant Long_Float :=
                    (if Wide
                     then 1.0E-10
                     else 64.0 * Eps * Num (Row.Fields.Element (5)));
                  X     : constant Complex_Array :=
                    Signal
                      (N, Num (Args.Element (2)), Num (Args.Element (3)), Want);
                  Work  : Complex_Array (0 .. N - 1) := [others => CT.Zero];
                  Got   : Real;
                  Out_B : Real_Array (0 .. 0);
               begin
                  Rows := Rows + 1;
                  TN.Tone_Frequency (X, Work, Got, Res);
                  Check (Res.Ok, "tone ok");
                  Check
                    (abs (G (Got) - Want) <= Bound,
                     "tone" & Natural'Image (N) & G (Got)'Image
                     & Want'Image);
                  TN.Naff (X, 1, Out_B, Work, Res);
                  Check (Res.Ok and then Out_B (0) = Got, "naff first tone");
               end;
            end if;
         end loop;
         Check (Rows = 15, "tone rows");
      end Replay_Tone;

      procedure Replay_Polar (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Tab  : constant FR.Table := FR.Read (Test_Taper.Fixture_Path);
         Rows : Natural := 0;
      begin
         for Row of Tab.Rows loop
            if Row.Fields.Element (1) = "polar" then
               declare
                  A    : constant FR.Field_Vectors.Vector :=
                    FR.Split_On (Row.Fields.Element (2), ';');
                  Want : constant Real_Array := List (Row.Fields.Element (4));
                  Item : UN.Polar_Value;
                  Res  : Outcome;
                  Got  : Real_Array (0 .. 3);
                  Rel  : constant Long_Float := (if Wide then 1.0E-14 else 32.0 * Eps);
               begin
                  Rows := Rows + 1;
                  UN.Polar
                    ((Re => R (Num (A.Element (1))), Im => R (Num (A.Element (2)))),
                     (Re => R (Num (A.Element (3))),
                      Im => R (Num (A.Element (4))),
                      Covariance => R (Num (A.Element (5)))),
                     Item, Res);
                  Check (Res.Ok, "polar ok");
                  Got := [Item.Amplitude, Item.Amplitude_Std_Dev, Item.Phase, Item.Phase_Std_Dev];
                  for I in Got'Range loop
                     Check
                       (abs (G (Got (I)) - G (Want (I)))
                        <= Rel * (1.0 + abs G (Want (I))),
                        "polar value" & I'Image & G (Got (I))'Image);
                  end loop;
               end;
            end if;
         end loop;
         Check (Rows = 12, "polar rows");
      end Replay_Polar;

      --  Periodic Hann window of the fixture rows.
      function Hann (N : Natural) return Real_Array is
         W : Real_Array (0 .. N - 1);
      begin
         for J in W'Range loop
            W (J) := R (0.5 - 0.5 * Long_Ops.Cos (Tau * Long_Float (J) / Long_Float (N)));
         end loop;
         return W;
      end Hann;

      procedure Replay_Frames (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Tab  : constant FR.Table := FR.Read (Test_Taper.Fixture_Path);
         Rows : Natural := 0;
         Res  : Outcome;
      begin
         for Row of Tab.Rows loop
            if Row.Fields.Element (1) = "stft"
              or else Row.Fields.Element (1) = "analytic_signal"
            then
            declare
               Name  : constant String := Row.Fields.Element (1);
               A     : constant FR.Field_Vectors.Vector :=
                 FR.Split_On (Row.Fields.Element (2), ';');
               Want  : constant Real_Array := List (Row.Fields.Element (4));
               Limit : constant Long_Float :=
                 128.0 * Eps * Num (Row.Fields.Element (5));
               Out_B : Complex_Array (0 .. Want'Length / 2 - 1);
               Count : Natural := 0;
            begin
               if Name = "stft" or else Name = "analytic_signal" then
                  Rows := Rows + 1;
                  Check (Row.Fields.Element (3) = "", "no error rows");
                  if Name = "stft" then
                     declare
                        N : constant Natural := Natural (Num (A.Element (1)));
                        X : constant Real_Array := List (A.Element (3));
                        Scratch : Complex_Array (0 .. 2 * N - 1);
                     begin
                        FM.Stft
                          (X, Hann (N), Natural (Num (A.Element (2))), Out_B, Scratch, Count, Res);
                        Check (Res.Ok and then Count * (N / 2 + 1) = Out_B'Length, "stft");
                     end;
                  else
                     declare
                        X : constant Real_Array := List (A.Element (1));
                        Scratch : Complex_Array (0 .. 2 * X'Length - 1);
                     begin
                        FM.Analytic_Signal (X, Out_B, Scratch, Res);
                        Check (Res.Ok, "analytic");
                     end;
                  end if;
                  for I in Out_B'Range loop
                     Check
                       (abs (G (Out_B (I).Re) - G (Want (2 * I))) <= Limit
                        and then abs (G (Out_B (I).Im) - G (Want (2 * I + 1))) <= Limit,
                        Name & " value" & I'Image);
                  end loop;
               end if;
            end;
            end if;
         end loop;
         Check (Rows = 6, "frame rows");
      end Replay_Frames;

      --  Port of naff_finds_two_tones_ten_bins_apart.
      procedure Naff_Two_Tones (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Sizes : constant array (1 .. 4) of Natural := [64, 100, 256, 300];
         Freqs : constant array (1 .. 4) of Long_Float := [0.0123, -0.2, 0.17, 0.3];
         Res   : Outcome;
      begin
         if not Wide then
            return;
         end if;
         for N of Sizes loop
            for A of Freqs loop
               declare
                  B0 : constant Long_Float := A + 10.0 / Long_Float (N);
                  B  : constant Long_Float := (if B0 > 0.5 then B0 - 1.0 else B0);
                  One : constant Complex_Array := Signal (N, 2.0, 0.1, A);
                  Two : constant Complex_Array := Signal (N, 1.0, 0.7, B);
                  X   : Complex_Array (0 .. N - 1);
                  Work : Complex_Array (0 .. N - 1);
                  Out_B : Real_Array (0 .. 1);
               begin
                  for J in X'Range loop
                     X (J) := (R (G (One (J).Re) + G (Two (J).Re)), R (G (One (J).Im) + G (Two (J).Im)));
                  end loop;
                  TN.Naff (X, 2, Out_B, Work, Res);
                  Check (Res.Ok, "naff ok");
                  Check (abs (G (Out_B (0)) - A) < 1.0E-3, "first tone" & N'Image);
                  Check (abs (G (Out_B (1)) - B) < 1.0E-3, "second tone" & N'Image);
               end;
            end loop;
         end loop;
      end Naff_Two_Tones;

      --  Port of property_sizes_and_frequencies (a fixed generator).
      procedure Tone_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Sizes : constant array (1 .. 7) of Natural := [5, 9, 17, 31, 100, 129, 500];
         Seed  : Long_Float := 0.37;
         Res   : Outcome;
         Got   : Real;
      begin
         if not Wide then
            return;
         end if;
         for N of Sizes loop
            for K in 1 .. 4 loop
               Seed := Seed * 3.9 * (1.0 - Seed);
               declare
                  F    : constant Long_Float := (Seed - 0.5) * 0.98;
                  X    : constant Complex_Array := Signal (N, 1.0, 0.3, F);
                  Work : Complex_Array (0 .. N - 1);
               begin
                  TN.Tone_Frequency (X, Work, Got, Res);
                  Check (Res.Ok and then abs (G (Got) - F) < 1.0E-9, "tone n" & N'Image);
               end;
            end loop;
         end loop;
      end Tone_Properties;

      --  Port of errors_name_the_argument and std_dev_errors_name_std_dev.
      procedure Tone_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         X     : Complex_Array := Signal (16, 1.0, 0.0, 0.1);
         Work  : Complex_Array (0 .. 15) := [others => CT.Zero];
         Zero  : constant Complex_Array (0 .. 15) := [others => CT.Zero];
         Out_B : Real_Array (0 .. 1);
         V, U  : Real;
         Res   : Outcome;
         Bad   : constant array (1 .. 3) of CT.Complex :=
           [(R (-1.0), R (0.0)),
            (R (0.0), Inf),
            (R (0.0), R (-0.0) - R (1.0))];
      begin
         TN.Tone_Frequency (X (0 .. 2), Work, V, Res);
         Check (Names (Res, "x"), "short x");
         TN.Tone_Frequency (X, Work (0 .. 7), V, Res);
         Check (Names (Res, "work"), "short work");
         TN.Tone_Frequency (Zero, Work, V, Res);
         Check (Names (Res, "x"), "zero x");
         TN.Naff (X, 3, Out_B, Work, Res);
         Check (Names (Res, "out"), "short out");
         TN.Naff (X, 0, Out_B, Work, Res);
         Check (Names (Res, "count"), "count zero");
         TN.Tone_Frequency (X (0 .. -1), Work, V, Res);
         Check (not Res.Ok, "empty");
         for B of Bad loop
            TN.Tone_Frequency_U (X, [B], Work, V, U, Res);
            Check (Names (Res, "std_dev"), "bad std_dev");
         end loop;
         TN.Tone_Frequency_U (X, Complex_Array'(1 .. 5 => (R (0.1), R (0.1))), Work, V, U, Res);
         Check (Names (Res, "std_dev"), "std_dev length");
         TN.Tone_Frequency_U (X, Complex_Array'(1 .. 0 => CT.Zero), Work, V, U, Res);
         Check (Names (Res, "std_dev"), "std_dev empty");
         TN.Tone_Frequency_U (X, [(R (0.0), R (0.0))], Work, V, U, Res);
         Check (Res.Ok and then U = 0.0, "zero std_dev gives zero");
         X (3).Re := Inf;
         TN.Tone_Frequency (X, Work, V, Res);
         Check (Names (Res, "x"), "not finite x");
      end Tone_Errors;

      --  Port of a_value_that_is_zero_within_its_uncertainty_is_an_error.
      procedure Polar_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         One  : constant CT.Complex_Variance := (R (1.0), R (1.0), R (0.0));
         Item : UN.Polar_Value;
         Res  : Outcome;
      begin
         UN.Polar ((R (0.5), R (0.5)), One, Item, Res);
         Check (Names (Res, "value"), "zero within uncertainty");
         UN.Polar (CT.Zero, CT.Zero_Variance, Item, Res);
         Check (Names (Res, "value"), "zero value");
         UN.Polar ((Inf, R (0.0)), One, Item, Res);
         Check (Names (Res, "value"), "not finite value");
         UN.Polar ((R (5.0), R (0.0)), (R (-1.0), R (1.0), R (0.0)), Item, Res);
         Check (Names (Res, "variance"), "negative variance");
         UN.Polar ((R (5.0), R (0.0)), (R (1.0), R (1.0), R (0.0)), Item, Res);
         Check (Res.Ok and then Item.Amplitude = R (5.0), "good value");
      end Polar_Errors;

      --  Port of the round trip: stft then istft recovers the samples.
      procedure Frame_Round_Trip (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         type Case_Rec is record
            N, Hop : Natural;
         end record;
         Cases : constant array (1 .. 5) of Case_Rec :=
           [(8, 4), (16, 4), (10, 5), (9, 3), (7, 7)];
         Tol   : constant Long_Float := (if Wide then 1.0E-12 else 2.0E-4);
         Res   : Outcome;
      begin
         for C of Cases loop
            declare
               Len   : constant Natural := C.N + 3 * C.Hop;
               Win   : Real_Array (0 .. C.N - 1);
               X     : Real_Array (0 .. Len - 1);
               Back  : Real_Array (0 .. Len - 1) := [others => 0.0];
               Count, Covered : Natural;
               Frames : Complex_Array (0 .. 4 * (C.N / 2 + 1) - 1);
               Scr    : Complex_Array (0 .. 2 * C.N - 1);
            begin
               for J in Win'Range loop
                  Win (J) := R (Long_Ops.Cos (0.3 * Long_Float (J)) * 0.25 + 0.75);
               end loop;
               for J in X'Range loop
                  X (J) := R (Long_Ops.Cos (1.7 * Long_Float (J) + 0.2) + 0.1 * Long_Float (J));
               end loop;
               FM.Stft (X, Win, C.Hop, Frames, Scr, Count, Res);
               Check (Res.Ok and then Count = 4, "stft count");
               FM.Istft
                 (Frames (0 .. Count * (C.N / 2 + 1) - 1), Win, C.Hop, Back, Scr, Covered, Res);
               Check (Res.Ok and then Covered = Len, "istft covered");
               for J in X'Range loop
                  Check (abs (G (Back (J)) - G (X (J))) <= Tol * (1.0 + abs G (X (J))),
                         "round trip n" & C.N'Image & J'Image);
               end loop;
            end;
         end loop;
      end Frame_Round_Trip;

      procedure Frame_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         X    : constant Real_Array (0 .. 15) := [others => R (1.0)];
         Win  : constant Real_Array (0 .. 7) := [others => R (1.0)];
         Zero : constant Real_Array (0 .. 7) := [others => R (0.0)];
         Out_B : Complex_Array (0 .. 39) := [others => CT.Zero];
         Scr   : Complex_Array (0 .. 15) := [others => CT.Zero];
         Back  : Real_Array (0 .. 15) := [others => R (7.0)];
         Count, Covered : Natural;
         Res   : Outcome;
         Var   : Variance_Array (0 .. 39);
      begin
         FM.Stft (X, Win (0 .. -1), 4, Out_B, Scr, Count, Res);
         Check (Names (Res, "window"), "empty window");
         FM.Stft (X, Win, 0, Out_B, Scr, Count, Res);
         Check (Names (Res, "hop"), "zero hop");
         FM.Stft (X (0 .. 3), Win, 4, Out_B, Scr, Count, Res);
         Check (Names (Res, "x"), "short x");
         FM.Stft (X, Win, 4, Out_B (0 .. 4), Scr, Count, Res);
         Check (Names (Res, "out"), "short out");
         FM.Stft (X, Win, 4, Out_B, Scr (0 .. 14), Count, Res);
         Check (Names (Res, "scratch"), "short scratch");
         FM.Istft (Out_B (0 .. 3), Win, 4, Back, Scr, Covered, Res);
         Check (Names (Res, "x"), "partial frame");
         FM.Istft (Out_B (0 .. 13), Win, 4, Back, Scr, Covered, Res);
         Check (Names (Res, "x"), "not whole frames");
         FM.Istft (Out_B (0 .. 9), Win, 4, Back (0 .. 3), Scr, Covered, Res);
         Check (Names (Res, "out"), "short istft out");
         FM.Istft (Out_B (0 .. 4), Zero, 4, Back, Scr, Covered, Res);
         Check (Names (Res, "window"), "zero weight");
         Check (Back (0) = R (7.0), "output kept on error");
         FM.Analytic_Signal (X (0 .. -1), Out_B, Scr, Res);
         Check (Names (Res, "x"), "empty analytic");
         FM.Analytic_Signal (X, Out_B (0 .. 3), Scr, Res);
         Check (Names (Res, "out"), "analytic out");
         FM.Stft_U (X, [R (-1.0)], Win, 4, Out_B, Var, Scr, Count, Res);
         Check (Names (Res, "std_dev"), "negative std_dev");
         FM.Stft_U (X, X (0 .. 4), Win, 4, Out_B, Var, Scr, Count, Res);
         Check (Names (Res, "std_dev"), "std_dev length");
         FM.Stft_U (X, [R (0.1)], Win, 4, Out_B, Var (0 .. 2), Scr, Count, Res);
         Check (Names (Res, "variance"), "short variance");
         FM.Analytic_Signal_U (X, [R (0.1)], Out_B, Var, Scr, Res);
         Check (Names (Res, "scratch"), "analytic_u scratch");
      end Frame_Errors;

      function Cot (M, N : Long_Float) return Long_Float is
         S, C : Long_Float;
      begin
         Long_Ops.Sin_Cos (3.141592653589793 * M / N, S, C);
         return C / S;
      end Cot;

      --  Exact variances: zero, constant noise and an impulse of noise.
      procedure Uncertainties (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         N     : constant Natural := 16;
         X     : Real_Array (0 .. N - 1);
         Win   : constant Real_Array := Hann (8);
         Out_B, Plain : Complex_Array (0 .. 5 * 5 - 1);
         Var   : Variance_Array (0 .. 5 * 5 - 1);
         Scr   : Complex_Array (0 .. 3 * N - 1);
         Count : Natural;
         Res   : Outcome;
         Total : Long_Float := 0.0;
         Sig   : Real_Array (0 .. N - 1) := [others => R (0.0)];
         AOut, APlain : Complex_Array (0 .. N - 1);
         AVar  : Variance_Array (0 .. N - 1);
      begin
         for J in X'Range loop
            X (J) := R (Long_Ops.Cos (0.9 * Long_Float (J)));
         end loop;
         FM.Stft (X, Win, 4, Plain, Scr, Count, Res);
         FM.Stft_U (X, [R (0.0)], Win, 4, Out_B, Var, Scr, Count, Res);
         Check (Res.Ok and then Count = 3, "stft_u ok");
         for I in 0 .. 3 * 5 - 1 loop
            Check (Out_B (I) = Plain (I), "same bits");
            Check (Var (I) = CT.Zero_Variance, "zero std_dev gives zero");
         end loop;
         for W of Win loop
            Total := Total + (0.1 * G (W)) ** 2;
         end loop;
         FM.Stft_U (X, [R (0.1)], Win, 4, Out_B, Var, Scr, Count, Res);
         for I in 0 .. 2 loop
            Check (abs (G (Var (5 * I).Re) - Total) <= 1.0E-6 * Total, "dc variance");
            for K in 1 .. 3 loop
               Check (abs (G (Var (5 * I + K).Re) + G (Var (5 * I + K).Im) - Total)
                      <= 1.0E-6 * Total, "bin variance sum");
            end loop;
         end loop;
         --  Analytic signal: one noisy sample j0 gives var im (j) =
         --  s * s * ((2 / n) cot (pi m / n)) ** 2 for odd m = j - j0.
         Sig (3) := R (0.5);
         FM.Analytic_Signal (X, APlain, Scr, Res);
         FM.Analytic_Signal_U (X, Sig, AOut, AVar, Scr, Res);
         Check (Res.Ok, "analytic_u ok");
         for J in 0 .. N - 1 loop
            declare
               M    : constant Natural := (J + N - 3) mod N;
               Want : constant Long_Float :=
                 (if M mod 2 = 0 then 0.0
                  else 0.25 * (2.0 / Long_Float (N) * Cot (Long_Float (M), Long_Float (N))) ** 2);
            begin
               Check (AOut (J) = APlain (J), "same analytic bits");
               Check (abs (G (AVar (J).Im) - Want) <= 1.0E-6 * (1.0E-3 + Want), "imag variance" & J'Image);
               Check (G (AVar (J).Re) = (if J = 3 then 0.25 else 0.0), "real variance");
               Check (AVar (J).Covariance = 0.0, "covariance");
            end;
         end loop;
      end Uncertainties;
   end Suite_For;

   type Float_Array is array (Natural range <>) of Float;
   type Long_Array is array (Natural range <>) of Long_Float;

   package Long_Suite is new Suite_For (Long_Float, Long_Array);
   package Float_Suite is new Suite_For (Float, Float_Array);

   overriding procedure Register_Tests (T : in out Tone_Frames_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Long_Suite.Replay_Tone'Access, "tone fixtures f64");
      Register_Routine (T, Float_Suite.Replay_Tone'Access, "tone fixtures f32");
      Register_Routine (T, Long_Suite.Replay_Polar'Access, "polar fixtures f64");
      Register_Routine (T, Float_Suite.Replay_Polar'Access, "polar fixtures f32");
      Register_Routine (T, Long_Suite.Replay_Frames'Access, "frames fixtures f64");
      Register_Routine (T, Float_Suite.Replay_Frames'Access, "frames fixtures f32");
      Register_Routine (T, Long_Suite.Naff_Two_Tones'Access, "naff two tones");
      Register_Routine (T, Long_Suite.Tone_Properties'Access, "tone sizes and frequencies");
      Register_Routine (T, Long_Suite.Tone_Errors'Access, "tone errors f64");
      Register_Routine (T, Float_Suite.Tone_Errors'Access, "tone errors f32");
      Register_Routine (T, Long_Suite.Polar_Errors'Access, "polar errors f64");
      Register_Routine (T, Float_Suite.Polar_Errors'Access, "polar errors f32");
      Register_Routine (T, Long_Suite.Frame_Round_Trip'Access, "frame round trip f64");
      Register_Routine (T, Float_Suite.Frame_Round_Trip'Access, "frame round trip f32");
      Register_Routine (T, Long_Suite.Frame_Errors'Access, "frame errors f64");
      Register_Routine (T, Float_Suite.Frame_Errors'Access, "frame errors f32");
      Register_Routine (T, Long_Suite.Uncertainties'Access, "frame uncertainties f64");
      Register_Routine (T, Float_Suite.Uncertainties'Access, "frame uncertainties f32");
   end Register_Tests;

end Test_Tone_Frames;
