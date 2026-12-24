with AUnit.Test_Cases;

package Test_Docs is
   type Docs_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Docs_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Docs_Test);
end Test_Docs;
