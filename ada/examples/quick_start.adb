with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Spectral_Est;
with Ricemath_Spectral_Est.Taper;
with Ricemath_Spectral_Est.Window;

procedure Quick_Start is
   use Ricemath_Spectral_Est;

   package Taper is new Ricemath_Spectral_Est.Taper (Long_Float, F64_Array);
   package Window is new Ricemath_Spectral_Est.Window (Long_Float, F64_Array);

   Kaiser_Window : F64_Array (0 .. 4) := [others => 0.0];
   Hann_Window   : F64_Array (0 .. 3) := [others => 0.0];
   Gain          : Long_Float;
   Bandwidth     : Long_Float;
   Result        : Outcome;

   procedure Show (Name : String; Value : Long_Float) is
   begin
      Ada.Text_IO.Put (Name & " = ");
      Ada.Long_Float_Text_IO.Put (Value, Fore => 1, Aft => 6, Exp => 0);
      Ada.Text_IO.New_Line;
   end Show;
begin
   Taper.Kaiser (5.0, Kaiser_Window, Result);
   if not Result.Ok then
      Ada.Text_IO.Put_Line ("error: " & Message (Result.Failure));
      return;
   end if;
   for I in Kaiser_Window'Range loop
      Show ("kaiser(" & Natural'Image (I) (2 .. 2) & ")", Kaiser_Window (I));
   end loop;

   Taper.Coherent_Gain (Kaiser_Window, Gain, Result);
   Show ("coherent gain", Gain);
   Taper.Noise_Bandwidth (Kaiser_Window, Bandwidth, Result);
   Show ("noise bandwidth", Bandwidth);

   Window.Cosine_Window (Hann, Periodic, Hann_Window, Result);
   for I in Hann_Window'Range loop
      Show ("hann(" & Natural'Image (I) (2 .. 2) & ")", Hann_Window (I));
   end loop;

   --  An error case: beta must not be negative.
   Taper.Kaiser (-1.0, Kaiser_Window, Result);
   if not Result.Ok then
      Ada.Text_IO.Put_Line ("error: " & Message (Result.Failure));
   end if;
end Quick_Start;
