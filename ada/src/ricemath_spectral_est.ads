--  Spectral estimation. Ada 2022 port of the Rust crate; errors are values.

package Ricemath_Spectral_Est
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.0.0";

   Max_Text : constant := 64;

   --  A short text that the caller names (an argument or a function).
   type Text is record
      Data : String (1 .. Max_Text) := [others => ' '];
      Len  : Natural range 0 .. Max_Text := 0;
   end record;

   function Make (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String;

   type Error_Kind is (Invalid_Input, Length, Overflow, Write);

   type Error (Kind : Error_Kind := Write) is record
      case Kind is
         when Invalid_Input =>
            Input_Name   : Text;
            Input_Reason : Text;

         when Length =>
            Length_Name : Text;
            Expected    : Natural;
            Found       : Natural;

         when Overflow =>
            Function_Name : Text;

         when Write =>
            null;
      end case;
   end record;

   --  The Rust Display text of an error.
   function Message (E : Error) return String;

   --  A function result: no error, or the error.
   type Outcome (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The error constructors. Each text is at most Max_Text characters.
   function Invalid (Name, Reason : String) return Outcome
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function Length_Of (Name : String; Expected, Found : Natural) return Outcome
   with Pre => Name'Length <= Max_Text;

   function Overflow_In (Name : String) return Outcome
   with Pre => Name'Length <= Max_Text;

   --  The caller's f64 buffer type (scratch and work space).
   type F64_Array is array (Natural range <>) of Long_Float;

   type Weighting is (Equal, Adaptive);
   type Scaling is (Density, Spectrum);
   type Detrend is (No_Detrend, Constant_Mean);
   type Cosine_Window is
     (Rectangular, Hann, Hamming, Blackman, Blackman_Harris, Flat_Top);
   type Symmetry is (Symmetric, Periodic);

   type Welch_Options is record
      Overlap : Natural := 0;
      Detrend : Ricemath_Spectral_Est.Detrend := Constant_Mean;
      Scaling : Ricemath_Spectral_Est.Scaling := Density;
   end record;

end Ricemath_Spectral_Est;
