with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Spectral_Est.Float_Ops;
with Ricemath_Spectral_Est.Multitaper;
with Test_Taper;

package body Test_Multitaper is

   package FR renames Fixture_Reader;
   use Ricemath_Spectral_Est;

   subtype Float_Array is Test_Taper.Float_Array;

   package Long_MT is new
     Ricemath_Spectral_Est.Multitaper (Long_Float, F64_Array);
   package Float_MT is new
     Ricemath_Spectral_Est.Multitaper (Float, Float_Array);

   overriding function Name (T : Multitaper_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("multitaper");
   end Name;

   function Num (S : String) return Long_Float is
      V   : Long_Float;
      Has : Boolean;
   begin
      FR.Parse_Float (S, V, Has);
      return V;
   end Num;

   function Starts (Text, Arg : String) return Boolean
   is (Text'Length >= Arg'Length
       and then Text (Text'First .. Text'First + Arg'Length - 1) = Arg);

   --  True when the outcome is an input or length error that names Arg.
   function Names (R : Outcome; Arg : String) return Boolean
   is (not R.Ok
       and then
         (case R.Failure.Kind is
            when Invalid_Input => Starts (Image (R.Failure.Input_Name), Arg),
            when Length        => Starts (Image (R.Failure.Length_Name), Arg),
            when others        => False));

   function Scratch_Len (N, Count : Natural) return Natural
   is (Count * (N + 4) + 5 * N);

   --  The replay of the multitaper fixture rows, with the Rust bound
   --  64 * epsilon * scale.
   generic
      type Real is digits <>;
      type Real_Array is array (Natural range <>) of Real;
      with
        package MT is new Ricemath_Spectral_Est.Multitaper (Real, Real_Array);
   procedure Replay;

   procedure Replay is
      package RO is new Ricemath_Spectral_Est.Float_Ops (Real);
      Eps : constant Long_Float := RO.To_F64 (RO.Epsilon);
      Tab : constant FR.Table := FR.Read (Test_Taper.Fixture_Path);
      Res : Outcome;
   begin
      for Row of Tab.Rows loop
         declare
            F    : FR.Field_Vectors.Vector renames Row.Fields;
            Kind : constant String := F.Element (1);
            Args : constant FR.Field_Vectors.Vector :=
              FR.Split_On (F.Element (2), ';');
            Xs   : constant FR.Field_Vectors.Vector :=
              (if Kind (1 .. 3) = "mul"
               then FR.Split_On (Args.Element (4), ',')
               else FR.Field_Vectors.Empty_Vector);
         begin
            if Kind (1 .. 3) = "mul" then
               declare
                  N    : constant Natural := Natural (Xs.Length);
                  Set  : constant MT.Tapers :=
                    (Half_Bandwidth => RO.From_F64 (Num (Args.Element (2))),
                     Count          => Natural (Num (Args.Element (3))));
                  X    : Real_Array (0 .. N - 1);
                  Out_V : Real_Array (0 .. N / 2) := [others => 0.0];
                  Work : F64_Array (0 .. Scratch_Len (N, Set.Count) - 1);
                  Want : constant FR.Field_Vectors.Vector :=
                    FR.Split_On (F.Element (4), ',');
                  Rate : constant Real := RO.From_F64 (Num (Args.Element (1)));
               begin
                  AUnit.Assertions.Assert (F.Element (3) = "", "no error rows");
                  for I in X'Range loop
                     X (I) := RO.From_F64 (Num (Xs.Element (I + 1)));
                  end loop;
                  if Kind = "multitaper" then
                     MT.Multitaper (X, Rate, Set, Out_V, Work, Res);
                  elsif Kind = "multitaper_adaptive" then
                     MT.Multitaper_Adaptive (X, Rate, Set, Out_V, Work, Res);
                  else
                     MT.Multitaper_F_Test (X, Rate, Set, Out_V, Work, Res);
                  end if;
                  AUnit.Assertions.Assert (Res.Ok, Kind & " ok");
                  AUnit.Assertions.Assert
                    (Natural (Want.Length) = Out_V'Length, Kind & ": count");
                  for K in Out_V'Range loop
                     AUnit.Assertions.Assert
                       (FR.Within
                          (RO.To_F64 (Out_V (K)),
                           Num (Want.Element (K + 1)),
                           Num (F.Element (5)),
                           64.0,
                           Eps),
                        Kind & ": bin" & K'Image);
                  end loop;
               end;
            end if;
         end;
      end loop;
   end Replay;

   procedure Replay_Long is new Replay (Long_Float, F64_Array, Long_MT);
   procedure Replay_Float is new Replay (Float, Float_Array, Float_MT);

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Long;
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Float;
   end Test_Replay_F32;

   type Seed_Type is mod 2**64;

   --  The normal generator of the Rust tests.
   function Normal (Seed : in out Seed_Type) return Long_Float is
      function Uniform return Long_Float is
      begin
         Seed := Seed * 6_364_136_223_846_793_005 + 1;
         return (Long_Float (Seed / 2**32) + 0.5) / 4_294_967_296.0;
      end Uniform;
      A : constant Long_Float := Uniform;
      B : constant Long_Float := Uniform;
      package EF renames Ada.Numerics.Long_Elementary_Functions;
   begin
      return EF.Sqrt (-2.0 * EF.Log (A)) * EF.Cos (6.283185307179586 * B);
   end Normal;

   --  Port of f_test_is_large_at_a_line_and_scale_free.
   procedure Test_F_Line (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package EF renames Ada.Numerics.Long_Elementary_Functions;
      N      : constant := 64;
      Set    : constant Long_MT.Tapers := (4.0, 7);
      Seed   : Seed_Type := 3;
      X, Y   : F64_Array (0 .. N - 1);
      F, G   : F64_Array (0 .. N / 2);
      Work   : F64_Array (0 .. Scratch_Len (N, 7) - 1);
      Res    : Outcome;
   begin
      for J in X'Range loop
         X (J) :=
           5.0 * EF.Cos (6.283185307179586 * 8.0 * Long_Float (J) / 64.0)
           + 0.1 * Normal (Seed);
         Y (J) := 3.0 * X (J);
      end loop;
      Long_MT.Multitaper_F_Test (X, 1.0, Set, F, Work, Res);
      AUnit.Assertions.Assert (Res.Ok, "f test ok");
      Long_MT.Multitaper_F_Test (Y, 1.0, Set, G, Work, Res);
      AUnit.Assertions.Assert (Res.Ok, "f test ok");
      AUnit.Assertions.Assert (F (8) > 100.0 and then F (8) > 20.0 * F (20), "line");
      for K in F'Range loop
         AUnit.Assertions.Assert
           (abs (F (K) - G (K)) <= 1.0e-9 * Long_Float'Max (F (K), 1.0), "scale free");
      end loop;
   end Test_F_Line;

   --  Port of invalid_inputs_name_arguments_and_leave_power_unchanged.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X     : constant F64_Array (0 .. 7) :=
        [1.0, 2.0, -1.0, 0.5, 0.25, 1.5, -0.5, 2.0];
      Ok    : constant Long_MT.Tapers := (2.0, 2);
      Work  : F64_Array (0 .. Scratch_Len (8, 2) - 1) := [others => 0.0];
      P     : F64_Array (0 .. 4) := [others => 7.0];
      Short : F64_Array (0 .. 3) := [others => 0.0];
      Res   : Outcome;
      Zero  : Long_Float := 0.0;
      Bad   : F64_Array := X;

      procedure Bad_Set (Set : Long_MT.Tapers) is
      begin
         Long_MT.Multitaper (X, 1.0, Set, P, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "tapers"), "tapers");
         Long_MT.Multitaper_Adaptive (X, 1.0, Set, P, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "tapers"), "tapers adaptive");
         Long_MT.Multitaper_F_Test (X, 1.0, Set, P, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "tapers"), "tapers f test");
      end Bad_Set;
   begin
      Long_MT.Multitaper (X, 0.0, Ok, P, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "rate"), "rate 0");
      Long_MT.Multitaper (X, Zero / Zero, Ok, P, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "rate"), "rate nan");
      Long_MT.Multitaper (F64_Array'(1 .. 0 => 0.0), 1.0, Ok, P, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "x"), "empty x");
      Zero := 1.0;
      Bad (3) := Long_Float'Last * (Zero + 1.0);
      Long_MT.Multitaper (Bad, 1.0, Ok, P, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "x"), "infinite x");
      Bad_Set ((2.0, 0));
      Bad_Set ((2.0, 9));
      Bad_Set ((0.0, 2));
      Bad_Set ((4.0, 2));
      Long_MT.Multitaper_F_Test (X, 1.0, (2.0, 1), P, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "tapers"), "one taper f test");
      Long_MT.Multitaper (X, 1.0, Ok, Short, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "power"), "power");
      Long_MT.Multitaper_F_Test (X, 1.0, Ok, Short, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "f"), "f");
      Long_MT.Multitaper (X, 1.0, Ok, P, Work (0 .. 9), Res);
      AUnit.Assertions.Assert (Names (Res, "scratch"), "scratch");
      AUnit.Assertions.Assert (P = F64_Array'(0 .. 4 => 7.0), "power unchanged");
   end Test_Errors;

   --  Port of uncertainty_values_have_the_bits_of_the_plain_functions_and_zero_gives_zero.
   procedure Test_Uncertainty (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N     : constant := 24;
      Set   : constant Long_MT.Tapers := (2.5, 4);
      Seed  : Seed_Type := 11;
      X     : F64_Array (0 .. N - 1);
      Work  : F64_Array (0 .. Scratch_Len (N, 4) - 1);
      Plain, P, U, B, D : F64_Array (0 .. N / 2);
      Res   : Outcome;
      Zeros : constant F64_Array (0 .. 0) := [others => 0.0];
      Each  : constant F64_Array (0 .. N - 1) := [others => 0.0];
      Small  : constant F64_Array (0 .. 0) := [others => 0.2];
   begin
      for J in X'Range loop
         X (J) := Normal (Seed);
      end loop;
      for Mode in Weighting loop
         if Mode = Equal then
            Long_MT.Multitaper (X, 1.5, Set, Plain, Work, Res);
         else
            Long_MT.Multitaper_Adaptive (X, 1.5, Set, Plain, Work, Res);
         end if;
         AUnit.Assertions.Assert (Res.Ok, "plain ok");
         for S in 1 .. 3 loop
            case S is
               when 1 =>
                  Long_MT.Multitaper_U (X, Zeros, 1.5, Set, Mode, P, U, B, D, Work, Res);
               when 2 =>
                  Long_MT.Multitaper_U (X, Each, 1.5, Set, Mode, P, U, B, D, Work, Res);
               when others =>
                  Long_MT.Multitaper_U (X, Small, 1.5, Set, Mode, P, U, B, D, Work, Res);
            end case;
            AUnit.Assertions.Assert (Res.Ok, "u ok");
            AUnit.Assertions.Assert (P = Plain, "the bits of the plain function");
            for K in U'Range loop
               AUnit.Assertions.Assert (D (K) > 0.0, "degrees of freedom");
               if S < 3 then
                  AUnit.Assertions.Assert (U (K) = 0.0 and then B (K) = 0.0, "zero gives zero");
               else
                  AUnit.Assertions.Assert (U (K) > 0.0 and then B (K) > 0.0, "positive");
               end if;
            end loop;
         end loop;
      end loop;
   end Test_Uncertainty;

   --  Port of invalid_std_dev_names_std_dev.
   procedure Test_U_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X    : constant F64_Array (0 .. 7) :=
        [1.0, 2.0, -1.0, 0.5, 0.25, 1.5, -0.5, 2.0];
      Set  : constant Long_MT.Tapers := (2.0, 2);
      Work : F64_Array (0 .. Scratch_Len (8, 2) - 1);
      P, U, B, D : F64_Array (0 .. 4);
      Res  : Outcome;
   begin
      Long_MT.Multitaper_U
        (X, [0.0, 0.0], 1.0, Set, Equal, P, U, B, D, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "std_dev"), "std_dev length");
      Long_MT.Multitaper_U
        (X, [-1.0], 1.0, Set, Equal, P, U, B, D, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "std_dev"), "std_dev negative");
      Long_MT.Multitaper_U
        (X, [1.0], 1.0, Set, Equal, P, U (0 .. 3), B, D, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "uncertainty.std_dev"), "short std");
      Long_MT.Multitaper_U
        (X, [1.0], 1.0, Set, Equal, P, U, B (0 .. 3), D, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "uncertainty.bias"), "short bias");
      Long_MT.Multitaper_U
        (X, [1.0], 1.0, Set, Equal, P, U, B, D (0 .. 3), Work, Res);
      AUnit.Assertions.Assert
        (Names (Res, "uncertainty.degrees_of_freedom"), "short dof");
   end Test_U_Errors;

   --  Port of sizes_without_fixtures_give_finite_nonnegative_results.
   procedure Test_Sizes (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Seed : Seed_Type := 5;
      Res  : Outcome;
   begin
      for N in 1 .. 40 loop
         declare
            Count : constant Natural := Natural'Min (N, 3);
            Half  : constant Long_Float := Long_Float (N) / 4.0;
            X     : F64_Array (0 .. N - 1);
            P     : F64_Array (0 .. N / 2);
            Work  : F64_Array (0 .. Scratch_Len (N, Count) - 1);
         begin
            for J in X'Range loop
               X (J) := Normal (Seed);
            end loop;
            if Half > 0.0 then
               Long_MT.Multitaper_Adaptive (X, 2.0, (Half, Count), P, Work, Res);
               AUnit.Assertions.Assert (Res.Ok, "adaptive ok n" & N'Image);
               for V of P loop
                  AUnit.Assertions.Assert (V >= 0.0 and then V <= Long_Float'Last, "finite power");
               end loop;
            end if;
         end;
      end loop;
   end Test_Sizes;

   overriding procedure Register_Tests (T : in out Multitaper_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_F64'Access, "multitaper fixtures f64");
      Register_Routine (T, Test_Replay_F32'Access, "multitaper fixtures f32");
      Register_Routine (T, Test_F_Line'Access, "F test at a line, scale free");
      Register_Routine (T, Test_Errors'Access, "errors name the argument");
      Register_Routine (T, Test_Uncertainty'Access, "uncertainty bits and zeros");
      Register_Routine (T, Test_U_Errors'Access, "uncertainty errors");
      Register_Routine (T, Test_Sizes'Access, "small sizes are finite");
   end Register_Tests;

end Test_Multitaper;
