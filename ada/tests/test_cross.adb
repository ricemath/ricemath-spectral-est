with Ada.Directories;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Spectral_Est.Complex_Types;
with Ricemath_Spectral_Est.Cross;
with Ricemath_Spectral_Est.Window;

package body Test_Cross is

   package FR renames Fixture_Reader;
   use Ricemath_Spectral_Est;

   package CT is new Ricemath_Spectral_Est.Complex_Types (Long_Float);
   type C_Array is array (Natural range <>) of CT.Complex;
   package W is new Ricemath_Spectral_Est.Window (Long_Float, F64_Array);
   package CR is new
     Ricemath_Spectral_Est.Cross (Long_Float, F64_Array, CT, C_Array);

   type Float_Array is array (Natural range <>) of Float;
   package CTF is new Ricemath_Spectral_Est.Complex_Types (Float);
   type CF_Array is array (Natural range <>) of CTF.Complex;
   package CRF is new
     Ricemath_Spectral_Est.Cross (Float, Float_Array, CTF, CF_Array);

   function Fixture_Path return String
   is (if Ada.Directories.Exists ("tests/fixtures/cross.tsv")
       then "tests/fixtures/cross.tsv"
       else "../tests/fixtures/cross.tsv");

   overriding function Name (T : Cross_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("cross spectrum");
   end Name;

   function Num (S : String) return Long_Float is
      V   : Long_Float;
      Has : Boolean;
   begin
      FR.Parse_Float (S, V, Has);
      return V;
   end Num;

   function Parse_List (Text : String) return F64_Array is
      Items : constant FR.Field_Vectors.Vector := FR.Split_On (Text, ',');
      Out_V : F64_Array (0 .. Natural (Items.Length) - 1);
   begin
      for I in Out_V'Range loop
         Out_V (I) := Num (Items.Element (I + 1));
      end loop;
      return Out_V;
   end Parse_List;

   function Close (Got, Want, Scale : Long_Float) return Boolean
   is (abs (Got - Want) <= 1.0e-10 * Scale);

   function Names (R : Outcome; Arg : String) return Boolean
   is (not R.Ok
       and then
         (case R.Failure.Kind is
            when Invalid_Input => Image (R.Failure.Input_Name) = Arg,
            when Length        => Image (R.Failure.Length_Name) = Arg,
            when others        => False));

   --  Replays the rows of one function of the common reference file with
   --  the tolerance of the Rust test (1e-10 times the scale).
   procedure Replay (Function_Name : String) is
      Tab  : constant FR.Table := FR.Read (Fixture_Path);
      Rows : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            F    : FR.Field_Vectors.Vector renames Row.Fields;
            Args : constant FR.Field_Vectors.Vector :=
              FR.Split_On (F.Element (2), ';');
         begin
            if F.Element (1) = Function_Name then
               Rows := Rows + 1;
               declare
                  N       : constant Natural :=
                    Natural (Num (Args.Element (2)));
                  Options : constant Welch_Options :=
                    (Overlap => Natural (Num (Args.Element (3))),
                     Detrend =>
                       (if Args.Element (5) = "none" then No_Detrend
                        else Constant_Mean),
                     Scaling =>
                       (if Args.Element (6) = "density" then Density
                        else Spectrum));
                  Win     : F64_Array (0 .. N - 1);
                  X       : constant F64_Array := Parse_List (Args.Element (7));
                  Y       : constant F64_Array := Parse_List (Args.Element (8));
                  Work    : F64_Array (0 .. 2 * N - 1) := [others => 0.0];
                  Scale   : constant Long_Float := Num (F.Element (5));
                  Res     : Outcome;
                  Count   : Natural;
                  Cmp     : C_Array (0 .. N / 2) := [others => CT.Zero];
                  Real_V  : F64_Array (0 .. N / 2) := [others => 0.0];
               begin
                  W.Cosine_Window
                    ((if Args.Element (4) = "hann" then Hann else Rectangular),
                     Periodic, Win, Res);
                  AUnit.Assertions.Assert (Res.Ok, "window ok");
                  if Function_Name = "coherence" then
                     CR.Coherence
                       (X, Y, 8.0, Win, Options, Real_V, Work, Count, Res);
                     AUnit.Assertions.Assert (Res.Ok and then Count >= 2, "ok");
                     declare
                        Want : constant F64_Array := Parse_List (F.Element (4));
                     begin
                        for K in Real_V'Range loop
                           AUnit.Assertions.Assert
                             (Real_V (K) in 0.0 .. 1.0, "range");
                           if Want (K) /= 0.0 then
                              AUnit.Assertions.Assert
                                (Close (Real_V (K), Want (K), 1.0), "coh");
                           end if;
                        end loop;
                     end;
                  else
                     if Function_Name = "cross" then
                        CR.Cross_Spectrum
                          (X, Y, 8.0, Win, Options, Cmp, Work, Count, Res);
                     elsif Function_Name = "h1" then
                        CR.Transfer_H1
                          (X, Y, 8.0, Win, Options, Cmp, Work, Count, Res);
                     else
                        CR.Transfer_H2
                          (X, Y, 8.0, Win, Options, Cmp, Work, Count, Res);
                     end if;
                     AUnit.Assertions.Assert (Res.Ok, "ok");
                     declare
                        Parts : constant FR.Field_Vectors.Vector :=
                          FR.Split_On (F.Element (4), '|');
                        Re : constant F64_Array := Parse_List (Parts.Element (1));
                        Im : constant F64_Array := Parse_List (Parts.Element (2));
                     begin
                        for K in Cmp'Range loop
                           if Function_Name = "cross"
                             or else Re (K) /= 0.0
                             or else Im (K) /= 0.0
                           then
                              AUnit.Assertions.Assert
                                (Close (Cmp (K).Re, Re (K), Scale)
                                 and then Close (Cmp (K).Im, Im (K), Scale),
                                 Function_Name & K'Image);
                           end if;
                        end loop;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      AUnit.Assertions.Assert (Rows > 0, "rows replayed");
   end Replay;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay ("cross");
      Replay ("coherence");
      Replay ("h1");
      Replay ("h2");
   end Test_Replay;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Ones    : constant F64_Array (0 .. 3) := [others => 1.0];
      X       : constant F64_Array (0 .. 7) :=
        [1.0, 2.0, -1.0, 0.5, 0.25, -2.0, 1.5, 1.0];
      Bad     : F64_Array (0 .. 7) := X;
      Options : constant Welch_Options :=
        (Overlap => 0, Detrend => No_Detrend, Scaling => Density);
      Work    : F64_Array (0 .. 15) := [others => 0.0];
      Cmp     : C_Array (0 .. 2) := [others => CT.Zero];
      Real_V  : F64_Array (0 .. 2) := [others => 0.0];
      Count   : Natural;
      Res     : Outcome;
   begin
      CR.Cross_Spectrum
        (X, X (0 .. 6), 1.0, Ones, Options, Cmp, Work, Count, Res);
      AUnit.Assertions.Assert (Names (Res, "y"), "length of y");
      --  A static expression is exact in Ada, so build the NaN at run time.
      Bad (2) := Bad (0) * Long_Float'Last;
      Bad (2) := Bad (2) * 2.0 - Bad (2) * 2.0;
      CR.Transfer_H1 (X, Bad, 1.0, Ones, Options, Cmp, Work, Count, Res);
      AUnit.Assertions.Assert (Names (Res, "y"), "y not finite");
      CR.Coherence
        (X (0 .. 3), X (0 .. 3), 1.0, Ones, Options, Real_V, Work, Count, Res);
      AUnit.Assertions.Assert (Names (Res, "x"), "one segment");
      CR.Transfer_H2
        (X, X, 1.0, Ones, Options, Cmp (0 .. 1), Work, Count, Res);
      AUnit.Assertions.Assert (Names (Res, "out"), "short out");
      CR.Periodogram
        (X (0 .. 3), 1.0, Ones, Density, No_Detrend, Real_V, Work, Res);
      AUnit.Assertions.Assert (Res.Ok, "periodogram ok");
      CR.Periodogram
        (X, 1.0, Ones, Density, No_Detrend, Real_V, Work, Res);
      AUnit.Assertions.Assert (Names (Res, "x"), "periodogram length");
   end Test_Errors;

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Options : constant Welch_Options :=
        (Overlap => 0, Detrend => No_Detrend, Scaling => Density);
      Cmp   : C_Array (0 .. 2) := [others => CT.Zero];
      Work  : F64_Array (0 .. 7) := [others => 0.0];
      Count : Natural;
      Res   : Outcome;
      FCmp  : CF_Array (0 .. 2) := [others => CTF.Zero];
      FWork : Float_Array (0 .. 23) := [others => 0.0];
   begin
      CR.Cross_Spectrum
        ([1.0, 1.0, 1.0, 1.0], [2.0, 2.0, 2.0, 2.0], 2.0,
         [1.0, 1.0, 1.0, 1.0], Options, Cmp, Work, Count, Res);
      AUnit.Assertions.Assert
        (Res.Ok and then Count = 1 and then Cmp (0).Re = 4.0, "example");
      CRF.Cross_Spectrum
        ([1.0, 1.0, 1.0, 1.0], [2.0, 2.0, 2.0, 2.0], 2.0,
         [1.0, 1.0, 1.0, 1.0], Options, FCmp, FWork, Count, Res);
      AUnit.Assertions.Assert
        (Res.Ok and then Count = 1 and then FCmp (0).Re = 4.0, "float");
      AUnit.Assertions.Assert (CR.Scratch_Len (8) = 16, "scratch f64");
      AUnit.Assertions.Assert (CRF.Scratch_Len (8) = 48, "scratch f32");
   end Test_Example;

   overriding procedure Register_Tests (T : in out Cross_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "cross fixtures");
      Register_Routine (T, Test_Errors'Access, "cross errors name arguments");
      Register_Routine (T, Test_Example'Access, "cross example");
   end Register_Tests;

end Test_Cross;
