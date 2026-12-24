with AUnit.Test_Cases;

package Test_Cross is
   type Cross_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Cross_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Cross_Test);
end Test_Cross;
