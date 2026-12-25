with Ada.Directories;
with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Ricemath_Spectral_Est.Float_Ops;
with Ricemath_Spectral_Est.Lightcurve;

package body Test_Lightcurve is

   package FR renames Fixture_Reader;
   use Ricemath_Spectral_Est;

   package LC is new Ricemath_Spectral_Est.Lightcurve (Long_Float, F64_Array);
   use type LC.Count_Array;
   package Ops is new Ricemath_Spectral_Est.Float_Ops (Long_Float);

   Path : constant String :=
     (if Ada.Directories.Exists ("tests/fixtures/drw.tsv")
      then "tests/fixtures/drw.tsv"
      else "../tests/fixtures/drw.tsv");

   overriding function Name (T : Lightcurve_Test) return AUnit.Message_String
   is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("light curves and damped random walk");
   end Name;

   procedure Check (Cond : Boolean; Message : String) is
   begin
      AUnit.Assertions.Assert (Cond, Message);
   end Check;

   function Num (S : String) return Long_Float is
      V   : Long_Float;
      Has : Boolean;
   begin
      FR.Parse_Float (S, V, Has);
      return V;
   end Num;

   function List (Text : String) return F64_Array is
      Items : constant FR.Field_Vectors.Vector := FR.Split_On (Text, ',');
      Out_V : F64_Array (0 .. Natural (Items.Length) - 1);
   begin
      for I in Out_V'Range loop
         Out_V (I) := Num (Items.Element (I + 1));
      end loop;
      return Out_V;
   end List;

   function Near (Got, Want, Scale, Tol : Long_Float) return Boolean
   is (abs (Got - Want) <= Tol * Scale);

   function Is_Bad (O : Outcome; Arg : String) return Boolean
   is (not O.Ok
       and then
         (case O.Failure.Kind is
            when Invalid_Input => Image (O.Failure.Input_Name) = Arg,
            when Length => Image (O.Failure.Length_Name) = Arg,
            when others => False));

   --  Rows of the reference file for one function.
   procedure Replay_Likelihood
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Tab  : constant FR.Table := FR.Read (Path);
      Rows : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            Args  : constant FR.Field_Vectors.Vector :=
              FR.Split_On (Row.Fields.Element (2), ';');
            Scale : constant Long_Float :=
              Long_Float'Max (Num (Row.Fields.Element (5)), 1.0);
            Res   : Outcome;
            Value : Long_Float;
            Item  : LC.Drw_Mean_Value;
         begin
            if Row.Fields.Element (1) = "log_likelihood" then
               Rows := Rows + 1;
               LC.Drw_Log_Likelihood
                 (List (Args.Element (1)), List (Args.Element (2)),
                  List (Args.Element (3)), Num (Args.Element (4)),
                  (Num (Args.Element (5)), Num (Args.Element (6))),
                  Value, Res);
               Check (Res.Ok, "likelihood ok");
               Check
                 (Near (Value, Num (Row.Fields.Element (4)), Scale, 1.0E-11),
                  "log likelihood" & Value'Image);
            elsif Row.Fields.Element (1) = "fit_mean" then
               Rows := Rows + 1;
               LC.Drw_Fit_Mean
                 (List (Args.Element (1)), List (Args.Element (2)),
                  List (Args.Element (3)),
                  (Num (Args.Element (4)), Num (Args.Element (5))), Item, Res);
               Check (Res.Ok, "fit ok");
               declare
                  Want : constant F64_Array := List (Row.Fields.Element (4));
               begin
                  Check (Near (Item.Mean, Want (0), Scale, 1.0E-10), "fit mean");
                  Check
                    (Near (Item.Std_Err, Want (1), Scale, 1.0E-10), "fit std err");
                  Check
                    (Near (Item.Log_Likelihood, Want (2), Scale, 1.0E-10),
                     "fit log likelihood");
               end;
            end if;
         end;
      end loop;
      Check (Rows = 24, "likelihood rows");
   end Replay_Likelihood;

   procedure Replay_Models (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab  : constant FR.Table := FR.Read (Path);
      Rows : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            Name  : constant String := Row.Fields.Element (1);
            Args  : constant FR.Field_Vectors.Vector :=
              FR.Split_On (Row.Fields.Element (2), ';');
            Res   : Outcome;
            Value : Long_Float := 0.0;
         begin
            if Name = "covariance"
              or else Name = "structure_function"
              or else Name = "power"
            then
               Rows := Rows + 1;
               declare
                  Want  : constant Long_Float := Num (Row.Fields.Element (4));
                  Scale : constant Long_Float := Num (Row.Fields.Element (5));
                  X : constant Long_Float := Num (Args.Element (1));
                  W : constant LC.Walk :=
                    (Num (Args.Element (2)), Num (Args.Element (3)));
               begin
                  if Name = "covariance" then
                     LC.Drw_Covariance (X, W, Value, Res);
                  elsif Name = "structure_function" then
                     LC.Drw_Structure_Function (X, W, Value, Res);
                  else
                     LC.Drw_Power (X, W, Value, Res);
                  end if;
                  Check (Res.Ok, "model ok");
                  Check (Near (Value, Want, Scale, 1.0E-14), Name & Value'Image);
               end;
            elsif Name = "simulate" then
               Rows := Rows + 1;
               declare
                  Times : constant F64_Array := List (Args.Element (1));
                  Out_B : F64_Array (Times'Range);
                  Seed  : constant Interfaces.Unsigned_64 :=
                    Interfaces.Unsigned_64'Value (Args.Element (6));
                  Exp_V : constant F64_Array := List (Row.Fields.Element (4));
               begin
                  LC.Drw_Simulate
                    (Times, List (Args.Element (2)), Num (Args.Element (3)),
                     (Num (Args.Element (4)), Num (Args.Element (5))), Seed,
                     Out_B, Res);
                  Check (Res.Ok, "simulate ok");
                  for I in Out_B'Range loop
                     Check (Near (Out_B (I), Exp_V (I), 1.0, 1.0E-12), "simulate value");
                  end loop;
               end;
            end if;
         end;
      end loop;
      Check (Rows = 33, "model rows" & Rows'Image);
   end Replay_Models;

   procedure Drw_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      W    : LC.Walk;
      Res  : Outcome;
      V, U : Long_Float;
   begin
      LC.Drw_From_Driving_Amplitude (2.0, 8.0, W, Res);
      Check (Res.Ok and then W.Std_Dev = 4.0 and then W.Tau = 8.0, "driving");
      LC.Drw_From_Sf_Infinity (1.0, 3.0, W, Res);
      Check (Res.Ok and then Near (W.Std_Dev, 0.7071067811865476, 1.0, 1.0E-15), "sf inf");
      LC.Drw_Covariance_U (1.0, (2.0, 1.0), 0.0, 0.0, V, U, Res);
      Check (Res.Ok and then U = 0.0 and then V > 0.0, "covariance u");
      LC.Drw_Structure_Function_U (0.0, (2.0, 1.0), 0.1, 0.1, V, U, Res);
      Check (Res.Ok and then V = 0.0 and then U = 0.0, "sf u at lag 0");
      LC.Drw_Power_U (0.1, (2.0, 1.0), 0.1, 0.1, V, U, Res);
      Check (Res.Ok and then U > 0.0, "power u");
      LC.Bending_Power_Law (2.0, 3.0, 1.0, 0.0, 2.0, V, Res);
      Check (Res.Ok and then Near (V, 3.0 / 5.0, 1.0, 1.0E-15), "bending");
      LC.Broken_Power_Law (2.0, 3.0, 1.0, 0.0, 2.0, V, Res);
      Check (Res.Ok and then Near (V, 0.75, 1.0, 1.0E-15), "broken");
   end Drw_Properties;

   procedure Statistics (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Ts  : constant F64_Array := [0.0, 1.0, 2.0, 3.0, 4.0];
      Ys  : constant F64_Array := [1.0, 3.0, 2.0, 5.0, 4.0];
      Sd  : constant F64_Array := [0.0];
      Ed  : constant F64_Array := [0.5, 1.5, 2.5, 3.5];
      Sq  : F64_Array (0 .. 2);
      Pr  : LC.Count_Array (0 .. 2);
      Wk  : F64_Array (0 .. 8);
      Res : Outcome;
      Ev  : LC.Excess_Variance_Value;
      Ci  : LC.Correlation_Interval_Value;
      Cc  : F64_Array (0 .. 0);
      Pc  : LC.Count_Array (0 .. 0);
   begin
      LC.Structure_Function
        (Ts, Ys, Sd, [0.5, 1.5, 2.5, 4.5], LC.Root_Mean_Square, Sq, Pr, Wk, Res);
      Check (Res.Ok and then Pr = [4, 3, 3], "sf pairs");
      Check (Near (Sq (0), (4.0 + 1.0 + 9.0 + 1.0) / 4.0, 1.0, 1.0E-14), "sf value");
      Check (Ed'Length = 4, "edges");
      LC.Excess_Variance (Ys, Sd, Ev, Res);
      Check (Res.Ok and then Ev.Has_Fractional, "excess");
      Check (Near (Ev.Mean, 3.0, 1.0, 1.0E-15), "excess mean");
      Check (Near (Ev.Variance, 2.5, 1.0, 1.0E-14), "excess variance");
      LC.Interpolated_Cross_Correlation
        (Ts, Ys, Ts, Ys, [0.0], LC.Interpolate_Both, 3, Cc, Pc, Res);
      Check (Res.Ok and then Pc (0) = 5 and then Near (Cc (0), 1.0, 1.0, 1.0E-14), "self");
      LC.Correlation_Interval (0.5, 20, Ci, Res);
      Check (Res.Ok and then Ci.Lower_Error > 0.0 and then Ci.Upper_Error > 0.0, "interval");
   end Statistics;

   procedure Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Ts  : constant F64_Array := [0.0, 1.0, 2.0];
      Ys  : constant F64_Array := [1.0, 2.0, 4.0];
      Sd  : constant F64_Array := [0.0];
      Sq  : F64_Array (0 .. 0);
      Pr  : LC.Count_Array (0 .. 0);
      Wk  : F64_Array (0 .. 2);
      Res : Outcome;
      V, U : Long_Float;
      W   : LC.Walk;
      Ev  : LC.Excess_Variance_Value;
      Ci  : LC.Correlation_Interval_Value;
      Pe  : LC.Count_Array (0 .. 0);
      Out_B : F64_Array (0 .. 2);
      Cc  : F64_Array (0 .. 0);
      Cd  : F64_Array (0 .. 0);
      Huge : constant Long_Float := Ops.Exp (1000.0);
   begin
      LC.Structure_Function (Ts, Ys, Sd, [1.0, 1.0], LC.Mean_Absolute, Sq, Pr, Wk, Res);
      Check (Is_Bad (Res, "lag_edges"), "edges not increasing");
      LC.Structure_Function (Ts, [1.0, 2.0], Sd, [0.0, 1.0], LC.Mean_Absolute, Sq, Pr, Wk, Res);
      Check (Is_Bad (Res, "y"), "y length");
      LC.Excess_Variance ([-1.0, 1.0], Sd, Ev, Res);
      Check (Is_Bad (Res, "y"), "zero mean");
      LC.Correlation_Interval (1.0, 10, Ci, Res);
      Check (Is_Bad (Res, "r"), "r one");
      LC.Correlation_Interval (0.5, 3, Ci, Res);
      Check (Is_Bad (Res, "pairs"), "pairs");
      LC.Interpolated_Cross_Correlation (Ts, Ys, Ts, Ys, [0.0], LC.Interpolate_First, 2, Cc, Pe, Res);
      Check (Is_Bad (Res, "min_pairs"), "min pairs");
      LC.Discrete_Correlation (Ts, Ys, Sd, Ts, Ys, Sd, [0.0], Cc, Cd, Pe, Wk, Res);
      Check (Is_Bad (Res, "lag_edges"), "dcf edges");
      LC.Drw_From_Driving_Amplitude (-1.0, 1.0, W, Res);
      Check (Is_Bad (Res, "sigma_hat"), "sigma_hat");
      LC.Drw_Covariance (Huge, (1.0, 1.0), V, Res);
      Check (Is_Bad (Res, "lag"), "lag infinite");
      LC.Drw_Power (-1.0, (1.0, 1.0), V, Res);
      Check (Is_Bad (Res, "frequency"), "frequency");
      LC.Drw_Power_U (1.0, (1.0, 1.0), -1.0, 0.0, V, U, Res);
      Check (Is_Bad (Res, "std_dev_u"), "std_dev_u");
      LC.Bending_Power_Law (1.0, 1.0, 1.0, 2.0, 1.0, V, Res);
      Check (Is_Bad (Res, "slope_high"), "slope order");
      LC.Drw_Log_Likelihood (Ts, [1.0, 2.0], Sd, 0.0, (1.0, 1.0), V, Res);
      Check (Is_Bad (Res, "y"), "likelihood y length");
      LC.Drw_Log_Likelihood ([0.0, 0.0, 1.0], Ys, Sd, 0.0, (1.0, 1.0), V, Res);
      Check (Is_Bad (Res, "t"), "t not increasing");
      LC.Drw_Simulate (Ts, Sd, 0.0, (1.0, 1.0), 0, Out_B (0 .. 1), Res);
      Check (Is_Bad (Res, "out"), "out length");
      Out_B := [others => 7.0];
      LC.Drw_Simulate (Ts, Sd, 0.0, (0.0, 1.0), 0, Out_B, Res);
      Check (Is_Bad (Res, "walk.std_dev") and then Out_B (0) = 7.0, "walk and outputs");
   end Errors;

   overriding procedure Register_Tests (T : in out Lightcurve_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_Likelihood'Access, "drw likelihood fixtures");
      Register_Routine (T, Replay_Models'Access, "drw model and simulation fixtures");
      Register_Routine (T, Drw_Properties'Access, "drw properties");
      Register_Routine (T, Statistics'Access, "light curve statistics");
      Register_Routine (T, Errors'Access, "light curve errors");
   end Register_Tests;

end Test_Lightcurve;
