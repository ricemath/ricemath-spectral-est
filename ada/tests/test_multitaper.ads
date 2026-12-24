with AUnit.Test_Cases;

package Test_Multitaper is
   type Multitaper_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Multitaper_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Multitaper_Test);
end Test_Multitaper;
