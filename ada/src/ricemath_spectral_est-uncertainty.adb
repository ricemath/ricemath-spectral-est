with Ricemath_Spectral_Est.Float_Ops;

package body Ricemath_Spectral_Est.Uncertainty
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Ops is new Ricemath_Spectral_Est.Float_Ops (Real);

   function Root (V : Real) return Real
   is (if V > 0.0 then Ops.Sqrt (V) else 0.0);

   procedure Polar
     (Value    : CT.Complex;
      Variance : CT.Complex_Variance;
      Item     : out Polar_Value;
      Result   : out Outcome)
   is
      Re                                                 : constant Real :=
        Variance.Re;
      Im                                                 : constant Real :=
        Variance.Im;
      Cov                                                : constant Real :=
        Variance.Covariance;
      Half                                               : constant Real :=
        Ops.From_F64 (0.5);
      Two                                                : constant Real :=
        Ops.From_F64 (2.0);
      Largest, Amplitude, Cos, Sin, Cross, Along, Across : Real;
   begin
      Item := (others => 0.0);
      Result := (Ok => True);
      if not (Ops.Is_Finite (Value.Re) and then Ops.Is_Finite (Value.Im)) then
         Result := Invalid ("value", "must be finite");
         return;
      end if;
      if not (Ops.Is_Finite (Re)
              and then Re >= 0.0
              and then Ops.Is_Finite (Im)
              and then Im >= 0.0
              and then Ops.Is_Finite (Cov))
      then
         Result := Invalid ("variance", "must be finite and not negative");
         return;
      end if;
      Largest := (Re + Im) * Half + Ops.Hypot ((Re - Im) * Half, Cov);
      Amplitude := Ops.Hypot (Value.Re, Value.Im);
      if Amplitude * Amplitude <= Largest then
         Result := Invalid ("value", "is zero within its uncertainty");
         return;
      end if;
      Cos := Value.Re / Amplitude;
      Sin := Value.Im / Amplitude;
      Cross := Cos * Sin * Cov * Two;
      Along := Cos * Cos * Re + Sin * Sin * Im + Cross;
      Across := Sin * Sin * Re + Cos * Cos * Im - Cross;
      Item :=
        (Amplitude         => Amplitude,
         Amplitude_Std_Dev => Root (Along),
         Phase             => Ops.Atan2 (Value.Im, Value.Re),
         Phase_Std_Dev     => Root (Across) / Amplitude);
   end Polar;

end Ricemath_Spectral_Est.Uncertainty;
