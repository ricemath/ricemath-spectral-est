with AUnit.Test_Cases;

package Test_Fixtures is
   type Fixture_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Fixture_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Fixture_Test);
end Test_Fixtures;
