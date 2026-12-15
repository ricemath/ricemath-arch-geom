with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Doc_Example;

package body Doc_Tests is

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   Page_Name : constant String := "docs/ada.md";
   LF        : constant Character := Character'Val (10);

   function Read_Lines (Name : String) return Line_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Split (Text : String) return Line_Vectors.Vector is
      Result : Line_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = LF then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   --  The lines of the fenced block that follows the marker line.
   function Block
     (Page : Line_Vectors.Vector; Marker : String; First : out Positive)
      return Line_Vectors.Vector
   is
      Result : Line_Vectors.Vector;
      Index  : Natural := 0;
   begin
      First := 1;
      for I in Page.First_Index .. Page.Last_Index loop
         if Page (I) = Marker then
            Index := I + 2;
            exit;
         end if;
      end loop;
      AUnit.Assertions.Assert
        (Index > 0, Page_Name & ": missing marker " & Marker);
      First := Index;
      while Index <= Page.Last_Index and then Page (Index) /= "```" loop
         Result.Append (Page (Index));
         Index := Index + 1;
      end loop;
      return Result;
   end Block;

   function Difference
     (Want, Got : Line_Vectors.Vector; First_Line : Positive) return String is
   begin
      for I in 1 .. Natural'Max (Natural (Want.Length), Natural (Got.Length))
      loop
         declare
            W : constant String :=
              (if I <= Natural (Want.Length) then Want (I) else "<none>");
            G : constant String :=
              (if I <= Natural (Got.Length) then Got (I) else "<none>");
         begin
            if W /= G then
               return
                 Page_Name & " line" & Natural'Image (First_Line + I - 1)
                 & ": page has '" & W & "', example has '" & G & "'";
            end if;
         end;
      end loop;
      return "";
   end Difference;

   function First_Difference
     (Expected, Actual : String; First_Line : Positive) return String is
   begin
      return Difference (Split (Expected), Split (Actual), First_Line);
   end First_Difference;

   procedure Run_Example is
      Page  : constant Line_Vectors.Vector := Read_Lines (Page_Name);
      Code  : constant Line_Vectors.Vector :=
        Read_Lines ("ada/examples/doc_example.adb");
      First : Positive;
      Text  : constant Line_Vectors.Vector :=
        Block (Page, "<!-- expected output of ada/examples/doc_example.adb -->",
               First);
      Diff  : constant String :=
        Difference (Text, Split (Doc_Example.Output), First);
      Code_First : Positive;
      Shown : constant Line_Vectors.Vector :=
        Block (Page, "<!-- code of ada/examples/doc_example.adb -->",
               Code_First);
   begin
      AUnit.Assertions.Assert (Diff = "", Diff);
      declare
         Code_Diff : constant String := Difference (Shown, Code, Code_First);
      begin
         AUnit.Assertions.Assert (Code_Diff = "", Code_Diff);
      end;
   end Run_Example;

   procedure Run_Changed_Line is
      Want : constant String := "a" & LF & "b" & LF;
   begin
      AUnit.Assertions.Assert
        (First_Difference (Want, Want, 10) = "", "equal texts");
      declare
         Text : constant String := First_Difference (Want, "a" & LF & "c" & LF, 10);
      begin
         AUnit.Assertions.Assert
           (Ada.Strings.Fixed.Index (Text, "line 11") > 0, Text);
      end;
   end Run_Changed_Line;

   function Has_Section (Page : Line_Vectors.Vector; Name : String)
      return Boolean
   is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Name);
   begin
      for Line of Page loop
         if Line'Length > 4 and then Line (Line'First .. Line'First + 3) = "### "
         then
            declare
               Head : constant String :=
                 Ada.Characters.Handling.To_Lower
                   (Line (Line'First + 4 .. Line'Last));
            begin
               if Head = Lower
                 or else (Head'Length > Lower'Length + 2
                          and then Head (Head'Last - Lower'Length - 1
                                         .. Head'Last) = "::" & Lower)
               then
                  return True;
               end if;
            end;
         end if;
      end loop;
      return False;
   end Has_Section;

   --  The name of a function declared at the package level (3 spaces).
   function Function_Name (Line : String) return String is
      Key : constant String := "   function ";
   begin
      if Line'Length > Key'Length
        and then Line (Line'First .. Line'First + Key'Length - 1) = Key
      then
         declare
            Rest : constant String :=
              Line (Line'First + Key'Length .. Line'Last);
            Stop : Natural := Rest'First;
         begin
            while Stop <= Rest'Last and then Rest (Stop) /= ' ' loop
               Stop := Stop + 1;
            end loop;
            return Rest (Rest'First .. Stop - 1);
         end;
      end if;
      return "";
   end Function_Name;

   procedure Run_Functions is
      Page  : constant Line_Vectors.Vector := Read_Lines (Page_Name);
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Count  : Natural := 0;
   begin
      Ada.Directories.Start_Search
        (Search, "ada/src", "ricemath_arch_geom-*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         for Line of Read_Lines (Ada.Directories.Full_Name (Item)) loop
            declare
               Name : constant String := Function_Name (Line);
            begin
               if Name /= "" then
                  Count := Count + 1;
                  AUnit.Assertions.Assert
                    (Has_Section (Page, Name),
                     Page_Name & ": no section for " & Name);
               end if;
            end;
         end loop;
      end loop;
      Ada.Directories.End_Search (Search);
      AUnit.Assertions.Assert (Count >= 30, "too few functions found");
   end Run_Functions;

end Doc_Tests;
