--  Test code: the reader of the tab-separated fixture files and the
--  comparison rule of the replay.

with Ada.Containers.Indefinite_Vectors;

package Fixture_Reader is

   --  Raised for a bad row; the message names the file and the line.
   Bad_Row : exception;

   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   type Row is record
      Fields : Field_Vectors.Vector;
   end record;

   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, Row);

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  Lines that start with # are skipped. The first other line holds the
   --  column names. A row with another field count raises Bad_Row.
   function Read (Path : String) return Table;

   --  The items of Text between the Sep characters (no item: empty vector).
   function Split_On
     (Text : String; Sep : Character) return Field_Vectors.Vector;

   --  The number of rows whose first field is Name.
   function Count (T : Table; Name : String) return Natural;

   --  A float field: "nan", "inf", "-inf" or a decimal number.
   --  Has_Value is False for the text "-".
   procedure Parse_Float
     (Field : String; Value : out Long_Float; Has_Value : out Boolean);

   --  |Got - Want| <= Ulps * Eps * Scale. A NaN Got fails.
   function Within
     (Got, Want, Scale, Ulps, Eps : Long_Float) return Boolean;

end Fixture_Reader;
