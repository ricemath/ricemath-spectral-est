with Ada.Long_Float_Text_IO;
with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ricemath_Spectral_Est;
with Ricemath_Spectral_Est.Complex_Types;
with Ricemath_Spectral_Est.Cross;
with Ricemath_Spectral_Est.Frames;
with Ricemath_Spectral_Est.Lightcurve;
with Ricemath_Spectral_Est.Multitaper;
with Ricemath_Spectral_Est.Taper;
with Ricemath_Spectral_Est.Tone;
with Ricemath_Spectral_Est.Uncertainty;
with Ricemath_Spectral_Est.Uneven;
with Ricemath_Spectral_Est.Welch;

procedure Function_Examples is
   use Ricemath_Spectral_Est;
   package Maths renames Ada.Numerics.Long_Elementary_Functions;

   package CT is new Ricemath_Spectral_Est.Complex_Types (Long_Float);
   type Complex_Array is array (Natural range <>) of CT.Complex;
   type Variance_Array is array (Natural range <>) of CT.Complex_Variance;

   package Cross is new
     Ricemath_Spectral_Est.Cross (Long_Float, F64_Array, CT, Complex_Array);
   package Lightcurve is new
     Ricemath_Spectral_Est.Lightcurve (Long_Float, F64_Array);
   package Taper is new Ricemath_Spectral_Est.Taper (Long_Float, F64_Array);
   package Multitaper is new
     Ricemath_Spectral_Est.Multitaper (Long_Float, F64_Array);
   package Tone is new
     Ricemath_Spectral_Est.Tone (Long_Float, F64_Array, CT, Complex_Array);
   package Uncertainty is new
     Ricemath_Spectral_Est.Uncertainty (Long_Float, CT);
   package Frames is new
     Ricemath_Spectral_Est.Frames
       (Long_Float, F64_Array, CT, Complex_Array, Variance_Array);
   package Uneven is new Ricemath_Spectral_Est.Uneven (Long_Float, F64_Array);
   package Welch is new Ricemath_Spectral_Est.Welch (Long_Float, F64_Array);

   Result : Outcome;

   --  A value with 6 digits after the point; a tiny value prints as zero.
   procedure Show (Name : String; Value : Long_Float) is
   begin
      Ada.Text_IO.Put (Name & " = ");
      Ada.Long_Float_Text_IO.Put
        ((if abs Value < 5.0E-7 then 0.0 else Value),
         Fore => 1,
         Aft  => 6,
         Exp  => 0);
      Ada.Text_IO.New_Line;
   end Show;

   function Idx (I : Natural) return String
   is (Natural'Image (I) (2 .. Natural'Image (I)'Last));

   procedure Show_Count (Name : String; Value : Natural) is
   begin
      Ada.Text_IO.Put_Line (Name & " = " & Idx (Value));
   end Show_Count;

   procedure Header (Name : String) is
   begin
      Ada.Text_IO.Put_Line ("== " & Name);
   end Header;

   --  Prints the error text, or nothing when the call worked.
   procedure Check is
   begin
      if not Result.Ok then
         Ada.Text_IO.Put_Line ("error: " & Message (Result.Failure));
      end if;
   end Check;

   procedure Show_Complex (Name : String; Value : CT.Complex) is
   begin
      Show (Name & ".re", Value.Re);
      Show (Name & ".im", Value.Im);
   end Show_Complex;

   Pi : constant Long_Float := Ada.Numerics.Pi;

   --  A complex sine of Freq cycles per sample and size Amp.
   function Wave (Amp, Freq : Long_Float; J : Natural) return CT.Complex
   is (CT.New_Complex
         (Amp * Maths.Cos (2.0 * Pi * Freq * Long_Float (J)),
          Amp * Maths.Sin (2.0 * Pi * Freq * Long_Float (J))));

   --  Real samples for the spectrum examples: a sine at 0.25 cycles per
   --  sample and a small offset.
   Samples : F64_Array (0 .. 15) := [others => 0.0];

   --  Complex samples for the tone examples.
   Signal : Complex_Array (0 .. 31) := [others => CT.Zero];

   One_Std : constant F64_Array (0 .. 0) := [0 => 0.1];
begin
   for J in Samples'Range loop
      Samples (J) :=
        Maths.Sin (2.0 * Pi * 0.25 * Long_Float (J) + 0.5)
        + 0.2 * Long_Float (J mod 3);
   end loop;
   for J in Signal'Range loop
      Signal (J) :=
        (Re => Wave (1.0, 0.1, J).Re + Wave (0.5, 0.3, J).Re,
         Im => Wave (1.0, 0.1, J).Im + Wave (0.5, 0.3, J).Im);
   end loop;

   Header ("Dpss");
   declare
      Tapers : F64_Array (0 .. 15) := [others => 0.0];
      Ratios : F64_Array (0 .. 1) := [others => 0.0];
      Work   : F64_Array (0 .. 23) := [others => 0.0];
   begin
      Taper.Dpss (2.0, 2, Tapers, Ratios, Work, Result);
      Check;
      Show ("ratio(0)", Ratios (0));
      Show ("ratio(1)", Ratios (1));
      Show ("taper(0)(0)", Tapers (0));
      Show ("taper(0)(3)", Tapers (3));
   end;

   Header ("Multitaper");
   declare
      Set     : constant Multitaper.Tapers := (2.0, 3);
      Power   : F64_Array (0 .. 8) := [others => 0.0];
      Scratch : F64_Array (0 .. 139) := [others => 0.0];
   begin
      Multitaper.Multitaper (Samples, 1.0, Set, Power, Scratch, Result);
      Check;
      for K in 0 .. 8 loop
         Show ("power(" & Idx (K) & ")", Power (K));
      end loop;
   end;

   Header ("Multitaper_Adaptive");
   declare
      Set     : constant Multitaper.Tapers := (2.0, 3);
      Power   : F64_Array (0 .. 8) := [others => 0.0];
      Scratch : F64_Array (0 .. 139) := [others => 0.0];
   begin
      Multitaper.Multitaper_Adaptive
        (Samples, 1.0, Set, Power, Scratch, Result);
      Check;
      for K in 0 .. 8 loop
         Show ("power(" & Idx (K) & ")", Power (K));
      end loop;
   end;

   Header ("Multitaper_F_Test");
   declare
      Set     : constant Multitaper.Tapers := (2.0, 3);
      F       : F64_Array (0 .. 8) := [others => 0.0];
      Scratch : F64_Array (0 .. 139) := [others => 0.0];
   begin
      Multitaper.Multitaper_F_Test (Samples, 1.0, Set, F, Scratch, Result);
      Check;
      for K in 0 .. 8 loop
         Show ("f(" & Idx (K) & ")", F (K));
      end loop;
   end;

   Header ("Multitaper_U");
   declare
      Set       : constant Multitaper.Tapers := (2.0, 3);
      Power     : F64_Array (0 .. 8) := [others => 0.0];
      Power_Std : F64_Array (0 .. 8) := [others => 0.0];
      Bias      : F64_Array (0 .. 8) := [others => 0.0];
      Dof       : F64_Array (0 .. 8) := [others => 0.0];
      Scratch   : F64_Array (0 .. 139) := [others => 0.0];
   begin
      Multitaper.Multitaper_U
        (Samples, One_Std, 1.0, Set, Equal, Power, Power_Std, Bias, Dof,
         Scratch, Result);
      Check;
      Show ("power(4)", Power (4));
      Show ("power std(4)", Power_Std (4));
      Show ("bias(4)", Bias (4));
      Show ("dof(4)", Dof (4));
   end;

   Header ("Tone_Frequency");
   declare
      Work  : Complex_Array (0 .. 31) := [others => CT.Zero];
      Value : Long_Float;
   begin
      Tone.Tone_Frequency (Signal, Work, Value, Result);
      Check;
      Show ("frequency", Value);
   end;

   Header ("Tone_Frequency_U");
   declare
      Work  : Complex_Array (0 .. 31) := [others => CT.Zero];
      Std   : constant Complex_Array (0 .. 0) := [0 => (0.01, 0.01)];
      Value : Long_Float;
      U     : Long_Float;
   begin
      Tone.Tone_Frequency_U (Signal, Std, Work, Value, U, Result);
      Check;
      Show ("frequency", Value);
      Show ("uncertainty", U);
   end;

   Header ("Naff");
   declare
      Work    : Complex_Array (0 .. 31) := [others => CT.Zero];
      Found   : F64_Array (0 .. 1) := [others => 0.0];
   begin
      Tone.Naff (Signal, 2, Found, Work, Result);
      Check;
      Show ("tone(0)", Found (0));
      Show ("tone(1)", Found (1));
   end;

   Header ("Polar");
   declare
      Item : Uncertainty.Polar_Value;
   begin
      Uncertainty.Polar ((3.0, 4.0), (0.04, 0.04, 0.0), Item, Result);
      Check;
      Show ("amplitude", Item.Amplitude);
      Show ("amplitude std dev", Item.Amplitude_Std_Dev);
      Show ("phase", Item.Phase);
      Show ("phase std dev", Item.Phase_Std_Dev);
   end;

   declare
      Eight   : constant F64_Array (0 .. 7) :=
        [1.0, 2.0, 3.0, 4.0, 5.0, 4.0, 3.0, 2.0];
      Window  : constant F64_Array (0 .. 3) :=
        [0.08, 0.77, 1.0, 0.77];
      Frame   : Complex_Array (0 .. 8) := [others => CT.Zero];
      Var     : Variance_Array (0 .. 8) := [others => CT.Zero_Variance];
      Scratch : Complex_Array (0 .. 23) := [others => CT.Zero];
      Count   : Natural;
      Back    : F64_Array (0 .. 7) := [others => 0.0];
      Covered : Natural;
   begin
      Header ("Stft");
      Frames.Stft (Eight, Window, 2, Frame, Scratch, Count, Result);
      Check;
      Show_Count ("frames", Count);
      Show_Complex ("frame(1)(1)", Frame (1 * 3 + 1));

      Header ("Istft");
      Frames.Istft (Frame, Window, 2, Back, Scratch, Covered, Result);
      Check;
      Show_Count ("covered", Covered);
      for I in 0 .. 7 loop
         Show ("x(" & Idx (I) & ")", Back (I));
      end loop;

      Header ("Stft_U");
      Frames.Stft_U
        (Eight, One_Std, Window, 2, Frame, Var, Scratch, Count, Result);
      Check;
      Show_Count ("frames", Count);
      Show ("variance(1)(1).re", Var (1 * 3 + 1).Re);
      Show ("variance(1)(1).im", Var (1 * 3 + 1).Im);
      Show ("variance(1)(1).covariance", Var (1 * 3 + 1).Covariance);
   end;

   declare
      Wave4   : constant F64_Array (0 .. 7) :=
        [1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0, 0.0];
      Output  : Complex_Array (0 .. 7) := [others => CT.Zero];
      Var     : Variance_Array (0 .. 7) := [others => CT.Zero_Variance];
      Scratch : Complex_Array (0 .. 23) := [others => CT.Zero];
   begin
      Header ("Analytic_Signal");
      Frames.Analytic_Signal (Wave4, Output, Scratch, Result);
      Check;
      for I in 0 .. 3 loop
         Show_Complex ("z(" & Idx (I) & ")", Output (I));
      end loop;

      Header ("Analytic_Signal_U");
      Frames.Analytic_Signal_U (Wave4, One_Std, Output, Var, Scratch, Result);
      Check;
      Show ("variance(0).re", Var (0).Re);
      Show ("variance(0).im", Var (0).Im);
      Show ("variance(0).covariance", Var (0).Covariance);
   end;

   declare
      Times  : constant F64_Array (0 .. 11) :=
        [0.0, 0.7, 1.1, 2.0, 2.9, 3.3, 4.1, 5.0, 5.4, 6.2, 7.1, 7.9];
      Values : F64_Array (0 .. 11) := [others => 0.0];
      Freqs  : constant F64_Array (0 .. 4) := [0.1, 0.2, 0.3, 0.4, 0.5];
      Power  : F64_Array (0 .. 4) := [others => 0.0];
      Std    : F64_Array (0 .. 4) := [others => 0.0];
      Bias   : F64_Array (0 .. 4) := [others => 0.0];
      Opts   : constant Uneven.Lomb_Scargle_Options := (Terms => 1, Fit_Mean => True);
      Len    : Natural;
   begin
      for I in Values'Range loop
         Values (I) := Maths.Sin (2.0 * Pi * 0.2 * Times (I)) + 0.1 * Times (I) / 8.0;
      end loop;

      Header ("Lomb_Scargle");
      Uneven.Lomb_Scargle (Times, Values, One_Std, Freqs, Opts, Power, Result);
      Check;
      for K in Power'Range loop
         Show ("power(" & Idx (K) & ")", Power (K));
      end loop;

      Header ("Fast_Scratch_Len");
      Uneven.Fast_Scratch_Len (Freqs'Length, Opts, Len, Result);
      Check;
      Show_Count ("scratch length", Len);

      Header ("Lomb_Scargle_Fast");
      declare
         Scratch : F64_Array (0 .. Len - 1) := [others => 0.0];
      begin
         Power := [others => 0.0];
         Uneven.Lomb_Scargle_Fast
           (Times, Values, One_Std, Freqs, Opts, Power, Scratch, Result);
         Check;
         for K in Power'Range loop
            Show ("power(" & Idx (K) & ")", Power (K));
         end loop;
      end;

      Header ("Lomb_Scargle_U");
      Power := [others => 0.0];
      Uneven.Lomb_Scargle_U
        (Times, Values, One_Std, Freqs, Opts, Power, Std, Bias, Result);
      Check;
      Show ("power(1)", Power (1));
      Show ("std dev(1)", Std (1));
      Show ("bias(1)", Bias (1));

      Header ("False_Alarm_Probability");
      declare
         Value : Long_Float;
      begin
         Uneven.False_Alarm_Probability (0.7, 12, Opts, Value, Result);
         Check;
         Show ("probability", Value);
      end;
   end;

   declare
      Data     : constant F64_Array (0 .. 15) :=
        [1.0, 3.0, 2.0, 5.0, 4.0, 6.0, 3.0, 2.0,
         1.0, 4.0, 6.0, 5.0, 2.0, 3.0, 1.0, 2.0];
      Window   : constant F64_Array (0 .. 7) := [others => 1.0];
      Opts     : constant Welch_Options := (Overlap => 4, others => <>);
      Power    : F64_Array (0 .. 4) := [others => 0.0];
      Std      : F64_Array (0 .. 4) := [others => 0.0];
      Bias     : F64_Array (0 .. 4) := [others => 0.0];
      Dof      : F64_Array (0 .. 4) := [others => 0.0];
      Scratch  : F64_Array (0 .. 23) := [others => 0.0];
      State    : Welch.Welch_State;
      Count    : Natural;
   begin
      Header ("Welch");
      Welch.Welch (Data, 1.0, Window, Opts, Power, Scratch, Result);
      Check;
      for K in Power'Range loop
         Show ("power(" & Idx (K) & ")", Power (K));
      end loop;

      Header ("Start");
      Power := [others => 1.0];
      Welch.Start (State, 1.0, Window, Opts, Power, Scratch, Result);
      Check;
      Show ("power(0)", Power (0));

      Header ("Push");
      Welch.Push (State, Data (0 .. 5), Window, Power, Scratch, Result);
      Check;
      Welch.Push (State, Data (6 .. 15), Window, Power, Scratch, Result);
      Check;
      Ada.Text_IO.Put_Line ("two pushes done");

      Header ("Finish");
      Welch.Finish (State, Power, Count, Result);
      Check;
      Show_Count ("segments", Count);
      for K in Power'Range loop
         Show ("power(" & Idx (K) & ")", Power (K));
      end loop;

      Header ("Welch_U");
      declare
         Big : F64_Array (0 .. 47) := [others => 0.0];
      begin
         Welch.Welch_U
           (Data, One_Std, 1.0, Window, Opts, Power, Std, Bias, Dof, Big,
            Result);
         Check;
         Show ("power(1)", Power (1));
         Show ("std dev(1)", Std (1));
         Show ("bias(1)", Bias (1));
         Show ("dof(1)", Dof (1));
      end;
   end;

   --  Periodogram: the two-signal group (Cross) shares its call style.
   declare
      Data    : constant F64_Array (0 .. 3) := [others => 1.0];
      Window  : constant F64_Array (0 .. 3) := [others => 1.0];
      Power   : F64_Array (0 .. 2) := [others => 0.0];
      Scratch : F64_Array (0 .. 23) := [others => 0.0];
   begin
      Header ("Periodogram");
      Cross.Periodogram
        (Data, 2.0, Window, Density, No_Detrend, Power, Scratch, Result);
      Check;
      for K in Power'Range loop
         Show ("power(" & Idx (K) & ")", Power (K));
      end loop;
   end;

   --  Drw_Covariance: the light curve group (Lightcurve).
   declare
      Item  : constant Lightcurve.Walk := (Std_Dev => 1.0, Tau => 4.0);
      Value : Long_Float := 0.0;
   begin
      Header ("Drw_Covariance");
      Lightcurve.Drw_Covariance (0.0, Item, Value, Result);
      Check;
      Show ("covariance", Value);
   end;
end Function_Examples;
