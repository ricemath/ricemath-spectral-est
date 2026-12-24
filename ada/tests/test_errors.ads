with AUnit.Test_Cases;

package Test_Errors is
   type Error_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Error_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Error_Test);
end Test_Errors;
