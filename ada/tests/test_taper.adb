with Ada.Directories;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Spectral_Est.Float_Ops;
with Ricemath_Spectral_Est.Taper;

package body Test_Taper is

   package FR renames Fixture_Reader;
   use Ricemath_Spectral_Est;

   package Long_Taper is new
     Ricemath_Spectral_Est.Taper (Long_Float, F64_Array);
   package Float_Taper is new
     Ricemath_Spectral_Est.Taper (Float, Float_Array);

   function Fixture_Path return String
   is (if Ada.Directories.Exists ("tests/fixtures/values.tsv")
       then "tests/fixtures/values.tsv"
       else "../tests/fixtures/values.tsv");

   overriding function Name (T : Taper_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("taper");
   end Name;

   function Num (S : String) return Long_Float is
      V   : Long_Float;
      Has : Boolean;
   begin
      FR.Parse_Float (S, V, Has);
      return V;
   end Num;

   --  True when the outcome is an input or length error that names Arg.
   function Starts (Text, Arg : String) return Boolean
   is (Text'Length >= Arg'Length
       and then Text (Text'First .. Text'First + Arg'Length - 1) = Arg);

   function Names (R : Outcome; Arg : String) return Boolean
   is (not R.Ok
       and then
         (case R.Failure.Kind is
            when Invalid_Input => Starts (Image (R.Failure.Input_Name), Arg),
            when Length        => Starts (Image (R.Failure.Length_Name), Arg),
            when others        => False));

   --  The replay of the kaiser, dpss and dpss_ratios fixture rows.
   generic
      type Real is digits <>;
      type Real_Array is array (Natural range <>) of Real;
      with
        package TP is new Ricemath_Spectral_Est.Taper (Real, Real_Array);
   procedure Replay;

   procedure Replay is
      package RO is new Ricemath_Spectral_Est.Float_Ops (Real);
      Eps : constant Long_Float := RO.To_F64 (RO.Epsilon);
      Tab : constant FR.Table := FR.Read (Fixture_Path);

      procedure Compare
        (Name  : String;
         Got   : Real_Array;
         Want  : String;
         Scale : Long_Float;
         Ulps  : Long_Float)
      is
         Items : constant FR.Field_Vectors.Vector := FR.Split_On (Want, ',');
      begin
         AUnit.Assertions.Assert
           (Natural (Items.Length) = Got'Length, Name & ": value count");
         for I in Got'Range loop
            AUnit.Assertions.Assert
              (FR.Within
                 (RO.To_F64 (Got (I)),
                  Num (Items.Element (I - Got'First + 1)),
                  Scale,
                  Ulps,
                  Eps),
               Name & ": item" & I'Image);
         end loop;
      end Compare;

      Res : Outcome;
   begin
      for Row of Tab.Rows loop
         declare
            F    : FR.Field_Vectors.Vector renames Row.Fields;
            Args : constant FR.Field_Vectors.Vector :=
              FR.Split_On (F.Element (2), ';');
         begin
            if F.Element (1) = "kaiser" then
               declare
                  N   : constant Natural := Natural (Num (Args.Element (2)));
                  Buf : Real_Array (0 .. N - 1);
               begin
                  AUnit.Assertions.Assert (F.Element (3) = "", "no error rows");
                  TP.Kaiser (RO.From_F64 (Num (Args.Element (1))), Buf, Res);
                  AUnit.Assertions.Assert (Res.Ok, "kaiser ok");
                  Compare ("kaiser " & F.Element (2), Buf, F.Element (4), Num (F.Element (5)), 128.0);
               end;
            elsif F.Element (1) = "dpss" or else F.Element (1) = "dpss_ratios" then
               declare
                  N     : constant Natural := Natural (Num (Args.Element (1)));
                  Count : constant Natural := Natural (Num (Args.Element (3)));
                  Buf   : Real_Array (0 .. N * Count - 1);
                  Rat   : Real_Array (0 .. Count - 1);
                  Work  : F64_Array (0 .. 3 * N - 1);
               begin
                  AUnit.Assertions.Assert (F.Element (3) = "", "no error rows");
                  TP.Dpss
                    (RO.From_F64 (Num (Args.Element (2))), Count, Buf, Rat, Work, Res);
                  AUnit.Assertions.Assert (Res.Ok, "dpss ok");
                  if F.Element (1) = "dpss" then
                     Compare
                       ("dpss " & F.Element (2), Buf, F.Element (4), Num (F.Element (5)), 256.0);
                  else
                     Compare
                       ("dpss_ratios " & F.Element (2), Rat, F.Element (4), Num (F.Element (5)), 256.0);
                  end if;
               end;
            end if;
         end;
      end loop;
   end Replay;

   procedure Replay_Long is new Replay (Long_Float, F64_Array, Long_Taper);
   procedure Replay_Float is new Replay (Float, Float_Array, Float_Taper);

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

   --  Dot product of two tapers of the buffer.
   function Dot (Buf : F64_Array; A, B, N : Natural) return Long_Float is
      Sum : Long_Float := 0.0;
   begin
      for K in 0 .. N - 1 loop
         Sum := Sum + Buf (A * N + K) * Buf (B * N + K);
      end loop;
      return Sum;
   end Dot;

   --  Port of orthonormal_tapers_at_other_sizes.
   procedure Test_Orthonormal (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Sizes : constant array (1 .. 7) of Natural := [2, 3, 7, 17, 31, 65, 127];
      Res   : Outcome;
   begin
      for N of Sizes loop
         declare
            Count : constant Natural := Natural'Min (N, 9);
            Buf   : F64_Array (0 .. N * Count - 1);
            Rat   : F64_Array (0 .. Count - 1);
            Work  : F64_Array (0 .. 3 * N - 1);
         begin
            Long_Taper.Dpss (0.75, Count, Buf, Rat, Work, Res);
            AUnit.Assertions.Assert (Res.Ok, "dpss ok");
            for I in 0 .. Count - 1 loop
               for J in 0 .. Count - 1 loop
                  AUnit.Assertions.Assert
                    (abs (Dot (Buf, I, J, N) - (if I = J then 1.0 else 0.0))
                     < 1.0e-12,
                     "orthonormal n" & N'Image & I'Image & J'Image);
               end loop;
               for K in 0 .. N - 1 loop
                  declare
                     Mirror : constant Long_Float := Buf (I * N + N - 1 - K);
                     Want   : constant Long_Float :=
                       (if I mod 2 = 0 then Mirror else -Mirror);
                  begin
                     AUnit.Assertions.Assert
                       (abs (Buf (I * N + K) - Want) < 1.0e-12, "symmetry");
                  end;
               end loop;
            end loop;
            for K in 0 .. Count - 1 loop
               AUnit.Assertions.Assert (Rat (K) in 0.0 .. 1.0, "ratio range");
               if K > 0 then
                  AUnit.Assertions.Assert
                    (Rat (K - 1) + 1.0e-14 >= Rat (K), "ratios fall");
               end if;
            end loop;
         end;
      end loop;
   end Test_Orthonormal;

   --  Port of window_figures_and_kaiser_properties.
   procedure Test_Figures (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Sizes : constant array (1 .. 5) of Natural := [1, 3, 7, 19, 66];
      Betas : constant array (1 .. 5) of Long_Float :=
        [0.0, 2.0, 40.0, 700.0, 1.0e300];
      Res   : Outcome;
      V     : Long_Float;
   begin
      for N of Sizes loop
         declare
            W : F64_Array (0 .. N - 1);
         begin
            for B of Betas loop
               Long_Taper.Kaiser (B, W, Res);
               AUnit.Assertions.Assert (Res.Ok, "kaiser ok");
               for I in W'Range loop
                  AUnit.Assertions.Assert (W (I) in 0.0 .. 1.0, "kaiser range");
                  AUnit.Assertions.Assert
                    (W (I) = W (N - 1 - I), "kaiser symmetric");
               end loop;
            end loop;
            Long_Taper.Kaiser (0.0, W, Res);
            Long_Taper.Coherent_Gain (W, V, Res);
            AUnit.Assertions.Assert (Res.Ok and then V = 1.0, "flat gain");
            Long_Taper.Noise_Bandwidth (W, V, Res);
            AUnit.Assertions.Assert (Res.Ok and then V = 1.0, "flat bandwidth");
         end;
      end loop;
      Long_Taper.Coherent_Gain ([0.0, 1.0, 0.0], V, Res);
      AUnit.Assertions.Assert (Res.Ok and then V = 1.0 / 3.0, "gain 1/3");
      Long_Taper.Noise_Bandwidth ([0.0, 1.0, 0.0], V, Res);
      AUnit.Assertions.Assert (Res.Ok and then V = 3.0, "bandwidth 3");
      Long_Taper.Coherent_Gain ([1.0e308, 1.0e308], V, Res);
      AUnit.Assertions.Assert (Res.Ok and then V = 1.0e308, "gain at 1e308");
      Long_Taper.Noise_Bandwidth ([1.0e308, 1.0e308], V, Res);
      AUnit.Assertions.Assert (Res.Ok and then V = 1.0, "bandwidth at 1e308");
   end Test_Figures;

   type Floats is array (Positive range <>) of Long_Float;

   --  A product that the compiler cannot fold, so it is a run-time infinity.
   function Scaled (X : Long_Float) return Long_Float
   is (Long_Float'Last * X);
   pragma No_Inline (Scaled);

   Inf : constant Long_Float := Scaled (2.0);
   Nan : constant Long_Float := Inf - Inf;

   --  Port of invalid_inputs_name_the_argument_and_preserve_outputs.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Buf  : F64_Array (0 .. 11) := [others => 42.0];
      Rat  : F64_Array (0 .. 2) := [others => 42.0];
      Work : F64_Array (0 .. 11) := [others => 0.0];
      None : F64_Array (1 .. 0);
      Res  : Outcome;
      V    : Long_Float;
   begin
      for Beta of Floats'(-1.0, Nan, Inf) loop
         Long_Taper.Kaiser (Beta, Buf, Res);
         AUnit.Assertions.Assert (Names (Res, "beta"), "kaiser beta");
      end loop;
      Long_Taper.Kaiser (1.0, None, Res);
      AUnit.Assertions.Assert (Names (Res, "out"), "kaiser out");
      for Half of Floats'(0.0, -1.0, 2.0, Nan, Inf) loop
         Long_Taper.Dpss (Half, 3, Buf, Rat, Work, Res);
         AUnit.Assertions.Assert (Names (Res, "half_bandwidth"), "half");
      end loop;
      Long_Taper.Dpss (1.0, 0, Buf, Rat, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "count"), "count 0");
      Long_Taper.Dpss (0.25, 7, Buf, Rat, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "out"), "out length");
      Long_Taper.Dpss (0.25, 12, Buf, Rat, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "count"), "count above n");
      Long_Taper.Dpss (1.0, 3, Buf, None, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "ratios"), "ratios");
      Long_Taper.Dpss (1.0, 3, Buf, Rat, None, Res);
      AUnit.Assertions.Assert (Names (Res, "work"), "work");
      AUnit.Assertions.Assert
        (Buf = F64_Array'(0 .. 11 => 42.0) and then Rat = F64_Array'(0 .. 2 => 42.0),
         "outputs unchanged");
      Long_Taper.Coherent_Gain (None, V, Res);
      AUnit.Assertions.Assert (Names (Res, "window"), "empty window");
      Long_Taper.Noise_Bandwidth (None, V, Res);
      AUnit.Assertions.Assert (Names (Res, "window"), "empty window");
      Long_Taper.Coherent_Gain ([Nan], V, Res);
      AUnit.Assertions.Assert (Names (Res, "window"), "nan window");
      Long_Taper.Noise_Bandwidth ([Inf], V, Res);
      AUnit.Assertions.Assert (Names (Res, "window"), "inf window");
      Long_Taper.Noise_Bandwidth ([1.0, -1.0], V, Res);
      AUnit.Assertions.Assert (Names (Res, "window"), "zero sum");
      Long_Taper.Noise_Bandwidth ([0.0], V, Res);
      AUnit.Assertions.Assert (Names (Res, "window"), "zero window");
   end Test_Errors;

   --  Port of bandwidth_boundaries_and_singleton, without the residual check.
   procedure Test_Bandwidth (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Sizes : constant array (1 .. 4) of Natural := [1, 4, 11, 24];
      Res   : Outcome;
   begin
      for N of Sizes loop
         for Pick in 1 .. 3 loop
            declare
               Size : constant Long_Float := Long_Float (N);
               Half : constant Long_Float :=
                 (case Pick is
                    when 1      => 1.0e-10,
                    when 2      => 0.2 * Size,
                    when others => (0.5 - 1.0e-10) * Size);
               Buf  : F64_Array (0 .. N * N - 1);
               Rat  : F64_Array (0 .. N) := [others => 0.0];
               Work : F64_Array (0 .. 3 * N) := [others => 0.0];
               Sum  : Long_Float := 0.0;
            begin
               Rat (N) := 42.0;
               Work (3 * N) := 42.0;
               Long_Taper.Dpss (Half, N, Buf, Rat (0 .. N - 1), Work (0 .. 3 * N - 1), Res);
               AUnit.Assertions.Assert (Res.Ok, "dpss ok");
               AUnit.Assertions.Assert
                 (Rat (N) = 42.0 and then Work (3 * N) = 42.0, "guard");
               for K in 0 .. N - 1 loop
                  Sum := Sum + Rat (K);
               end loop;
               AUnit.Assertions.Assert
                 (abs (Sum - 2.0 * Half) < 1.0e-12, "ratios sum");
               if N = 1 then
                  AUnit.Assertions.Assert (Buf (0) = 1.0, "singleton taper");
                  AUnit.Assertions.Assert
                    (abs (Rat (0) - 2.0 * Half) < 1.0e-15, "singleton ratio");
               end if;
            end;
         end loop;
      end loop;
   end Test_Bandwidth;

   overriding procedure Register_Tests (T : in out Taper_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_F64'Access, "taper fixtures f64");
      Register_Routine (T, Test_Replay_F32'Access, "taper fixtures f32");
      Register_Routine (T, Test_Orthonormal'Access, "orthonormal tapers");
      Register_Routine (T, Test_Figures'Access, "window figures and kaiser");
      Register_Routine (T, Test_Errors'Access, "taper errors name the argument");
      Register_Routine (T, Test_Bandwidth'Access, "bandwidth boundaries");
   end Register_Tests;

end Test_Taper;
