with Ada.Numerics;
with Ricemath_Spectral_Est.Float_Ops;

package body Ricemath_Spectral_Est.Spread
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Long_Ops is new Ricemath_Spectral_Est.Float_Ops (Long_Float);

   Tau : constant Long_Float := 2.0 * Ada.Numerics.Pi;

   --  Nodes of the Lagrange kernel, and the nodes left of the position.
   Nodes : constant := 12;
   Left  : constant := 5;

   type Kernel_Weights is array (0 .. Nodes - 1) of Long_Float;

   procedure Grid_Len
     (Count : Natural; Len : out Natural; Result : out Outcome)
   is
      Need : Natural;
      M    : Natural := 1;
   begin
      Len := 0;
      Result := (Ok => True);
      if Count > Natural'Last / Oversample then
         Result := Overflow_In ("lomb_scargle_fast");
         return;
      end if;
      Need := Count * Oversample;
      while M < Need loop
         if M > Natural'Last / 2 then
            Result := Overflow_In ("lomb_scargle_fast");
            return;
         end if;
         M := M * 2;
      end loop;
      Len := Natural'Max (M, 64);
   end Grid_Len;

   --  Reverse the bit order of the places (the first step of the FFT).
   procedure Permute (Re, Im : in out F64_Array; N : Natural) is
      J   : Natural := 0;
      Bit : Natural;
      Tmp : Long_Float;
   begin
      for I in 1 .. N - 1 loop
         Bit := N / 2;
         while (J / Bit) mod 2 = 1 loop
            J := J - Bit;
            Bit := Bit / 2;
         end loop;
         J := J + Bit;
         if I < J then
            Tmp := Re (Re'First + I);
            Re (Re'First + I) := Re (Re'First + J);
            Re (Re'First + J) := Tmp;
            Tmp := Im (Im'First + I);
            Im (Im'First + I) := Im (Im'First + J);
            Im (Im'First + J) := Tmp;
         end if;
      end loop;
   end Permute;

   --  In-place FFT with the positive exponent. Both arrays have the same
   --  power-of-two length; another length leaves them unchanged.
   procedure Fft (Re, Im : in out F64_Array) is
      N      : constant Natural := Natural'Min (Re'Length, Im'Length);
      Len    : Natural := 2;
      Pow    : Natural := 1;
      Half   : Natural;
      S, C   : Long_Float;
      Start  : Natural;
      Bx     : Natural;
      Xr, Xi : Long_Float;
      Tr, Ti : Long_Float;
      Ar, Ai : Long_Float;
   begin
      while Pow < N loop
         Pow := Pow * 2;
      end loop;
      if N = 0 or else Pow /= N then
         return;
      end if;
      Permute (Re, Im, N);
      while Len <= N loop
         Half := Len / 2;
         for K in 0 .. Half - 1 loop
            Long_Ops.Sin_Cos (Tau * Long_Float (K) / Long_Float (Len), S, C);
            Start := K;
            while Start < N loop
               Bx := Re'First + Start + Half;
               Xr := Re (Bx);
               Xi := Im (Im'First + Start + Half);
               Tr := Xr * C - Xi * S;
               Ti := Xr * S + Xi * C;
               Ar := Re (Re'First + Start);
               Ai := Im (Im'First + Start);
               Re (Bx) := Ar - Tr;
               Im (Im'First + Start + Half) := Ai - Ti;
               Re (Re'First + Start) := Ar + Tr;
               Im (Im'First + Start) := Ai + Ti;
               Start := Start + Len;
            end loop;
         end loop;
         Len := Len * 2;
      end loop;
   end Fft;

   --  The 12 Lagrange weights for the fraction F (0 <= F < 1) after the
   --  node floor (x).
   function Kernel (F : Long_Float) return Kernel_Weights is
      W : Kernel_Weights;
      V : Long_Float;
   begin
      for I in W'Range loop
         V := 1.0;
         for Q in 0 .. Nodes - 1 loop
            if Q /= I then
               V :=
                 V
                 * ((F + Long_Float (Left) - Long_Float (Q))
                    / (Long_Float (I) - Long_Float (Q)));
            end if;
         end loop;
         W (I) := V;
      end loop;
      return W;
   end Kernel;

   procedure Transform
     (T      : Real_Array;
      T0     : Long_Float;
      Coeff  : not null access function (J : Natural) return Long_Float;
      G0, Dg : Long_Float;
      Gre    : in out F64_Array;
      Gim    : in out F64_Array;
      Out_Re : in out F64_Array;
      Out_Im : in out F64_Array)
   is
      Len      : constant Natural := Gre'Length;
      M        : constant Long_Float := Long_Float (Len);
      Tau_J    : Long_Float;
      S, C     : Long_Float;
      Cj, V    : Long_Float;
      X, Bs    : Long_Float;
      W        : Kernel_Weights;
      N0, Node : Natural;
      Zr, Zi   : Long_Float;
   begin
      Gre := [others => 0.0];
      Gim := [others => 0.0];
      for J in 0 .. T'Length - 1 loop
         Tau_J := Long_Float (T (T'First + J)) - T0;
         Long_Ops.Sin_Cos (Tau * G0 * Tau_J, S, C);
         Cj := Coeff (J);
         V := Dg * Tau_J;
         X := (V - Long_Float'Floor (V)) * M;
         Bs := Long_Float'Floor (X);
         W := Kernel (X - Bs);
         N0 := Natural (Bs) + Len - Left;
         for I in W'Range loop
            Node := (N0 + I) mod Len;
            Gre (Gre'First + Node) :=
              Gre (Gre'First + Node) + (W (I) * Cj) * C;
            Gim (Gim'First + Node) :=
              Gim (Gim'First + Node) + (W (I) * Cj) * S;
         end loop;
      end loop;
      Fft (Gre, Gim);
      for K in 0 .. Out_Re'Length - 1 loop
         Long_Ops.Sin_Cos (Tau * (G0 + Long_Float (K) * Dg) * T0, S, C);
         Zr := Gre (Gre'First + K);
         Zi := Gim (Gim'First + K);
         Out_Re (Out_Re'First + K) := Zr * C - Zi * S;
         Out_Im (Out_Im'First + K) := Zr * S + Zi * C;
      end loop;
   end Transform;

end Ricemath_Spectral_Est.Spread;
