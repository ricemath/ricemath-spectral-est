with AUnit.Assertions;
with Fixture_Reader;
with Test_Taper;
with Ricemath_Spectral_Est.Float_Ops;
with Ricemath_Spectral_Est.Uneven;

package body Test_Uneven is

   package FR renames Fixture_Reader;
   use Ricemath_Spectral_Est;

   Tau : constant Long_Float := 6.283185307179586;

   package Long_Ops is new Ricemath_Spectral_Est.Float_Ops (Long_Float);

   overriding function Name (T : Uneven_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("uneven: Lomb-Scargle");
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

   --  A small generator with a fixed seed (the one of the Rust tests).
   type U64 is mod 2**64;

   type Chance is record
      State : U64;
   end record;

   function Uniform (C : in out Chance) return Long_Float is
   begin
      C.State := C.State * 6_364_136_223_846_793_005 + 1_442_695_040_888_963_407;
      return Long_Float (C.State / 2**40) / 16_777_216.0;
   end Uniform;

   function Below (C : in out Chance; N : U64) return Natural is
      Skip : constant Long_Float := Uniform (C);
   begin
      pragma Unreferenced (Skip);
      return Natural ((C.State / 2**33) mod N);
   end Below;

   function Gauss (C : in out Chance) return Long_Float is
      A : constant Long_Float := Long_Float'Max (Uniform (C), 1.0E-12);
      B : constant Long_Float := Uniform (C);
   begin
      return Long_Ops.Sqrt (-2.0 * Long_Ops.Ln (A)) * Long_Ops.Cos (Tau * B);
   end Gauss;

   function Sin (X : Long_Float) return Long_Float is
      S, C : Long_Float;
   begin
      Long_Ops.Sin_Cos (X, S, C);
      return S;
   end Sin;

   type Long_Array is array (Natural range <>) of Long_Float;

   generic
      type Real is digits <>;
      type Real_Array is array (Natural range <>) of Real;
   package Suite_For is
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Fast_Agrees (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Fast_Runs (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Std_Dev_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure No_Input_Raises (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Bits_And_Scatter (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Small_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Closed_Forms (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure False_Alarm_Errors
        (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Suite_For;

   package body Suite_For is
      package UN is new Ricemath_Spectral_Est.Uneven (Real, Real_Array);
      package Ops is new Ricemath_Spectral_Est.Float_Ops (Real);

      Eps : constant Long_Float := Ops.To_F64 (Ops.Epsilon);
      Inf : constant Real := Ops.Exp (Ops.From_F64 (1000.0));
      Nan : constant Real := Inf - Inf;

      function R (V : Long_Float) return Real renames Ops.From_F64;
      function G (V : Real) return Long_Float renames Ops.To_F64;

      function Opt (Terms : Natural; Mean : Boolean)
        return UN.Lomb_Scargle_Options
      is (Terms => Terms, Fit_Mean => Mean);

      --  The outcome is an error that names the argument Arg.
      function Names (O : Outcome; Arg : String) return Boolean
      is (not O.Ok
          and then
            (case O.Failure.Kind is
               when Invalid_Input => Image (O.Failure.Input_Name) = Arg,
               when Length => Image (O.Failure.Length_Name) = Arg,
               when others => False));

      function List (Text : String) return Real_Array is
         Items : constant FR.Field_Vectors.Vector := FR.Split_On (Text, ',');
         Out_V : Real_Array (0 .. Natural (Items.Length) - 1);
      begin
         for I in Out_V'Range loop
            Out_V (I) := R (Num (Items.Element (I + 1)));
         end loop;
         return Out_V;
      end List;

      function Want_List (Text : String) return Long_Array is
         Items : constant FR.Field_Vectors.Vector := FR.Split_On (Text, ',');
         Out_V : Long_Array (0 .. Natural (Items.Length) - 1);
      begin
         for I in Out_V'Range loop
            Out_V (I) := Num (Items.Element (I + 1));
         end loop;
         return Out_V;
      end Want_List;

      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Tab  : constant FR.Table := FR.Read (Test_Taper.Fixture_Path);
         Rows : Natural := 0;
         Res  : Outcome;
      begin
         for Row of Tab.Rows loop
            if Row.Fields.Element (1) = "lomb_scargle" then
               declare
                  A     : constant FR.Field_Vectors.Vector :=
                    FR.Split_On (Row.Fields.Element (2), ';');
                  O     : constant UN.Lomb_Scargle_Options :=
                    Opt (Natural (Num (A.Element (1))), A.Element (2) = "1");
                  Tm    : constant Real_Array := List (A.Element (3));
                  Y     : constant Real_Array := List (A.Element (4));
                  S     : constant Real_Array := List (A.Element (5));
                  F     : constant Real_Array := List (A.Element (6));
                  Want  : constant Long_Array :=
                    Want_List (Row.Fields.Element (4));
                  Limit : constant Long_Float :=
                    64.0 * Eps * Num (Row.Fields.Element (5));
                  P     : Real_Array (0 .. F'Length - 1) := [others => R (0.0)];
               begin
                  Rows := Rows + 1;
                  UN.Lomb_Scargle (Tm, Y, S, F, O, P, Res);
                  Check (Res.Ok, "lomb_scargle ok");
                  Check (Want'Length = P'Length, "row length");
                  for K in P'Range loop
                     Check
                       (abs (G (P (K)) - Want (K)) <= Limit,
                        "frequency" & K'Image & G (P (K))'Image
                        & Want (K)'Image);
                  end loop;
               end;
            end if;
         end loop;
         Check (Rows = 8, "lomb_scargle rows");
      end Replay;

      --  A series at random sorted times with a wave and noise.
      procedure Series
        (C : in out Chance; N : Natural; Tm, Y : out Real_Array)
      is
         Tmp  : Long_Float;
         Wave : Long_Float;
      begin
         for I in 0 .. N - 1 loop
            Tm (I) := R (50.0 * Uniform (C));
         end loop;
         for I in 1 .. N - 1 loop
            for J in reverse 1 .. I loop
               exit when Tm (J - 1) <= Tm (J);
               Tmp := G (Tm (J));
               Tm (J) := Tm (J - 1);
               Tm (J - 1) := R (Tmp);
            end loop;
         end loop;
         for I in 0 .. N - 1 loop
            Wave := Sin (Tau * 0.21 * G (Tm (I)));
            Y (I) := R (2.0 + Wave + 0.4 * Gauss (C));
         end loop;
      end Series;

      procedure Fast_Agrees (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         type Case_Data is record
            N, Count, Terms : Natural;
            Mean            : Boolean;
         end record;
         Cases : constant array (1 .. 5) of Case_Data :=
           [(12, 8, 1, True), (40, 50, 1, False), (60, 64, 2, True),
            (200, 100, 3, True), (300, 33, 4, False)];
         Ch    : Chance := (State => 11);
         Res   : Outcome;
      begin
         for D of Cases loop
            declare
               Tm, Y, S : Real_Array (0 .. D.N - 1);
               F        : Real_Array (0 .. D.Count - 1);
               Direct   : Real_Array (0 .. D.Count - 1) := [others => R (0.0)];
               Fast     : Real_Array (0 .. D.Count - 1) := [others => R (0.0)];
               O        : constant UN.Lomb_Scargle_Options :=
                 Opt (D.Terms, D.Mean);
               Len      : Natural;
            begin
               Series (Ch, D.N, Tm, Y);
               for J in S'Range loop
                  S (J) := R (0.2 + Uniform (Ch));
               end loop;
               for K in F'Range loop
                  F (K) := R (0.02 + 0.013 * Long_Float (K));
               end loop;
               UN.Lomb_Scargle (Tm, Y, S, F, O, Direct, Res);
               Check (Res.Ok, "direct ok");
               UN.Fast_Scratch_Len (D.Count, O, Len, Res);
               Check (Res.Ok, "scratch len ok");
               declare
                  Scratch : F64_Array (0 .. Len - 1) := [others => 0.0];
               begin
                  UN.Lomb_Scargle_Fast (Tm, Y, S, F, O, Fast, Scratch, Res);
                  Check (Res.Ok, "fast ok");
               end;
               for K in F'Range loop
                  Check
                    (abs (G (Direct (K)) - G (Fast (K)))
                     < (if Real'Digits > 10 then 1.0E-8 else 1.0E-3),
                     "fast differs from direct, n" & D.N'Image
                     & " k" & K'Image);
               end loop;
            end;
         end loop;
      end Fast_Agrees;

      procedure Fast_Runs (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Ch      : Chance := (State => 3);
         Tm, Y   : Real_Array (0 .. 29);
         F       : Real_Array (0 .. 7);
         A, B    : Real_Array (0 .. 7) := [others => R (0.0)];
         Scratch : F64_Array (0 .. 2 * 256 + 6 * 8 - 1) := [others => 0.0];
         Len     : Natural;
         Res     : Outcome;
      begin
         Series (Ch, 30, Tm, Y);
         for K in F'Range loop
            F (K) := R (0.05 * Long_Float (K + 1));
         end loop;
         UN.Fast_Scratch_Len (8, Opt (1, True), Len, Res);
         Check (Res.Ok and then Len = Scratch'Length, "scratch length");
         UN.Lomb_Scargle (Tm, Y, [R (0.3)], F, Opt (1, True), A, Res);
         Check (Res.Ok, "direct ok");
         UN.Lomb_Scargle_Fast
           (Tm, Y, [R (0.3)], F, Opt (1, True), B, Scratch, Res);
         Check (Res.Ok, "fast ok");
         for K in F'Range loop
            Check (abs (G (A (K)) - G (B (K))) < 1.0E-3, "fast near direct");
         end loop;
      end Fast_Runs;

      Tt : constant Real_Array := [R (0.0), R (1.0), R (2.5), R (3.0), R (4.2), R (5.0)];
      Yy : constant Real_Array := [R (1.0), R (2.0), R (0.5), R (1.5), R (2.5), R (0.2)];

      procedure Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         O     : constant UN.Lomb_Scargle_Options := Opt (1, True);
         One   : constant Real_Array := [R (1.0)];
         P     : Real_Array (0 .. 1) := [R (7.0), R (7.0)];
         Res   : Outcome;
         Empty : constant Real_Array (1 .. 0) := [];

         procedure Run
           (Tm, Y, S, F : Real_Array; Opts : UN.Lomb_Scargle_Options;
            Arg : String) is
         begin
            UN.Lomb_Scargle (Tm, Y, S, F, Opts, P, Res);
            Check (Names (Res, Arg), "expected " & Arg);
         end Run;

         Threes : constant Real_Array (0 .. 5) := [others => R (3.0)];
         Bad_T : Real_Array := Tt;
         Bad_Y : Real_Array := Yy;
         Scr   : F64_Array (0 .. 9) := [others => 0.0];
         Four  : Real_Array (0 .. 3) := [others => R (0.0)];

         procedure Fast (F : Real_Array; Arg : String) is
         begin
            UN.Lomb_Scargle_Fast (Tt, Yy, One, F, O, Four, Scr, Res);
            Check (Names (Res, Arg), "fast expected " & Arg);
         end Fast;

         U1, B1, P1 : Real_Array (0 .. 0) := [others => R (0.0)];
      begin
         Run (Tt, Yy (0 .. 4), One, [R (0.1)], O, "y");
         Run (Tt (0 .. 2), Yy (0 .. 2), One, [R (0.1)], O, "t");
         Run (Empty, Empty, One, [R (0.1)], O, "t");
         Run (Tt, Yy, One, [R (0.1)], Opt (0, True), "options");
         Run (Tt, Yy, One, [R (0.1)], Opt (5, True), "options");
         Run (Tt, Yy, One, [R (0.1), R (0.2), R (0.3)], O, "power");
         Run (Tt, Yy, One, [R (-0.1)], O, "frequencies");
         Run (Tt, Yy, One, [Nan], O, "frequencies");
         Bad_T (2) := Inf;
         Run (Bad_T, Yy, One, [R (0.1)], O, "t");
         Bad_Y (1) := Nan;
         Run (Tt, Bad_Y, One, [R (0.1)], O, "y");
         Run (Tt, Threes, One, [R (0.1)], O, "y");
         Check (P = [R (7.0), R (7.0)], "power unchanged");
         Fast ([R (0.1), R (0.2), R (0.31)], "frequencies");
         Fast ([R (0.1)], "frequencies");
         Fast ([R (0.1), R (0.2)], "scratch");
         Fast ([R (0.2), R (0.1)], "frequencies");
         Fast ([R (0.0), R (0.0)], "frequencies");
         UN.Lomb_Scargle_U
           (Tt, Yy, One, [R (0.1), R (0.2)], O, P1, U1, B1, Res);
         Check (Names (Res, "power"), "u power");
      end Errors;

      procedure Std_Dev_Errors
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         O       : constant UN.Lomb_Scargle_Options := Opt (1, False);
         Ones7   : constant Real_Array (0 .. 6) := [others => R (1.0)];
         Empty   : constant Real_Array (1 .. 0) := [];
         Mixed   : constant Real_Array :=
           [R (1.0), R (1.0), Nan, R (1.0), R (1.0), R (1.0)];
         Bad     : constant array (1 .. 8) of access constant Real_Array :=
           [new Real_Array'([R (-1.0)]), new Real_Array'([R (0.0)]),
            new Real_Array'([Nan]), new Real_Array'([Inf]),
            new Real_Array'([R (1.0), R (1.0)]), Ones7'Unrestricted_Access,
            Empty'Unrestricted_Access, Mixed'Unrestricted_Access];
         P       : Real_Array (0 .. 0) := [R (0.0)];
         P2      : Real_Array (0 .. 1) := [R (0.0), R (0.0)];
         U1, B1  : Real_Array (0 .. 0) := [R (0.0)];
         Scratch : F64_Array (0 .. 1999) := [others => 0.0];
         Res     : Outcome;
      begin
         for S of Bad loop
            UN.Lomb_Scargle (Tt, Yy, S.all, [R (0.2)], O, P, Res);
            Check (Names (Res, "std_dev"), "direct std_dev");
            UN.Lomb_Scargle_Fast
              (Tt, Yy, S.all, [R (0.2), R (0.3)], O, P2, Scratch, Res);
            Check (Names (Res, "std_dev"), "fast std_dev");
            UN.Lomb_Scargle_U (Tt, Yy, S.all, [R (0.2)], O, P, U1, B1, Res);
            Check (Names (Res, "std_dev"), "u std_dev");
         end loop;
      end Std_Dev_Errors;

      procedure No_Input_Raises
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         Ch      : Chance := (State => 5);
         Scratch : F64_Array (0 .. 3999) := [others => 0.0];
         Res     : Outcome;
         Value   : Real;

         function Pick return Real is
         begin
            case Below (Ch, 8) is
               when 0 => return Nan;
               when 1 => return Inf;
               when 2 => return R (-1.0);
               when 3 => return R (0.0);
               when 4 => return R (1.0E30);
               when others => return R (10.0 * Uniform (Ch));
            end case;
         end Pick;
      begin
         for Round in 1 .. 200 loop
            declare
               N  : constant Natural := 1 + Below (Ch, 12);
               Tm : Real_Array (0 .. N - 1);
               Y  : Real_Array (0 .. N - 1);
               S  : Real_Array (0 .. N mod 3);
               F  : Real_Array (0 .. 2);
               P  : Real_Array (0 .. 2) := [others => R (0.0)];
               O  : UN.Lomb_Scargle_Options;
            begin
               for V of Tm loop
                  V := Pick;
               end loop;
               for V of Y loop
                  V := Pick;
               end loop;
               for V of S loop
                  V := Pick;
               end loop;
               for V of F loop
                  V := Pick;
               end loop;
               O := (Terms => Below (Ch, 6), Fit_Mean => Uniform (Ch) > 0.5);
               UN.Lomb_Scargle (Tm, Y, S, F, O, P, Res);
               UN.Lomb_Scargle_Fast (Tm, Y, S, F, O, P, Scratch, Res);
               UN.False_Alarm_Probability (Pick, N * 3, O, Value, Res);
            exception
               when others =>
                  Check (False, "an exception in round" & Round'Image);
            end;
         end loop;
      end No_Input_Raises;

      procedure Bits_And_Scatter
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         N     : constant := 40;
         Ch    : Chance := (State => 21);
         Tm, Truth, S : Real_Array (0 .. N - 1);
         F     : constant Real_Array := [R (0.13), R (0.2)];
         O     : constant UN.Lomb_Scargle_Options := Opt (1, True);
         P, Q, U, B : Real_Array (0 .. 1) := [others => R (0.0)];
         Res   : Outcome;
         Sum, Sum_Sq : Long_Array (0 .. 1) := [others => 0.0];
         Runs  : constant := 4000;
         Noisy : Real_Array (0 .. N - 1);
      begin
         for I in 0 .. N - 1 loop
            Tm (I) := R (Long_Float (I) * 1.1 + Uniform (Ch));
         end loop;
         for I in 0 .. N - 1 loop
            Truth (I) :=
              R (2.0 + 1.5 * Sin (Tau * 0.13 * G (Tm (I)))
                 + 0.8 * Gauss (Ch));
         end loop;
         for I in 0 .. N - 1 loop
            S (I) := R (0.15 + 0.2 * Uniform (Ch));
         end loop;
         UN.Lomb_Scargle_U (Tm, Truth, S, F, O, P, U, B, Res);
         Check (Res.Ok, "u ok");
         UN.Lomb_Scargle (Tm, Truth, S, F, O, Q, Res);
         Check (Res.Ok and then P = Q, "same power bits");
         Check (abs (G (B (0)) - 2.0 / 39.0) < (if Real'Digits > 10 then 1.0E-12 else 1.0E-6), "bias");
         --  Monte Carlo with a fixed seed: the scatter of the power.
         for Run in 1 .. Runs loop
            for I in 0 .. N - 1 loop
               Noisy (I) := R (G (Truth (I)) + G (S (I)) * Gauss (Ch));
            end loop;
            UN.Lomb_Scargle (Tm, Noisy, S, F, O, Q, Res);
            for K in 0 .. 1 loop
               Sum (K) := Sum (K) + G (Q (K));
               Sum_Sq (K) := Sum_Sq (K) + G (Q (K)) * G (Q (K));
            end loop;
         end loop;
         for K in 0 .. 1 loop
            declare
               Mean    : constant Long_Float := Sum (K) / Long_Float (Runs);
               Scatter : constant Long_Float :=
                 Long_Ops.Sqrt (Sum_Sq (K) / Long_Float (Runs) - Mean * Mean);
            begin
               Check (abs (G (U (K)) / Scatter - 1.0) < 0.06,
                      "scatter" & K'Image & G (U (K))'Image & Scatter'Image);
            end;
         end loop;
      end Bits_And_Scatter;

      procedure Small_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Tm, Y : Real_Array (0 .. 14);
         Res   : Outcome;
         Cases : constant array (1 .. 3) of UN.Lomb_Scargle_Options :=
           [Opt (1, True), Opt (2, False), Opt (2, True)];
      begin
         for I in Tm'Range loop
            Tm (I) := R (Long_Float (I) * 0.9 + 0.1 * Long_Float (I mod 4));
            Y (I) :=
              R (1.0 + Sin (0.9 * G (Tm (I)))
                 + 0.1 * Long_Ops.Cos (3.1 * G (Tm (I))));
         end loop;
         --  A central difference of the power agrees with the derivative.
         for O of Cases loop
            declare
               F         : constant Real_Array := [R (0.15)];
               S         : constant Real_Array := [R (1.0E-3)];
               P, U, B   : Real_Array (0 .. 0) := [R (0.0)];
               Variance  : Long_Float := 0.0;
               H         : constant Long_Float := 1.0E-6;
               Pa, Pc    : Real_Array (0 .. 0) := [R (0.0)];
               A, C      : Real_Array := Y;
               D         : Long_Float;
            begin
               UN.Lomb_Scargle_U (Tm, Y, S, F, O, P, U, B, Res);
               Check (Res.Ok, "u ok");
               for J in Y'Range loop
                  A := Y;
                  C := Y;
                  A (J) := R (G (Y (J)) + H);
                  C (J) := R (G (Y (J)) - H);
                  UN.Lomb_Scargle (Tm, A, S, F, O, Pa, Res);
                  UN.Lomb_Scargle (Tm, C, S, F, O, Pc, Res);
                  D := (G (Pa (0)) - G (Pc (0))) / (2.0 * H);
                  Variance := Variance + D * D * 1.0E-6;
               end loop;
               Check
                 (abs (G (U (0)) - Long_Ops.Sqrt (Variance))
                  < 1.0E-6 * Long_Float'Max (G (U (0)), 1.0E-3) + 1.0E-9,
                  "central difference" & G (U (0))'Image
                  & Long_Ops.Sqrt (Variance)'Image);
            end;
         end loop;
      end Small_Errors;

      procedure Closed_Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Tol   : constant Long_Float := (if Real'Digits > 10 then 1.0E-12 else 1.0E-5);
         Res   : Outcome;
         V     : Real;
         Last  : Long_Float := 1.0;
         type Pair is record
            Power : Long_Float;
            N     : Natural;
         end record;
         Cases : constant array (1 .. 4) of Pair :=
           [(0.0, 20), (0.3, 20), (0.9, 7), (1.0, 12)];
      begin
         --  One term: the tail is (1 - power) ** ((samples - 3) / 2).
         for C of Cases loop
            UN.False_Alarm_Probability
              (R (C.Power), C.N, Opt (1, True), V, Res);
            Check (Res.Ok, "ok");
            declare
               Want : constant Long_Float :=
                 (if C.Power = 1.0 then 0.0
                  else Long_Ops.Exp
                         ((Long_Float (C.N) - 3.0) / 2.0
                          * Long_Ops.Ln (1.0 - C.Power)));
            begin
               Check (abs (G (V) - Want) < Tol,
                      "tail" & C.Power'Image & C.N'Image & G (V)'Image);
            end;
         end loop;
         --  Two terms without a mean and 6 samples: Beta (2, 1) gives 1 - p ** 2.
         UN.False_Alarm_Probability (R (0.4), 6, Opt (2, False), V, Res);
         Check (Res.Ok and then abs (G (V) - 0.84) < Tol, "beta 2 1");
         UN.False_Alarm_Probability (R (0.5), 7, Opt (2, True), V, Res);
         Check (Res.Ok and then abs (G (V) - 0.75) < Tol, "beta 2 1 mean");
         --  The tail falls with the power.
         for K in 0 .. 20 loop
            UN.False_Alarm_Probability
              (R (Long_Float (K) / 20.0), 30, Opt (3, True), V, Res);
            Check (Res.Ok and then G (V) >= 0.0 and then G (V) <= 1.0
                   and then G (V) <= Last + 1.0E-15, "monotone tail");
            Last := G (V);
         end loop;
      end Closed_Forms;

      procedure False_Alarm_Errors
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         V   : Real;
         Res : Outcome;
      begin
         UN.False_Alarm_Probability (R (-0.1), 10, Opt (1, True), V, Res);
         Check (Names (Res, "power"), "below 0");
         UN.False_Alarm_Probability (R (1.1), 10, Opt (1, True), V, Res);
         Check (Names (Res, "power"), "above 1");
         UN.False_Alarm_Probability (Nan, 10, Opt (1, True), V, Res);
         Check (Names (Res, "power"), "nan");
         UN.False_Alarm_Probability (R (0.5), 3, Opt (1, True), V, Res);
         Check (Names (Res, "samples"), "3 samples");
         UN.False_Alarm_Probability (R (0.5), 0, Opt (1, True), V, Res);
         Check (Names (Res, "samples"), "0 samples");
         UN.False_Alarm_Probability (R (0.5), 10, Opt (9, True), V, Res);
         Check (Names (Res, "options"), "9 terms");
      end False_Alarm_Errors;
   end Suite_For;

   type Float_Array is array (Natural range <>) of Float;

   package Long_Suite is new Suite_For (Long_Float, Long_Array);
   package Float_Suite is new Suite_For (Float, Float_Array);

   overriding procedure Register_Tests (T : in out Uneven_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Long_Suite.Replay'Access, "lomb_scargle fixtures f64");
      Register_Routine (T, Float_Suite.Replay'Access, "lomb_scargle fixtures f32");
      Register_Routine (T, Long_Suite.Fast_Agrees'Access, "fast agrees with direct");
      Register_Routine (T, Float_Suite.Fast_Runs'Access, "fast f32 runs");
      Register_Routine (T, Long_Suite.Errors'Access, "errors name the argument f64");
      Register_Routine (T, Float_Suite.Errors'Access, "errors name the argument f32");
      Register_Routine (T, Long_Suite.Std_Dev_Errors'Access, "std_dev errors f64");
      Register_Routine (T, Float_Suite.Std_Dev_Errors'Access, "std_dev errors f32");
      Register_Routine (T, Long_Suite.No_Input_Raises'Access, "no input raises");
      Register_Routine (T, Long_Suite.Bits_And_Scatter'Access, "uncertainty bits and scatter");
      Register_Routine (T, Long_Suite.Small_Errors'Access, "uncertainty small errors");
      Register_Routine (T, Long_Suite.Closed_Forms'Access, "false alarm closed forms f64");
      Register_Routine (T, Float_Suite.Closed_Forms'Access, "false alarm closed forms f32");
      Register_Routine (T, Long_Suite.False_Alarm_Errors'Access, "false alarm errors f64");
      Register_Routine (T, Float_Suite.False_Alarm_Errors'Access, "false alarm errors f32");
   end Register_Tests;

end Test_Uneven;
