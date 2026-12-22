with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Arch_Geom.Polygon;

--  Given exact references, when both native precisions run, then bounds hold.
procedure Polygon_Tools_Test is
   function Field
     (Text : String; N : Positive; Separator : Character := ASCII.HT)
      return String
   is
      First : Positive := Text'First;
      Last : Natural;
   begin
      for I in 1 .. N loop
         Last := Ada.Strings.Fixed.Index (Text, [Separator], First);
         if I = N then
            return Text (First .. (if Last = 0 then Text'Last else Last - 1));
         end if;
         if Last = 0 then
            return "";
         end if;
         First := Last + 1;
      end loop;
      return "";
   end Field;

   generic
      type Real is digits <>;
   procedure Check;

   procedure Check is
      package P is new Ricemath_Arch_Geom.Polygon (Real);
      use type P.Tool_Status;
      use type P.Triangle;
      use type Ricemath_Arch_Geom.Status_Kind;
      procedure Require (Condition : Boolean; Message : String) is
      begin
         if not Condition then
            raise Program_Error with Message;
         end if;
      end Require;
      function Points (Text : String) return P.Vertices is
         Count : Natural := 0;
      begin
         if Text'Length = 0 then
            return [];
         end if;
         Count := 1;
         for C of Text loop
            if C = ',' then
               Count := Count + 1;
            end if;
         end loop;
         declare
            Result : P.Vertices (1 .. Count / 2);
         begin
            for I in Result'Range loop
               Result (I) :=
                 (Real'Value (Field (Text, 2 * I - 1, ',')),
                  Real'Value (Field (Text, 2 * I, ',')));
            end loop;
            return Result;
         end;
      end Points;
      Output, A, B : P.Vertices (1 .. 32) := [others => (0.0, 0.0)];
      Tri : P.Triangles (1 .. 32) := [others => [others => 0]];
      Scratch : P.Indices (1 .. 32) := [others => 0];
      R : P.Tool_Result;
      Checked : Natural := 0;
   begin
      for K in 1 .. 3 loop
         declare
            Name : constant String :=
              (if K = 1 then "polygon_triangulate"
               elsif K = 2 then "polygon_clip_half_plane"
               else "polygon_clip_convex");
            File : Ada.Text_IO.File_Type;
         begin
            Ada.Text_IO.Open
              (File, Ada.Text_IO.In_File,
               "tests/data/polygon_tools/" & Name & ".tsv");
            while not Ada.Text_IO.End_Of_File (File) loop
               declare
                  Line : constant String := Ada.Text_IO.Get_Line (File);
               begin
                  if Line'Length > 8 and then Line (Line'First) /= '#'
                    and then Line (Line'First .. Line'First + 7) /= "function"
                  then
                     declare
                        Args : constant String := Field (Line, 4);
                        V : constant P.Vertices := Points (Field (Args, 1, ';'));
                        C : constant P.Vertices := Points (Field (Args, 2, ';'));
                        Values : array (Natural range 0 .. 64) of Real :=
                          [others => 0.0];
                        Index : constant Natural := Natural'Value (Field (Line, 5));
                        Oracle : constant Real := Real'Value (Field (Line, 7));
                        Coarse : constant Real := Real'Value (Field (Line, 10));
                        Bound : constant Real := Real'Value (Field (Line, 9))
                          * Real'Model_Epsilon * Real'Value (Field (Line, 8));
                     begin
                        if K = 1 then
                           P.Polygon_Triangulate (V, Tri, Scratch, R);
                           Require (R.Status = P.Success, Line);
                           for I in 1 .. R.Count loop
                              declare
                                 Q : constant P.Vertices :=
                                   [V (Tri (I) (1) + 1), V (Tri (I) (2) + 1),
                                    V (Tri (I) (3) + 1)];
                              begin
                                 Values (1) := Values (1) + P.Polygon_Props (Q).Value.Area;
                              end;
                           end loop;
                        else
                           if K = 2 then
                              P.Polygon_Clip_Half_Plane (V, C (1), C (2), Output, R);
                           else
                              P.Polygon_Clip_Convex (V, C, Output, A, B, R);
                           end if;
                           Require (R.Status = P.Success, Line);
                           for I in 1 .. R.Count loop
                              Values (2 * I - 1) := Output (I).X;
                              Values (2 * I) := Output (I).Y;
                           end loop;
                        end if;
                        Values (0) := Real (R.Count);
                        Require (abs (Values (Index) - Oracle) <= Bound, Line);
                        Require (abs (Values (Index) - Coarse)
                                 <= Bound + abs (Oracle - Coarse), Line);
                        Checked := Checked + 1;
                     end;
                  end if;
               end;
            end loop;
            Ada.Text_IO.Close (File);
         end;
      end loop;
      Require (Checked > 0, "no references");
      declare
         V : constant P.Vertices := [(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)];
      begin
         P.Polygon_Triangulate (V (1 .. 2), Tri, Scratch, R);
         Require (R.Status = P.Geometry_Error, "invalid triangulation");
         P.Polygon_Clip_Half_Plane (V, V (1), V (1), Output, R);
         Require (R.Status = P.Geometry_Error, "invalid line");
         P.Polygon_Clip_Convex (V, V (1 .. 2), Output, A, B, R);
         Require (R.Status = P.Geometry_Error, "invalid clip");
         P.Polygon_Triangulate (V, Tri (1 .. 0), Scratch, R);
         Require (R.Status = P.Buffer_Too_Small and R.Needed = 1, "short output");
         P.Polygon_Triangulate (V, Tri, Scratch, R);
         Require (R.Status = P.Success and R.Count = 1
                  and Tri (1) = [0, 1, 2], "triangle example");
         P.Polygon_Clip_Half_Plane (V, (3.0, 0.0), (3.0, 1.0), Output, R);
         Require (R.Status = P.Success and R.Count = 3, "line example");
         P.Polygon_Clip_Convex (V, V, Output, A, B, R);
         Require (R.Status = P.Success and R.Count = 3, "convex example");
      end;
      declare
         V : constant P.Vertices :=
           [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
         U : constant P.Vertices :=
           [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (3.0, 4.0),
            (3.0, 1.0), (1.0, 1.0), (1.0, 4.0), (0.0, 4.0)];
         Huge : constant P.Vertices :=
           [(0.0, 0.0), (Real'Last, 0.0), (0.0, Real'Last)];
      begin
         P.Polygon_Clip_Half_Plane
           (U, (-1.0, 2.0), (5.0, 2.0), Output, R);
         Require (R.Status = P.Disconnected, "split cut");
         P.Polygon_Triangulate (V, Tri, Scratch (1 .. 0), R);
         Require (R.Status = P.Buffer_Too_Small and R.Needed = 4,
                  "short scratch");
         P.Polygon_Triangulate (Huge, Tri, Scratch, R);
         Require (R.Status = P.Geometry_Error
                  and R.Failure.Kind = Ricemath_Arch_Geom.Not_Finite,
                  "arithmetic overflow is a value");
         Output (1) := (99.0, 99.0);
         P.Polygon_Clip_Convex (V, V, Output (1 .. 1), A, B, R);
         Require (R.Status = P.Buffer_Too_Small and R.Needed = 4
                  and Output (1).X = 99.0, "output unchanged");
      end;
      Ada.Text_IO.Put_Line ("polygon tools references and errors passed");
   end Check;
   procedure Single is new Check (Float);
   procedure Double is new Check (Long_Float);
begin
   Single;
   Double;
end Polygon_Tools_Test;
