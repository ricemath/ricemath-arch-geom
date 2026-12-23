with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Arch_Geom.Polygon;
with Ricemath_Arch_Geom.Polygon_Tools;

package body Polygon_Tools_Tests is
   use Ricemath_Arch_Geom;
   use AUnit.Assertions;
   package P is new Ricemath_Arch_Geom.Polygon (Real);
   package W is new Ricemath_Arch_Geom.Polygon_Tools (Real, P);
   use type W.Failure_Kind;

   Eps : constant Real := Real'Model_Epsilon;
   --  Model_Epsilon equals Rust EPSILON for the two IEEE instances.

   Dir : constant String := "tests/data/polygon_tools/";

   type Numbers is array (Positive range <>) of Long_Float;
   Max_Numbers : constant := 64;
   type Ring_Numbers is record
      Count  : Natural := 0;
      Values : Numbers (1 .. Max_Numbers) := [others => 0.0];
   end record;
   type Ring_Array is array (1 .. 2) of Ring_Numbers;

   function Parse_Ring (Text : String) return Ring_Numbers is
      Result : Ring_Numbers;
      First  : Positive := Text'First;
   begin
      if Text'Length = 0 then
         return Result;
      end if;
      for I in Text'First .. Text'Last + 1 loop
         if I = Text'Last + 1 or else Text (I) = ',' then
            Result.Count := Result.Count + 1;
            Result.Values (Result.Count) :=
              Long_Float'Value (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Parse_Ring;

   function To_Vertices (R : Ring_Numbers) return P.Vertices is
      Result : P.Vertices (1 .. R.Count / 2);
   begin
      for I in Result'Range loop
         Result (I) :=
           (X => Real (R.Values (2 * I - 1)), Y => Real (R.Values (2 * I)));
      end loop;
      return Result;
   end To_Vertices;

   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = N then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = N then Line (First .. Line'Last) else "");
   end Field;

   function Square return P.Vertices
   is ([(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]);

   function Flat (V : P.Vertices) return Numbers is
      Result : Numbers (1 .. 2 * V'Length);
   begin
      for I in V'Range loop
         Result (2 * (I - V'First) + 1) := Long_Float (V (I).X);
         Result (2 * (I - V'First) + 2) := Long_Float (V (I).Y);
      end loop;
      return Result;
   end Flat;

   function Values_Of (Count : Natural; Ring : P.Vertices) return Numbers
   is ([1 => Long_Float (Count)] & Flat (Ring));

   function Evaluate (Name, Args : String) return Numbers is
      Semi   : constant Natural := Ada.Strings.Fixed.Index (Args, ";");
      Rings  : Ring_Array;
      Second : constant String := Args (Semi + 1 .. Args'Last);
   begin
      Rings (1) := Parse_Ring (Args (Args'First .. Semi - 1));
      Rings (2) := Parse_Ring (Second);
      declare
         V : constant P.Vertices := To_Vertices (Rings (1));
      begin
         if Name = "polygon_triangulate" then
            declare
               T     : constant W.Triangle_Result :=
                 W.Polygon_Triangulate (V);
               Total : Real := 0.0;
            begin
               Assert (T.Kind = W.None, Name & ": unexpected failure");
               for Item of T.Items loop
                  Total :=
                    Total
                    + P.Polygon_Props
                        ([V (Item (1)), V (Item (2)), V (Item (3))])
                        .Value
                        .Area;
               end loop;
               return [Long_Float (T.Count), Long_Float (Total)];
            end;
         end if;
         declare
            R : constant W.Ring_Result :=
              (if Name = "polygon_clip_half_plane"
               then
                 W.Polygon_Clip_Half_Plane
                   (V,
                    (Real (Rings (2).Values (1)), Real (Rings (2).Values (2))),
                    (Real (Rings (2).Values (3)), Real (Rings (2).Values (4))))
               elsif Name = "polygon_clip_convex"
               then W.Polygon_Clip_Convex (V, To_Vertices (Rings (2)))
               else
                 W.Polygon_Offset
                   (V,
                    Real (Rings (2).Values (1)),
                    Real (Rings (2).Values (2))));
         begin
            Assert (R.Kind = W.None, Name & ": unexpected failure");
            return Values_Of (R.Count, R.Ring);
         end;
      end;
   end Evaluate;

   procedure Replay (Name : String; Minimum : Positive) is
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Dir & Name & ".tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then Field (Line, 1) = Name
            then
               declare
                  Got    : constant Numbers :=
                    Evaluate (Name, Field (Line, 4));
                  Index  : constant Positive :=
                    Positive'Value (Field (Line, 5)) + 1;
                  Oracle : constant Long_Float :=
                    Long_Float'Value (Field (Line, 7));
                  Scale  : constant Long_Float :=
                    Long_Float'Value (Field (Line, 8));
                  K      : constant Long_Float :=
                    Long_Float'Value (Field (Line, 9));
                  Coarse : constant Long_Float :=
                    Long_Float'Value (Field (Line, 10));
                  Bound  : constant Long_Float :=
                    K * Long_Float (Eps) * Scale;
               begin
                  Assert (abs (Got (Index) - Oracle) <= Bound,
                          Name & ": oracle row " & Line);
                  Assert
                    (abs (Got (Index) - Coarse)
                     <= Bound + abs (Oracle - Coarse),
                     Name & ": numpy row " & Line);
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= Minimum, Name & ": row count");
   end Replay;

   function Invalid_Named (E : Error; Name : String) return Boolean
   is (E.Kind = Invalid_Input
       and then E.Name_Text (1 .. E.Name_Last) = Name);

   procedure Check_Errors is
      V    : constant P.Vertices := Square;
      Line : constant P.Vertex := (2.0, 2.0);
      Bent : constant P.Vertices :=
        [(0.0, 0.0), (4.0, 0.0), (1.0, 1.0), (0.0, 4.0)];
      Line_Same : constant W.Ring_Result :=
        W.Polygon_Clip_Half_Plane (V, Line, Line);
      Clip_Bad  : constant W.Ring_Result := W.Polygon_Clip_Convex (V, Bent);
      Limit_Bad : constant W.Ring_Result := W.Polygon_Offset (V, 1.0, 0.5);
      Gone      : constant W.Ring_Result := W.Polygon_Offset (V, -2.0, 2.0);
      Collinear : constant W.Triangle_Result :=
        W.Polygon_Triangulate
          ([(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.0, 2.0)]);
      Touch     : constant W.Ring_Result :=
        W.Polygon_Clip_Half_Plane (V, (0.0, 0.0), (0.0, 1.0));
   begin
      Assert
        (Line_Same.Kind = W.Geometry
         and then Invalid_Named (Line_Same.Failure, "line_end"),
         "clip half plane: equal line points");
      Assert
        (Clip_Bad.Kind = W.Geometry
         and then Invalid_Named (Clip_Bad.Failure, "clip"),
         "clip convex: clip not convex");
      Assert
        (Limit_Bad.Kind = W.Geometry
         and then Invalid_Named (Limit_Bad.Failure, "miter_limit"),
         "offset: limit below 1");
      Assert (Gone.Kind = W.Vanished, "offset: square shrunk by 2 vanishes");
      Assert
        (Collinear.Kind = W.Geometry
         and then Invalid_Named (Collinear.Failure, "vertices"),
         "triangulate: collinear vertices");
      Assert (Touch.Kind = W.None and then Touch.Count = 0,
              "clip half plane: boundary contact is empty");
   end Check_Errors;

   procedure Run is
   begin
      Replay ("polygon_clip_half_plane", 10);
      Replay ("polygon_clip_convex", 10);
      Replay ("polygon_offset", 50);
      Replay ("polygon_triangulate", 4);
      Check_Errors;
   end Run;

end Polygon_Tools_Tests;
