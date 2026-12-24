with Ada.Characters.Latin_1;
with Ada.Text_IO;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   function Inf return Long_Float is
      Big : Long_Float := Long_Float'Last;
   begin
      Big := Big * Big;
      return Big;
   end Inf;

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Ada.Characters.Latin_1.HT then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Last : constant Natural :=
              (if Raw'Length > 0
                 and then Raw (Raw'Last) = Ada.Characters.Latin_1.CR
               then Raw'Last - 1
               else Raw'Last);
            Line : constant String := Raw (Raw'First .. Last);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Result.Columns.Is_Empty then
               Result.Columns := Split (Line);
            else
               declare
                  Fields : constant Field_Vectors.Vector := Split (Line);
               begin
                  if Fields.Length /= Result.Columns.Length then
                     raise Bad_Row
                       with Path & ":" & Number'Image & ":"
                            & Fields.Length'Image & " fields, expected"
                            & Result.Columns.Length'Image;
                  end if;
                  Result.Rows.Append (Row'(Fields => Fields));
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Split_On
     (Text : String; Sep : Character) return Field_Vectors.Vector
   is
      Result : Field_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      if Text'Length = 0 then
         return Result;
      end if;
      for I in Text'Range loop
         if Text (I) = Sep then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split_On;

   function Count (T : Table; Name : String) return Natural is
      N : Natural := 0;
   begin
      for R of T.Rows loop
         if R.Fields.First_Element = Name then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count;

   procedure Parse_Float
     (Field : String; Value : out Long_Float; Has_Value : out Boolean) is
   begin
      Has_Value := Field /= "-";
      Value := 0.0;
      if not Has_Value then
         return;
      elsif Field = "nan" then
         Value := Inf - Inf;
      elsif Field = "inf" then
         Value := Inf;
      elsif Field = "-inf" then
         Value := -Inf;
      else
         Value := Long_Float'Value (Field);
      end if;
   exception
      when Constraint_Error =>
         raise Bad_Row with "bad float field """ & Field & """";
   end Parse_Float;

   function Within
     (Got, Want, Scale, Ulps, Eps : Long_Float) return Boolean is
   begin
      return abs (Got - Want) <= Ulps * Eps * Scale;
   end Within;

end Fixture_Reader;
