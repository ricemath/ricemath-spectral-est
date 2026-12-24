with AUnit.Test_Cases;

package Test_Uneven is
   type Uneven_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Uneven_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Uneven_Test);
end Test_Uneven;
