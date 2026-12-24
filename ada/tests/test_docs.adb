with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Quick_Start;

package body Test_Docs is

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   use type Ada.Containers.Count_Type;

   --  The repository root, seen from the repository root or from ada/.
   function Root return String
   is (if Ada.Directories.Exists ("docs/ada.md") then "" else "../");

   function Read_Lines (Path : String) return Line_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Contains (Text, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   function Starts (Text, Part : String) return Boolean
   is (Text'Length >= Part'Length
       and then Text (Text'First .. Text'First + Part'Length - 1) = Part);

   function Has_Line (Lines : Line_Vectors.Vector; Text : String) return Boolean
   is (for some L of Lines => L = Text);

   --  The lines of the first fenced block that follows the line with Marker.
   function Block_After
     (Lines : Line_Vectors.Vector; Marker : String) return Line_Vectors.Vector
   is
      Result : Line_Vectors.Vector;
      Found  : Boolean := False;
      Inside : Boolean := False;
   begin
      for L of Lines loop
         if Inside then
            exit when Starts (L, "```");
            Result.Append (L);
         elsif Found and then Starts (L, "```") then
            Inside := True;
         elsif Contains (L, Marker) then
            Found := True;
         end if;
      end loop;
      return Result;
   end Block_After;

   --  Fails with the number and the text of the first line that differs.
   procedure Same (What : String; Want, Got : Line_Vectors.Vector) is
   begin
      for I in 1 .. Natural'Min (Natural (Want.Length), Natural (Got.Length))
      loop
         AUnit.Assertions.Assert
           (Want (I) = Got (I),
            What & " line" & I'Image & ": the page has '" & Want (I)
            & "' but the program has '" & Got (I) & "'");
      end loop;
      AUnit.Assertions.Assert
        (Want.Length = Got.Length,
         What & ": the page has" & Want.Length'Image
         & " lines but the program has" & Got.Length'Image);
   end Same;

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Page   : constant Line_Vectors.Vector :=
        Read_Lines (Root & "docs/ada.md");
      Out_Name : constant String := Root & "target/ada/quick_start.out";
      File   : Ada.Text_IO.File_Type;
   begin
      Same
        ("docs/ada.md quick start code",
         Block_After (Page, "<!-- code of ada/examples/quick_start.adb -->"),
         Read_Lines (Root & "ada/examples/quick_start.adb"));

      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Out_Name);
      Ada.Text_IO.Set_Output (File);
      Quick_Start;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (File);

      Same
        ("docs/ada.md quick start output",
         Block_After (Page, "<!-- output of ada/examples/quick_start.adb -->"),
         Read_Lines (Out_Name));
   end Test_Example;

   --  Each subprogram of a public package has a section of its own.
   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Page  : constant Line_Vectors.Vector :=
        Read_Lines (Root & "docs/ada.md");
      Units : constant array (1 .. 8) of access constant String :=
        [new String'("taper"), new String'("window"),
         new String'("multitaper"), new String'("tone"),
         new String'("uncertainty"), new String'("frames"),
         new String'("uneven"), new String'("welch")];
   begin
      for U of Units loop
         declare
            Spec : constant Line_Vectors.Vector :=
              Read_Lines
                (Root & "ada/src/ricemath_spectral_est-" & U.all & ".ads");
         begin
            for L of Spec loop
               for Kind in 1 .. 2 loop
                  declare
                     Word : constant String :=
                       (if Kind = 1 then "   procedure " else "   function ");
                  begin
                     if Starts (L, Word) and then L (L'First + 3) /= ' ' then
                        declare
                           Name : constant String :=
                             L (L'First + Word'Length .. L'Last);
                           Stop : constant Natural :=
                             Ada.Strings.Fixed.Index (Name, " ");
                           Id   : constant String :=
                             (if Stop = 0 then Name
                              else Name (Name'First .. Stop - 1));
                        begin
                           AUnit.Assertions.Assert
                             (Has_Line (Page, "### `" & Id & "`"),
                              "docs/ada.md has no section for " & Id);
                        end;
                     end if;
                  end;
               end loop;
            end loop;
         end;
      end loop;
   end Test_Functions;

   --  The page has each part that the user page check wants.
   procedure Test_Page (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Page : constant Line_Vectors.Vector :=
        Read_Lines (Root & "docs/ada.md");
   begin
      for Part of
        [new String'("## Install"), new String'("## Quick start"),
         new String'("## Functions"), new String'("## Errors"),
         new String'("## Number types"), new String'("## Accuracy"),
         new String'("## Release notes"), new String'("## Help"),
         new String'("## Technical notes"),
         new String'("<!-- user-page -->")]
      loop
         AUnit.Assertions.Assert
           (Has_Line (Page, Part.all), "docs/ada.md lacks " & Part.all);
      end loop;
   end Test_Page;

   --  The Alire manifest has each field that the index shows.
   procedure Test_Manifest (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Lines : constant Line_Vectors.Vector :=
        Read_Lines (Root & "ada/alire.toml");

      function Value (Key : String) return String is
      begin
         for L of Lines loop
            if Starts (L, Key & " = ") then
               return L (L'First + Key'Length + 3 .. L'Last);
            end if;
         end loop;
         AUnit.Assertions.Assert (False, "ada/alire.toml lacks " & Key);
         return "";
      end Value;
   begin
      for Key of
        [new String'("description"), new String'("long-description"),
         new String'("website"), new String'("authors"),
         new String'("maintainers"), new String'("maintainers-logins"),
         new String'("licenses"), new String'("tags")]
      loop
         AUnit.Assertions.Assert (Value (Key.all)'Length > 2, Key.all);
      end loop;
      --  The value of description has two quotes around its text.
      AUnit.Assertions.Assert
        (Value ("description")'Length - 2 <= 72,
         "the description has more than 72 characters");
      AUnit.Assertions.Assert
        (Value ("maintainers") = "[""Kevin J. Rice <info@ricemath.com>""]",
         "wrong maintainers");
      AUnit.Assertions.Assert
        (Value ("maintainers-logins") = "[""justanyone""]",
         "wrong maintainers-logins");
      AUnit.Assertions.Assert
        (Contains (Value ("long-description"), "https://ricemath.com/spectralest"),
         "the long description lacks the link");
   end Test_Manifest;

   overriding function Name (T : Docs_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("docs");
   end Name;

   overriding procedure Register_Tests (T : in out Docs_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Example'Access, "example equals the page");
      Register_Routine (T, Test_Functions'Access, "each function has a section");
      Register_Routine (T, Test_Page'Access, "page parts");
      Register_Routine (T, Test_Manifest'Access, "alire manifest fields");
   end Register_Tests;

end Test_Docs;
