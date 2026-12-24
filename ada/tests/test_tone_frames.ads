with AUnit.Test_Cases;

package Test_Tone_Frames is
   type Tone_Frames_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Tone_Frames_Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Tone_Frames_Test);
end Test_Tone_Frames;
