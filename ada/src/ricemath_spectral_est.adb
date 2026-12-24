package body Ricemath_Spectral_Est
  with SPARK_Mode => On
is

   function Make (S : String) return Text is
      R : Text;
   begin
      R.Data (1 .. S'Length) := S;
      R.Len := S'Length;
      return R;
   end Make;

   function Invalid (Name, Reason : String) return Outcome
   is (Ok      => False,
       Failure =>
         (Kind         => Invalid_Input,
          Input_Name   => Make (Name),
          Input_Reason => Make (Reason)));

   function Length_Of (Name : String; Expected, Found : Natural) return Outcome
   is (Ok      => False,
       Failure =>
         (Kind        => Length,
          Length_Name => Make (Name),
          Expected    => Expected,
          Found       => Found));

   function Overflow_In (Name : String) return Outcome
   is (Ok      => False,
       Failure => (Kind => Overflow, Function_Name => Make (Name)));

   function Image (T : Text) return String is
   begin
      return T.Data (1 .. T.Len);
   end Image;

   function Number (N : Natural) return String is
      pragma
        SPARK_Mode (Off);  --  string building is outside the proved subset
      Digits_Text : constant String := Natural'Image (N);
   begin
      return Digits_Text (Digits_Text'First + 1 .. Digits_Text'Last);
   end Number;

   function Message (E : Error) return String is
      pragma
        SPARK_Mode (Off);  --  string building is outside the proved subset
   begin
      case E.Kind is
         when Invalid_Input =>
            return Image (E.Input_Name) & ": " & Image (E.Input_Reason);

         when Length        =>
            return
              Image (E.Length_Name)
              & ": length "
              & Number (E.Found)
              & ", expected "
              & Number (E.Expected);

         when Overflow      =>
            return Image (E.Function_Name) & ": the value does not fit";

         when Write         =>
            return "the writer reported an error";
      end case;
   end Message;

end Ricemath_Spectral_Est;
