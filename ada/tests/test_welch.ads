with AUnit.Test_Cases;

package Test_Welch is
   type Welch_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Welch_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Welch_Test);
end Test_Welch;
