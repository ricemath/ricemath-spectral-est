with AUnit.Test_Cases;

package Test_Taper is
   --  Array of the f32 instance (shared with Test_Multitaper). The f64
   --  instance uses Ricemath_Spectral_Est.F64_Array.
   type Float_Array is array (Natural range <>) of Float;

   type Taper_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Taper_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Taper_Test);

   --  The fixture file, found from the project folder or from ada/.
   function Fixture_Path return String;
end Test_Taper;
