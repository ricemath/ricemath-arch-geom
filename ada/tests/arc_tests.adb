with AUnit.Assertions;
with Fixture_Replay;
with Ricemath_Arch_Geom.Arc;

package body Arc_Tests is
   use Ricemath_Arch_Geom;
   use AUnit.Assertions;
   package A is new Ricemath_Arch_Geom.Arc (Real);
   package R is new Fixture_Replay (Real);

   Path : constant String :=
     "tests/fixtures/"
     & (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
   Eps  : constant Real := Real'Model_Epsilon;
   --  Model_Epsilon equals Rust EPSILON for the two IEEE instances.

   function Eval (Got : A.Segment_Result) return R.Evaluation is
      Result : R.Evaluation;
   begin
      if Got.Ok then
         Result.Output.Append (Got.Value.Radius);
         Result.Output.Append (Got.Value.Angle);
         Result.Output.Append (Got.Value.Chord);
         Result.Output.Append (Got.Value.Rise);
         Result.Output.Append (Got.Value.Arc_Length);
         Result.Output.Append (Got.Value.Area);
      else
         Result.Failure := Got.Failure;
      end if;
      return Result;
   end Eval;

   function Chord_Rise (C : R.Fixture_Case) return R.Evaluation
   is (Eval (A.Arc_From_Chord_Rise (R.Arg (C, 0), R.Arg (C, 1))));
   function Radius_Angle (C : R.Fixture_Case) return R.Evaluation
   is (Eval (A.Arc_From_Radius_Angle (R.Arg (C, 0), R.Arg (C, 1))));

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

   procedure Check_Invalid (X : A.Segment_Result; Name : String) is
   begin
      Assert (not X.Ok, "invalid input accepted: " & Name);
      Assert (X.Failure.Kind = Invalid_Input, "error kind: " & Name);
      Assert
        (Message (X.Failure)'Length > 15
         and then Message (X.Failure) (1 .. 14 + Name'Length)
                  = "invalid input " & Name,
         "error name: " & Name);
   end Check_Invalid;

   procedure Series_Agrees_At_One is
      D : constant Real := 1.0 - A.F.Sin (1.0);
   begin
      Assert (abs (A.Segment_Series (1.0) - D) <= 8.0 * Eps * D, "series");
   end Series_Agrees_At_One;

   procedure Round_Trip is
      type Pair is record
         Chord, Rise : Real;
      end record;
      type Pairs is array (Positive range <>) of Pair;
   begin
      --  Given chords and rises, when converted twice, then they return.
      for P of Pairs'([(4.0, 0.5), (4.0, 3.0), (3.6, 0.9)]) loop
         declare
            X : constant A.Segment_Result :=
              A.Arc_From_Chord_Rise (P.Chord, P.Rise);
            Y : constant A.Segment_Result :=
              A.Arc_From_Radius_Angle (X.Value.Radius, X.Value.Angle);
         begin
            Assert
              (abs (Y.Value.Chord - P.Chord) <= 64.0 * Eps * P.Chord,
               "chord round trip");
            Assert
              (abs (Y.Value.Rise - P.Rise) <= 64.0 * Eps * P.Rise,
               "rise round trip");
         end;
      end loop;
   end Round_Trip;

   procedure Semicircle is
      X    : constant A.Segment_Result := A.Arc_From_Chord_Rise (4.0, 2.0);
      Area : constant Real := A.F.Pi * X.Value.Radius * X.Value.Radius / 2.0;
   begin
      Assert
        (abs (X.Value.Angle - A.F.Pi) <= 8.0 * Eps * A.F.Pi, "half angle");
      Assert (abs (X.Value.Area - Area) <= 8.0 * Eps * Area, "half area");
   end Semicircle;

   procedure Inputs_Are_Checked is
   begin
      Check_Invalid (A.Arc_From_Chord_Rise (0.0, 1.0), "chord");
      Check_Invalid (A.Arc_From_Chord_Rise (0.0, A.F.Nan), "chord");
      Check_Invalid (A.Arc_From_Radius_Angle (0.0, A.F.Nan), "radius");
      Check_Invalid (A.Arc_From_Radius_Angle (1.0, A.F.Tau), "angle");
      Check_Invalid (A.Arc_From_Radius_Angle (1.0, A.F.Infinity), "angle");
      Check_Invalid (A.Arc_From_Chord_Rise (A.F.Infinity, 1.0), "chord");
      Check_Invalid (A.Arc_From_Radius_Angle (1.0, 6.3), "angle");
      Check_Invalid (A.Arc_From_Chord_Rise (1.0, A.F.Nan), "rise");
      Check_Invalid (A.Arc_From_Radius_Angle (-1.0, 1.0), "radius");
      Assert
        (Message (A.Arc_From_Radius_Angle (1.0, 0.0).Failure)
         = "invalid input angle: must be in (0, 2 pi)",
         "angle text");
      Assert
        (A.Arc_From_Chord_Rise (A.F.Max_Value, 1.0).Failure.Kind
         = Not_Finite,
         "overflow returns an error value");
   end Inputs_Are_Checked;

   procedure Run is
      Single : constant Boolean := Real'Machine_Mantissa = 24;
   begin
      --  Given arc fixtures, when replayed, then values and errors match.
      Check_Rows
        ("arc_from_chord_rise", Chord_Rise'Access, (if Single then 59 else 64),
         (if Single then 5 else 4));
      Check_Rows ("arc_from_radius_angle", Radius_Angle'Access, 58, 4);
      Series_Agrees_At_One;
      Round_Trip;
      Semicircle;
      Inputs_Are_Checked;
   end Run;
end Arc_Tests;
