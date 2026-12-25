with Test_Cross;
with Test_Docs;
with Test_Errors;
with Test_Lightcurve;
with Test_Fixtures;
with Test_Multitaper;
with Test_Taper;
with Test_Tone_Frames;
with Test_Uneven;
with Test_Welch;

package body Test_Suite is
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Test_Errors.Error_Test);
      Result.Add_Test (new Test_Docs.Docs_Test);
      Result.Add_Test (new Test_Fixtures.Fixture_Test);
      Result.Add_Test (new Test_Taper.Taper_Test);
      Result.Add_Test (new Test_Multitaper.Multitaper_Test);
      Result.Add_Test (new Test_Tone_Frames.Tone_Frames_Test);
      Result.Add_Test (new Test_Uneven.Uneven_Test);
      Result.Add_Test (new Test_Welch.Welch_Test);
      Result.Add_Test (new Test_Cross.Cross_Test);
      Result.Add_Test (new Test_Lightcurve.Lightcurve_Test);
      return Result;
   end Suite;
end Test_Suite;
