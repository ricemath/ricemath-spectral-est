with Ada.Directories;
with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Spectral_Est.Float_Ops;

package body Test_Fixtures is

   package FR renames Fixture_Reader;

   package Float_Ops is new Ricemath_Spectral_Est.Float_Ops (Float);
   package Long_Ops is new Ricemath_Spectral_Est.Float_Ops (Long_Float);

   Path : constant String :=
     (if Ada.Directories.Exists ("tests/fixtures/values.tsv")
      then "tests/fixtures/values.tsv"
      else "../tests/fixtures/values.tsv");

   overriding function Name (T : Fixture_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("fixture reader and float helpers");
   end Name;

   procedure Test_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant FR.Table := FR.Read (Path);
      --  The counts of the Go reader for the same file.
      procedure Check (Name : String; Want : Natural) is
      begin
         AUnit.Assertions.Assert
           (FR.Count (Tab, Name) = Want,
            Name & " rows:" & FR.Count (Tab, Name)'Image);
      end Check;
   begin
      AUnit.Assertions.Assert (Natural (Tab.Rows.Length) = 160, "all rows");
      AUnit.Assertions.Assert (Natural (Tab.Columns.Length) = 5, "columns");
      Check ("analytic_signal", 4);
      Check ("cosine_window", 60);
      Check ("dpss", 3);
      Check ("dpss_ratios", 3);
      Check ("kaiser", 15);
      Check ("lomb_scargle", 8);
      Check ("multitaper", 2);
      Check ("multitaper_adaptive", 2);
      Check ("multitaper_f_test", 2);
      Check ("polar", 12);
      Check ("stft", 2);
      Check ("tone", 15);
      Check ("welch", 32);
   end Test_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Name : constant String := "bad_fixture.tmp";
      Raised : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Name);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         declare
            Tab : constant FR.Table := FR.Read (Name);
         begin
            AUnit.Assertions.Assert (Tab.Rows.Is_Empty, "not reached");
         end;
      exception
         when E : FR.Bad_Row =>
            Raised := True;
            AUnit.Assertions.Assert
              (Ada.Exceptions.Exception_Message (E) = Name & ": 4: 1 fields, expected 2",
               Ada.Exceptions.Exception_Message (E));
      end;
      Ada.Directories.Delete_File (Name);
      AUnit.Assertions.Assert (Raised, "Bad_Row raised");
   end Test_Bad_Row;

   procedure Test_Parse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V, NaN : Long_Float;
      Ok     : Boolean;
   begin
      FR.Parse_Float ("nan", NaN, Ok);
      AUnit.Assertions.Assert (Ok and then NaN /= NaN, "nan");
      FR.Parse_Float ("inf", V, Ok);
      AUnit.Assertions.Assert (Ok and then V > Long_Float'Last, "inf");
      FR.Parse_Float ("-inf", V, Ok);
      AUnit.Assertions.Assert (Ok and then V < -Long_Float'Last, "-inf");
      FR.Parse_Float ("-", V, Ok);
      AUnit.Assertions.Assert (not Ok, "dash");
      FR.Parse_Float ("1.5e-3", V, Ok);
      AUnit.Assertions.Assert (Ok and then V = 1.5E-3, "number");
      AUnit.Assertions.Assert (FR.Within (1.0, 1.0 + 1.0E-15, 1.0, 8.0, 2.0E-16), "within");
      AUnit.Assertions.Assert
        (not FR.Within (1.0, 1.1, 1.0, 8.0, 2.0E-16)
         and then not FR.Within (NaN, 1.0, 1.0, 8.0, 2.0E-16),
         "outside");
   end Test_Parse;

   --  The test values of go/: the exact results, to 4 machine epsilons.
   generic
      with package Ops is new Ricemath_Spectral_Est.Float_Ops (<>);
   procedure Check_Ops;

   procedure Check_Ops is
      function G (X : Long_Float) return Ops.Real renames Ops.From_F64;
      Eps : constant Long_Float := Ops.To_F64 (Ops.Epsilon);

      procedure Near (Name : String; Got : Ops.Real; Want : Long_Float) is
      begin
         AUnit.Assertions.Assert
           (FR.Within (Ops.To_F64 (Got), Want, Long_Float'Max (1.0, abs Want), 4.0, Eps),
            Name & " got" & Ops.To_F64 (Got)'Image);
      end Near;

      S, C : Ops.Real;
   begin
      Near ("sqrt", Ops.Sqrt (G (2.0)), 1.4142135623730951);
      Near ("cos", Ops.Cos (G (1.0)), 0.5403023058681398);
      Near ("ln", Ops.Ln (G (10.0)), 2.302585092994046);
      Near ("exp", Ops.Exp (G (1.0)), 2.718281828459045);
      Ops.Sin_Cos (G (1.0), S, C);
      Near ("sin", S, 0.8414709848078965);
      Near ("sin_cos cos", C, 0.5403023058681398);
      Near ("atan2", Ops.Atan2 (G (1.0), G (1.0)), 0.7853981633974483);
      Near ("atan2 quadrant", Ops.Atan2 (G (1.0), G (-1.0)), 2.356194490192345);
      Near ("hypot", Ops.Hypot (G (3.0), G (4.0)), 5.0);
      Near ("round up", Ops.Round (G (2.5)), 3.0);
      Near ("round down", Ops.Round (G (-2.5)), -3.0);
      Near ("round near", Ops.Round (G (2.4)), 2.0);
      AUnit.Assertions.Assert (Ops.Is_Finite (Ops.Sqrt (G (4.0))), "finite");
      AUnit.Assertions.Assert (not Ops.Is_Finite (Ops.Exp (G (1000.0))), "exp overflow");
   end Check_Ops;

   procedure Check_Float is new Check_Ops (Float_Ops);
   procedure Check_Long is new Check_Ops (Long_Ops);

   procedure Test_Ops (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float;
      Check_Long;
      AUnit.Assertions.Assert (Float_Ops.To_F64 (Float_Ops.Epsilon) = 2.0 ** (-23), "f32 eps");
      AUnit.Assertions.Assert (Long_Ops.To_F64 (Long_Ops.Epsilon) = 2.0 ** (-52), "f64 eps");
   end Test_Ops;

   overriding procedure Register_Tests (T : in out Fixture_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Counts'Access, "row counts equal the Go reader");
      Register_Routine (T, Test_Bad_Row'Access, "a bad row names the line");
      Register_Routine (T, Test_Parse'Access, "float fields and tolerance");
      Register_Routine (T, Test_Ops'Access, "float helpers, both float types");
   end Register_Tests;

end Test_Fixtures;
