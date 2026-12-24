with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Spectral_Est.Float_Ops;
with Ricemath_Spectral_Est.Welch;
with Ricemath_Spectral_Est.Window;
with Test_Taper;

package body Test_Welch is

   package FR renames Fixture_Reader;
   use Ricemath_Spectral_Est;

   subtype Float_Array is Test_Taper.Float_Array;

   overriding function Name (T : Welch_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("window and welch");
   end Name;

   function Num (S : String) return Long_Float is
      V   : Long_Float;
      Has : Boolean;
   begin
      FR.Parse_Float (S, V, Has);
      return V;
   end Num;

   --  True when the outcome is an error of the kind that names Arg.
   function Names (R : Outcome; Arg : String) return Boolean
   is (not R.Ok
       and then
         (case R.Failure.Kind is
            when Invalid_Input => Image (R.Failure.Input_Name) = Arg,
            when Length        => Image (R.Failure.Length_Name) = Arg,
            when others        => False));

   generic
      type Real is digits <>;
      type Real_Array is array (Natural range <>) of Real;
   package Checks is
      procedure Replay_Window;
      procedure Replay_Welch;
      procedure Stream_Bits;
      procedure Window_Errors;
      procedure Welch_Errors;
      procedure Uncertainty;
   end Checks;

   package body Checks is
      package RO is new Ricemath_Spectral_Est.Float_Ops (Real);
      package W is new Ricemath_Spectral_Est.Window (Real, Real_Array);
      package WE is new Ricemath_Spectral_Est.Welch (Real, Real_Array);

      Eps : constant Long_Float := RO.To_F64 (RO.Epsilon);

      function R (V : Long_Float) return Real
      is (RO.From_F64 (V));

      function Kind_Of (Name : String) return Cosine_Window
      is (if Name = "hann" then Hann
          elsif Name = "hamming" then Hamming
          elsif Name = "blackman" then Blackman
          elsif Name = "blackman_harris" then Blackman_Harris
          elsif Name = "flat_top" then Flat_Top
          else Rectangular);

      procedure Make_Window (Kind : Cosine_Window; Buf : in out Real_Array) is
         Res : Outcome;
      begin
         W.Cosine_Window (Kind, Periodic, Buf, Res);
         AUnit.Assertions.Assert (Res.Ok, "window ok");
      end Make_Window;

      procedure Replay_Window is
         Tab  : constant FR.Table := FR.Read (Test_Taper.Fixture_Path);
         Rows : Natural := 0;
      begin
         for Row of Tab.Rows loop
            declare
               F    : FR.Field_Vectors.Vector renames Row.Fields;
               Args : constant FR.Field_Vectors.Vector :=
                 FR.Split_On (F.Element (2), ';');
            begin
               if F.Element (1) = "cosine_window" then
                  Rows := Rows + 1;
                  declare
                     Buf  : Real_Array (0 .. Natural (Num (Args.Element (3))) - 1);
                     Res  : Outcome;
                     Form : constant Symmetry :=
                       (if Args.Element (2) = "periodic" then Periodic
                        else Symmetric);
                     Want : constant FR.Field_Vectors.Vector :=
                       FR.Split_On (F.Element (4), ',');
                  begin
                     W.Cosine_Window
                       (Kind_Of (Args.Element (1)), Form, Buf, Res);
                     AUnit.Assertions.Assert (Res.Ok, "ok");
                     AUnit.Assertions.Assert
                       (Natural (Want.Length) = Buf'Length, "count");
                     for I in Buf'Range loop
                        AUnit.Assertions.Assert
                          (FR.Within
                             (RO.To_F64 (Buf (I)), Num (Want.Element (I + 1)),
                              Num (F.Element (5)), 8.0, Eps),
                           "window " & F.Element (2) & I'Image);
                     end loop;
                  end;
               end if;
            end;
         end loop;
         AUnit.Assertions.Assert (Rows = 60, "rows replayed");
      end Replay_Window;

      function Parse_List (Text : String) return Real_Array is
         Items : constant FR.Field_Vectors.Vector := FR.Split_On (Text, ',');
         Out_V : Real_Array (0 .. Natural (Items.Length) - 1);
      begin
         for I in Out_V'Range loop
            Out_V (I) := R (Num (Items.Element (I + 1)));
         end loop;
         return Out_V;
      end Parse_List;

      function Options_Of
        (Args : FR.Field_Vectors.Vector) return Welch_Options
      is (Overlap => Natural (Num (Args.Element (3))),
          Detrend =>
            (if Args.Element (5) = "none" then No_Detrend else Constant_Mean),
          Scaling =>
            (if Args.Element (6) = "density" then Density else Spectrum));

      procedure Replay_Welch is
         Tab  : constant FR.Table := FR.Read (Test_Taper.Fixture_Path);
         Rows : Natural := 0;
      begin
         for Row of Tab.Rows loop
            declare
               F    : FR.Field_Vectors.Vector renames Row.Fields;
               Args : constant FR.Field_Vectors.Vector :=
                 FR.Split_On (F.Element (2), ';');
            begin
               if F.Element (1) = "welch" then
                  Rows := Rows + 1;
                  declare
                     N     : constant Natural :=
                       Natural (Num (Args.Element (2)));
                     Rate  : constant Long_Float := Num (Args.Element (1));
                     Win   : Real_Array (0 .. N - 1);
                     X     : constant Real_Array :=
                       Parse_List (Args.Element (7));
                     Power : Real_Array (0 .. N / 2) := [others => 0.0];
                     Work  : Real_Array (0 .. 7 * N - 1) := [others => 0.0];
                     Want  : constant FR.Field_Vectors.Vector :=
                       FR.Split_On (F.Element (4), ',');
                     Res   : Outcome;
                  begin
                     Make_Window (Kind_Of (Args.Element (4)), Win);
                     WE.Welch
                       (X, R (Rate), Win, Options_Of (Args), Power, Work, Res);
                     AUnit.Assertions.Assert (Res.Ok, "welch ok");
                     AUnit.Assertions.Assert
                       (Natural (Want.Length) = 2 * Power'Length, "count");
                     for K in Power'Range loop
                        AUnit.Assertions.Assert
                          (FR.Within
                             (RO.To_F64 (Power (K)),
                              Num (Want.Element (Power'Length + K + 1)),
                              Num (F.Element (5)), 64.0, Eps),
                           "power " & F.Element (2) & K'Image);
                        AUnit.Assertions.Assert
                          (FR.Within
                             (Rate * Long_Float (K) / Long_Float (N),
                              Num (Want.Element (K + 1)),
                              Num (F.Element (5)), 64.0, Eps),
                           "frequency" & K'Image);
                     end loop;
                  end;
               end if;
            end;
         end loop;
         AUnit.Assertions.Assert (Rows = 32, "rows replayed");
      end Replay_Welch;

      procedure Window_Errors is
         Empty : Real_Array (1 .. 0);
         Res   : Outcome;
         One   : Real_Array (0 .. 0) := [0.0];
      begin
         W.Cosine_Window (Hann, Periodic, Empty, Res);
         AUnit.Assertions.Assert
           (Names (Res, "out")
            and then Res.Failure.Expected = 1
            and then Res.Failure.Found = 0,
            "empty window");
         W.Cosine_Window (Flat_Top, Symmetric, One, Res);
         AUnit.Assertions.Assert (Res.Ok and then One (0) = 1.0, "one point");
      end Window_Errors;

      --  Port of blocks_have_the_same_bits_as_batch_at_other_sizes.
      procedure Stream_Case
        (X : Real_Array; Win : Real_Array; O : Welch_Options)
      is
         N      : constant Natural := Win'Length;
         Batch  : Real_Array (0 .. N / 2) := [others => 0.0];
         Work   : Real_Array (0 .. 7 * N - 1) := [others => 0.0];
         Blocks : constant array (1 .. 4) of Natural :=
           [1, 2, N + 1, X'Length];
         Res    : Outcome;
      begin
         WE.Welch (X, R (3.0), Win, O, Batch, Work, Res);
         AUnit.Assertions.Assert (Res.Ok, "batch ok");
         for Block of Blocks loop
            declare
               Pow   : Real_Array (0 .. N / 2 + 1) := [others => 0.0];
               State : WE.Welch_State;
               I     : Natural := X'First;
               Count : Natural;
            begin
               Pow (N / 2 + 1) := 42.0;
               WE.Start (State, R (3.0), Win, O, Pow, Work, Res);
               AUnit.Assertions.Assert (Res.Ok, "start ok");
               while I <= X'Last loop
                  WE.Push
                    (State, X (I .. Natural'Min (I + Block - 1, X'Last)),
                     Win, Pow, Work, Res);
                  AUnit.Assertions.Assert (Res.Ok, "push ok");
                  I := I + Block;
               end loop;
               WE.Finish (State, Pow, Count, Res);
               AUnit.Assertions.Assert (Res.Ok, "finish ok");
               AUnit.Assertions.Assert
                 (Count = 1 + (X'Length - N) / (N - O.Overlap), "count");
               AUnit.Assertions.Assert
                 (Pow (0 .. N / 2) = Batch and then Pow (N / 2 + 1) = 42.0,
                  "same bits, tail kept, n" & N'Image);
            end;
         end loop;
      end Stream_Case;

      procedure Stream_Bits is
         Sizes : constant array (1 .. 6) of Natural := [1, 2, 3, 7, 11, 23];
      begin
         for N of Sizes loop
            declare
               X   : Real_Array (0 .. 4 * N + 2);
               Win : Real_Array (0 .. N - 1);
            begin
               for I in X'Range loop
                  X (I) := R (Long_Float (I mod 11) * 0.125 - 0.4);
               end loop;
               Make_Window (Hamming, Win);
               for Overlap in 0 .. N - 1 loop
                  if Overlap = 0 or else Overlap = N / 2
                    or else Overlap = N - 1
                  then
                     for D in Detrend loop
                        for S in Scaling loop
                           Stream_Case (X, Win, (Overlap, D, S));
                        end loop;
                     end loop;
                  end if;
               end loop;
            end;
         end loop;
      end Stream_Bits;

      procedure Welch_Errors is
         Win      : constant Real_Array (0 .. 7) := [others => 1.0];
         X        : constant Real_Array (0 .. 15) := [others => 1.0];
         Power    : Real_Array (0 .. 4) := [others => 42.0];
         Work     : Real_Array (0 .. 7 * 8 - 1) := [others => 0.0];
         Opt      : constant Welch_Options := (others => <>);
         Res      : Outcome;
         State    : WE.Welch_State;
         Count    : Natural;
         Zero_Sum : constant Real_Array (0 .. 1) := [1.0, -1.0];
      begin
         WE.Welch (X, R (0.0), Win, Opt, Power, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "rate"), "rate zero");
         WE.Welch (X, R (-1.0), Win, Opt, Power, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "rate"), "rate negative");
         WE.Welch (X, R (1.0), Win (1 .. 0), Opt, Power, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "window"), "window empty");
         WE.Welch
           (X, R (1.0), Win, (Overlap => 8, others => <>), Power, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "overlap"), "overlap");
         WE.Welch
           (X (0 .. 1), R (1.0), Zero_Sum,
            (Scaling => Spectrum, others => <>), Power, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "window"), "zero normalization");
         WE.Welch (X (0 .. 6), R (1.0), Win, Opt, Power, Work, Res);
         AUnit.Assertions.Assert
           (Names (Res, "x")
            and then Res.Failure.Expected = 8
            and then Res.Failure.Found = 7,
            "x short");
         WE.Welch (X, R (1.0), Win, Opt, Power (0 .. 3), Work, Res);
         AUnit.Assertions.Assert (Names (Res, "power"), "power short");
         WE.Welch (X, R (1.0), Win, Opt, Power, Work (0 .. 22), Res);
         AUnit.Assertions.Assert (Names (Res, "scratch"), "scratch short");
         AUnit.Assertions.Assert
           (Power = [42.0, 42.0, 42.0, 42.0, 42.0], "power unchanged");
         WE.Start (State, R (1.0), Win, Opt, Power, Work, Res);
         AUnit.Assertions.Assert (Res.Ok, "start");
         WE.Push (State, X (0 .. 4), Win, Power, Work, Res);
         WE.Finish (State, Power, Count, Res);
         AUnit.Assertions.Assert
           (Names (Res, "x"), "an incomplete stream is an error");
      end Welch_Errors;

      procedure Uncertainty is
         N    : constant Natural := 8;
         Win  : Real_Array (0 .. N - 1);
         X    : Real_Array (0 .. 39);
         Sd   : constant Real_Array (0 .. 0) := [0.0];
         Sd1  : constant Real_Array (0 .. 0) := [0.125];
         Neg  : constant Real_Array (0 .. 0) := [-1.0];
         Opt  : constant Welch_Options := (Overlap => 4, others => <>);
         Pow  : Real_Array (0 .. N / 2) := [others => 0.0];
         Pow2 : Real_Array (0 .. N / 2) := [others => 0.0];
         Us   : Real_Array (0 .. N / 2) := [others => 7.0];
         Ub   : Real_Array (0 .. N / 2) := [others => 7.0];
         Ud   : Real_Array (0 .. N / 2) := [others => 7.0];
         Work : Real_Array (0 .. 2 * N + X'Length + 6 * N - 1) :=
           [others => 0.0];
         Res  : Outcome;
      begin
         for I in X'Range loop
            X (I) := R (Long_Float (I mod 7) * 0.25 - 0.5);
         end loop;
         Make_Window (Hann, Win);
         WE.Welch (X, R (2.0), Win, Opt, Pow, Work, Res);
         WE.Welch_U (X, Sd, R (2.0), Win, Opt, Pow2, Us, Ub, Ud, Work, Res);
         AUnit.Assertions.Assert (Res.Ok, "welch_u ok");
         AUnit.Assertions.Assert (Pow = Pow2, "batch bits");
         for K in Us'Range loop
            AUnit.Assertions.Assert
              (Us (K) = 0.0 and then Ub (K) = 0.0, "zero noise is zero");
            AUnit.Assertions.Assert (Ud (K) >= 0.0, "dof");
         end loop;
         WE.Welch_U (X, Sd1, R (2.0), Win, Opt, Pow2, Us, Ub, Ud, Work, Res);
         AUnit.Assertions.Assert (Res.Ok, "welch_u noise ok");
         AUnit.Assertions.Assert
           (Us (1) > 0.0 and then Ub (1) > 0.0 and then Ud (1) > 0.0,
            "noise gives uncertainty");
         WE.Welch_U
           (X, X (0 .. 2), R (2.0), Win, Opt, Pow2, Us, Ub, Ud, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "std_dev"), "std_dev length");
         WE.Welch_U (X, Neg, R (2.0), Win, Opt, Pow2, Us, Ub, Ud, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "std_dev"), "std_dev negative");
         WE.Welch_U
           (X, Sd, R (2.0), Win, Opt, Pow2, Us, Ub (0 .. 3), Ud, Work, Res);
         AUnit.Assertions.Assert
           (Names (Res, "uncertainty.bias"), "bias short");
         WE.Welch_U
           (X, Sd, R (2.0), Win, Opt, Pow2, Us (0 .. 3), Ub, Ud, Work, Res);
         AUnit.Assertions.Assert
           (Names (Res, "uncertainty.std_dev"), "std_dev out short");
         WE.Welch_U
           (X, Sd, R (2.0), Win, Opt, Pow2, Us, Ub, Ud (0 .. 3), Work, Res);
         AUnit.Assertions.Assert
           (Names (Res, "uncertainty.degrees_of_freedom"), "dof short");
         WE.Welch_U
           (X, Sd, R (2.0), Win, Opt, Pow2, Us, Ub, Ud, Work (0 .. 20), Res);
         AUnit.Assertions.Assert (Names (Res, "scratch"), "scratch short");
      end Uncertainty;
   end Checks;

   package Long_Checks is new Checks (Long_Float, F64_Array);
   package Float_Checks is new Checks (Float, Float_Array);

   procedure Test_Replay_Window
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Long_Checks.Replay_Window;
      Float_Checks.Replay_Window;
   end Test_Replay_Window;

   procedure Test_Replay_Welch (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Checks.Replay_Welch;
      Float_Checks.Replay_Welch;
   end Test_Replay_Welch;

   procedure Test_Window_Errors
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Long_Checks.Window_Errors;
      Float_Checks.Window_Errors;
   end Test_Window_Errors;

   procedure Test_Stream (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Checks.Stream_Bits;
      Float_Checks.Stream_Bits;
   end Test_Stream;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Checks.Welch_Errors;
      Float_Checks.Welch_Errors;
   end Test_Errors;

   procedure Test_Uncertainty (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Checks.Uncertainty;
      Float_Checks.Uncertainty;
   end Test_Uncertainty;

   overriding procedure Register_Tests (T : in out Welch_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_Window'Access, "cosine_window fixtures");
      Register_Routine (T, Test_Replay_Welch'Access, "welch fixtures");
      Register_Routine (T, Test_Window_Errors'Access, "window errors");
      Register_Routine (T, Test_Stream'Access, "blocks have batch bits");
      Register_Routine (T, Test_Errors'Access, "welch errors name arguments");
      Register_Routine (T, Test_Uncertainty'Access, "welch_u");
   end Register_Tests;

end Test_Welch;
