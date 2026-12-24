with AUnit.Assertions;
with Ricemath_Spectral_Est;
with Ricemath_Spectral_Est.Complex_Types;

package body Test_Errors is

   use Ricemath_Spectral_Est;

   package Float_Types is new Complex_Types (Float);
   package Long_Types is new Complex_Types (Long_Float);

   overriding function Name (T : Error_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("errors, version and constants");
   end Name;

   procedure Check (Got, Want : String) is
   begin
      AUnit.Assertions.Assert (Got = Want, "got '" & Got & "', want '" & Want & "'");
   end Check;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check (Version, "0.1.0");
   end Test_Version;

   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Error :=
        (Kind => Invalid_Input, Input_Name => Make ("x"),
         Input_Reason => Make ("must not be empty"));
   begin
      Check (Message (E), "x: must not be empty");
   end Test_Invalid;

   procedure Test_Length (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Error :=
        (Kind => Length, Length_Name => Make ("out"), Expected => 17,
         Found => 4);
   begin
      Check (Message (E), "out: length 4, expected 17");
   end Test_Length;

   procedure Test_Overflow (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Error := (Kind => Overflow, Function_Name => Make ("welch"));
   begin
      Check (Message (E), "welch: the value does not fit");
   end Test_Overflow;

   procedure Test_Write (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Error := (Kind => Write);
   begin
      Check (Message (E), "the writer reported an error");
   end Test_Write;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Float_Types.Zero.Re = 0.0 and then Float_Types.Zero.Im = 0.0,
         "Float zero");
      AUnit.Assertions.Assert
        (Long_Types.Zero.Re = 0.0 and then Long_Types.Zero.Im = 0.0,
         "Long_Float zero");
      AUnit.Assertions.Assert
        (Float_Types.Zero_Variance.Covariance = 0.0
         and then Long_Types.Zero_Variance.Re = 0.0,
         "variance zero");
      AUnit.Assertions.Assert
        (Welch_Options'(others => <>).Overlap = 0
         and then Welch_Options'(others => <>).Detrend = Constant_Mean
         and then Welch_Options'(others => <>).Scaling = Density,
         "Welch default");
   end Test_Constants;

   overriding procedure Register_Tests (T : in out Error_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Invalid'Access, "invalid input text");
      Register_Routine (T, Test_Length'Access, "length text");
      Register_Routine (T, Test_Overflow'Access, "overflow text");
      Register_Routine (T, Test_Write'Access, "write text");
      Register_Routine (T, Test_Constants'Access, "constants, both float types");
   end Register_Tests;

end Test_Errors;
