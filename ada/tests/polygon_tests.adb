with Ada.Unchecked_Deallocation;
with AUnit.Assertions;
with Fixture_Replay;
with Ricemath_Arch_Geom.Polygon;

package body Polygon_Tests is
   use Ricemath_Arch_Geom;
   use AUnit.Assertions;
   package P is new Ricemath_Arch_Geom.Polygon (Real);
   package R is new Fixture_Replay (Real);
   use type P.Vertices;
   use type P.T.Polygon_Props;

   Path : constant String :=
     "tests/fixtures/"
     & (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
   Eps  : constant Real := Real'Model_Epsilon;
   --  Model_Epsilon equals Rust EPSILON for the two IEEE instances.

   function Points_Of
     (C : R.Fixture_Case; Start : Natural) return P.Vertices
   is
      Count  : constant Natural :=
        (Natural (C.Args.Length) - Start) / 2;
      Result : P.Vertices (1 .. Count);
   begin
      for I in 1 .. Count loop
         Result (I) :=
           (X => R.Arg (C, Start + 2 * (I - 1)),
            Y => R.Arg (C, Start + 2 * (I - 1) + 1));
      end loop;
      return Result;
   end Points_Of;

   type Owner is access P.Vertices;

   function Holes_Props (C : R.Fixture_Case) return R.Evaluation is
      procedure Free is new Ada.Unchecked_Deallocation (P.Vertices, Owner);
      type Owners is array (Positive range <>) of Owner;
      Storage : Owners (1 .. Natural (C.Ring_Lengths.Length) - 1);
      Holes : P.Ring_List (1 .. Natural (C.Ring_Lengths.Length) - 1);
      Start : Natural := Natural (C.Ring_Lengths.Element (0));
      Outer : constant P.Vertices := Points_Of (C, 0) (1 .. Start / 2);
      Result : R.Evaluation;
   begin
      for I in Holes'Range loop
         declare
            Count : constant Natural := Natural (C.Ring_Lengths.Element (I));
            Rest : constant P.Vertices := Points_Of (C, Start);
         begin
            Storage (I) := new P.Vertices'(Rest (1 .. Count / 2));
            Holes (I) := P.Ring_Access (Storage (I));
            Start := Start + Count;
         end;
      end loop;
      declare
         Got : constant P.Props_Result :=
           P.Polygon_With_Holes_Props (Outer, Holes);
      begin
         if Got.Ok then
            Result.Output :=
              [Got.Value.Area, Got.Value.Signed_Area, Got.Value.Perimeter,
               Got.Value.Cx, Got.Value.Cy];
         else
            Result.Failure := Got.Failure;
         end if;
      end;
      for H of Storage loop
         Free (H);
      end loop;
      return Result;
   end Holes_Props;

   function Props (C : R.Fixture_Case) return R.Evaluation is
      Got    : constant P.Props_Result := P.Polygon_Props (Points_Of (C, 0));
      Result : R.Evaluation;
   begin
      if Got.Ok then
         Result.Output.Append (Got.Value.Area);
         Result.Output.Append (Got.Value.Signed_Area);
         Result.Output.Append (Got.Value.Perimeter);
         Result.Output.Append (Got.Value.Cx);
         Result.Output.Append (Got.Value.Cy);
      else
         Result.Failure := Got.Failure;
      end if;
      return Result;
   end Props;

   function Volume (C : R.Fixture_Case) return R.Evaluation is
      Got    : constant P.T.Result :=
        P.Polygon_Volume_Under_Plane
          (Points_Of (C, 3), R.Arg (C, 0), R.Arg (C, 1), R.Arg (C, 2));
      Result : R.Evaluation;
   begin
      if Got.Ok then
         Result.Output.Append (Got.Value);
      else
         Result.Failure := Got.Failure;
      end if;
      return Result;
   end Volume;

   procedure Check_Rows
     (Name         : String;
      Compute      :
        not null access function (C : R.Fixture_Case) return R.Evaluation;
      Rows, Errors : Natural)
   is
      Rep : constant R.Report := R.Replay (Path, Name, Compute);
   begin
      Assert (Rep.Failures = 0, Name & ": a fixture row failed");
      Assert
        (Rep.Rows = Rows and then Rep.Error_Rows = Errors,
         Name & ": row counts");
   end Check_Rows;

   Ell : constant P.Vertices :=
     [(0.0, 0.0), (6.0, 0.0), (6.0, 2.0), (2.0, 2.0), (2.0, 5.0),
      (0.0, 5.0)];

   procedure Close (Got, Want : Real; What : String) is
      Size : constant Real := Real'Max (abs Got, abs Want);
   begin
      Assert (abs (Got - Want) <= 16.0 * Eps * Size, What);
   end Close;

   procedure Check_Failure (E : Error; Name, Reason : String) is
   begin
      Assert (E.Kind = Invalid_Input, "error kind: " & Name);
      Assert
        (Message (E) = "invalid input " & Name & ": " & Reason,
         "error text: " & Name & " " & Reason);
   end Check_Failure;

   procedure Shift_And_Reverse is
      Dx    : constant Real := 1_000_003.0;
      Dy    : constant Real := -2_000_009.0;
      Moved : P.Vertices := Ell;
      Rev   : P.Vertices (Ell'Range);
   begin
      for V of Moved loop
         V := (V.X + Dx, V.Y + Dy);
      end loop;
      for I in Ell'Range loop
         Rev (I) := Ell (Ell'Last + Ell'First - I);
      end loop;
      declare
         A : constant P.T.Polygon_Props := P.Polygon_Props (Ell).Value;
         B : constant P.T.Polygon_Props := P.Polygon_Props (Moved).Value;
         C : constant P.T.Polygon_Props := P.Polygon_Props (Rev).Value;
      begin
         Close (B.Area, A.Area, "shift area");
         Close (B.Signed_Area, A.Signed_Area, "shift signed area");
         Close (B.Perimeter, A.Perimeter, "shift perimeter");
         Close (B.Cx, A.Cx + Dx, "shift cx");
         Close (B.Cy, A.Cy + Dy, "shift cy");
         Assert (A.Signed_Area > 0.0, "counterclockwise is positive");
         Close (C.Signed_Area, -A.Signed_Area, "reverse signed area");
         Close (C.Area, A.Area, "reverse area");
         Close (C.Perimeter, A.Perimeter, "reverse perimeter");
         Close (C.Cx, A.Cx, "reverse cx");
         Close (C.Cy, A.Cy, "reverse cy");
         Close
           (P.Polygon_Volume_Under_Plane (Rev, 1.25, 0.25, -0.5).Value,
            P.Polygon_Volume_Under_Plane (Ell, 1.25, 0.25, -0.5).Value,
            "reverse volume");
      end;
   end Shift_And_Reverse;

   procedure Flat_Plane_And_Closed_Ring is
      A      : constant P.T.Polygon_Props := P.Polygon_Props (Ell).Value;
      Closed : constant P.Vertices := Ell & Ell (Ell'First);
      C      : constant P.T.Polygon_Props := P.Polygon_Props (Closed).Value;
   begin
      Close
        (P.Polygon_Volume_Under_Plane (Ell, 2.5, 0.0, 0.0).Value,
         A.Area * 2.5,
         "flat volume");
      Close
        (P.Polygon_Volume_Under_Plane (Ell, 1.5, -0.125, 0.25).Value,
         A.Area * (1.5 - 0.125 * A.Cx + 0.25 * A.Cy),
         "sloped volume");
      Close
        (P.Polygon_Volume_Under_Plane (Ell, -2.0, 0.0, 0.0).Value,
         A.Area * (-2.0), "negative volume");
      Close
        (P.Polygon_Volume_Under_Plane (Ell, 0.0, 0.0, 0.0).Value,
         0.0, "zero volume");
      Close (C.Area, A.Area, "closed area");
      Close (C.Signed_Area, A.Signed_Area, "closed signed area");
      Close (C.Cx, A.Cx, "closed cx");
      Close (C.Cy, A.Cy, "closed cy");
      Close (C.Perimeter, A.Perimeter, "closed perimeter");
   end Flat_Plane_And_Closed_Ring;

   procedure Scale_By_Three is
      Scaled : P.Vertices := Ell;
      A : constant P.T.Polygon_Props := P.Polygon_Props (Ell).Value;
   begin
      for V of Scaled loop
         V := (V.X * 3.0, V.Y * 3.0);
      end loop;
      declare
         B : constant P.T.Polygon_Props := P.Polygon_Props (Scaled).Value;
      begin
         Close (B.Area, A.Area * 9.0, "scale area");
         Close (B.Signed_Area, A.Signed_Area * 9.0, "scale signed area");
         Close (B.Perimeter, A.Perimeter * 3.0, "scale perimeter");
         Close (B.Cx, A.Cx * 3.0, "scale cx");
         Close (B.Cy, A.Cy * 3.0, "scale cy");
      end;
   end Scale_By_Three;

   procedure Inputs_Are_Checked is
      Square : constant P.Vertices :=
        [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
      Two    : constant P.Vertices := [(0.0, 0.0), (1.0, 1.0)];
      Nan_Pt : constant P.Vertices :=
        [(0.0, 0.0), (1.0, 0.0), (P.F.Nan, 1.0)];
      Line   : constant P.Vertices := [(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)];
      Few    : constant String := "needs at least 3 vertices";
      Huge   : constant Real := 2.0 ** (Real'Machine_Emax / 2 + 1);
   begin
      Check_Failure (P.Polygon_Props ([]).Failure, "vertices", Few);
      Check_Failure
        (P.Polygon_Props ([(0.0, 0.0)]).Failure, "vertices", Few);
      Check_Failure (P.Polygon_Props (Two).Failure, "vertices", Few);
      Check_Failure
        (P.Polygon_Props (Nan_Pt).Failure, "vertices", "must be finite");
      Check_Failure
        (P.Polygon_Props (Line).Failure, "vertices", "has zero area");
      Check_Failure
        (P.Polygon_Volume_Under_Plane (Square, P.F.Nan, 0.0, 0.0).Failure,
         "z0", "must be finite");
      Check_Failure
        (P.Polygon_Volume_Under_Plane (Two, P.F.Nan, 0.0, 0.0).Failure,
         "vertices", Few);
      Check_Failure
        (P.Polygon_Volume_Under_Plane (Square, 1.0, P.F.Infinity, 0.0).Failure,
         "gx", "must be finite");
      Check_Failure
        (P.Polygon_Volume_Under_Plane (Square, 1.0, 0.0, P.F.Nan).Failure,
         "gy", "must be finite");
      Assert
        (P.Polygon_Props
           ([(0.0, 0.0), (Huge, 0.0), (Huge, Huge), (0.0, Huge)]).Failure.Kind
         = Not_Finite,
         "overflow returns an error value");
   end Inputs_Are_Checked;

   Hole_Outer : aliased constant P.Vertices :=
     [(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)];
   Hole_Ring : aliased constant P.Vertices :=
     [(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)];
   Bad_Ring : aliased constant P.Vertices := [(0.0, 0.0), (1.0, 1.0)];

   function Shift (Ring : P.Vertices) return P.Vertices is
      Result : P.Vertices := Ring;
      Delta_X : constant Real :=
        (if Real'Machine_Mantissa = 24 then 1_000.0 else 3.0E9);
   begin
      for V of Result loop
         V := (V.X + Delta_X, V.Y - Delta_X);
      end loop;
      return Result;
   end Shift;

   Hole_Second : aliased constant P.Vertices :=
     [(6.0, 6.0), (8.0, 6.0), (6.0, 8.0)];
   Moved_Outer : constant P.Vertices := Shift (Hole_Outer);
   Moved_First : aliased constant P.Vertices := Shift (Hole_Ring);
   Moved_Second : aliased constant P.Vertices := Shift (Hole_Second);

   procedure Hole_Properties is
      A : constant P.T.Polygon_Props := P.Polygon_With_Holes_Props
        (Hole_Outer, [Hole_Ring'Access, Hole_Second'Access]).Value;
      B : constant P.T.Polygon_Props := P.Polygon_With_Holes_Props
        (Hole_Outer, [Hole_Second'Access, Hole_Ring'Access]).Value;
      C : constant P.T.Polygon_Props := P.Polygon_With_Holes_Props
        (Moved_Outer, [Moved_First'Access, Moved_Second'Access]).Value;
      Delta_X : constant Real := Moved_Outer (1).X - Hole_Outer (1).X;
   begin
      Close (A.Area, P.Polygon_Props (Hole_Outer).Value.Area
        - P.Polygon_Props (Hole_Ring).Value.Area
        - P.Polygon_Props (Hole_Second).Value.Area, "subtract hole areas");
      Close (B.Area, A.Area, "hole order area");
      Close (B.Perimeter, A.Perimeter, "hole order perimeter");
      Close (B.Cx, A.Cx, "hole order cx");
      Close (B.Cy, A.Cy, "hole order cy");
      Close (C.Area, A.Area, "shift holes area");
      Close (C.Perimeter, A.Perimeter, "shift holes perimeter");
      Close (C.Cx, A.Cx + Delta_X, "shift holes cx");
      Close (C.Cy, A.Cy - Delta_X, "shift holes cy");
   end Hole_Properties;

   procedure Holes is
      Outer : P.Vertices renames Hole_Outer;
      Two   : constant P.Vertices := [(0.0, 0.0), (1.0, 1.0)];
      Hole  : P.Vertices renames Hole_Ring;
      Bad   : P.Vertices renames Bad_Ring;
      None  : constant P.Ring_List (1 .. 0) := [];
      One   : constant P.Ring_List := [Hole'Access];
   begin
      --  Given a ring with no holes, when measured, then it equals the ring.
      Assert
        (P.Polygon_With_Holes_Props (Outer, None).Value
         = P.Polygon_Props (Outer).Value,
         "no holes");
      Close (P.Polygon_With_Holes_Props (Outer, One).Value.Area, 60.0, "net");
      Close
        (P.Polygon_With_Holes_Props (Outer, One).Value.Perimeter, 40.0,
         "perimeter");
      Check_Failure
        (P.Polygon_With_Holes_Props (Two, One).Failure,
         "outer", "needs at least 3 vertices");
      Check_Failure
        (P.Polygon_With_Holes_Props (Outer, [Bad'Access]).Failure,
         "holes", "needs at least 3 vertices");
      Check_Failure
        (P.Polygon_With_Holes_Props (Hole, [Outer'Access])
           .Failure,
         "holes", "net area must be greater than 0");
   end Holes;

   procedure Run is
      Single : constant Boolean := Real'Machine_Mantissa = 24;
   begin
      --  Given polygon fixtures, when replayed, then values and errors match.
      Check_Rows
        ("polygon_props", Props'Access, (if Single then 67 else 75),
         (if Single then 7 else 5));
      Check_Rows ("polygon_volume_under_plane", Volume'Access, 12, 5);
      declare
         Rep : constant R.Report := R.Replay
           ("tests/data/polygon_holes"
            & (if Single then "_f32.tsv" else ".tsv"),
            "polygon_with_holes_props", Holes_Props'Access);
      begin
         Assert
           (Rep.Rows = 32 and then Rep.Error_Rows = 7
            and then Rep.X_Rows = 25 and then Rep.Failures = 0,
            "polygon holes fixture replay");
      end;
      Shift_And_Reverse;
      Flat_Plane_And_Closed_Ring;
      Scale_By_Three;
      Inputs_Are_Checked;
      Holes;
      Hole_Properties;
   end Run;
end Polygon_Tests;
