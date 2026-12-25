with AUnit.Test_Cases;

package Test_Lightcurve is
   type Lightcurve_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Lightcurve_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Lightcurve_Test);
end Test_Lightcurve;
