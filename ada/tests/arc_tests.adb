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

   function Component (X : A.Segment; K : Positive) return Real
   is (case K is
         when 1 => X.Radius,
         when 2 => X.Angle,
         when 3 => X.Chord,
         when 4 => X.Rise,
         when 5 => X.Arc_Length,
         when others => X.Area);

   function Output_Of (M : A.Measured_Segment; K : Positive) return A.U.Output
   is (case K is
         when 1 => M.Radius,
         when 2 => M.Angle,
         when 3 => M.Chord,
         when 4 => M.Rise,
         when 5 => M.Arc_Length,
         when others => M.Area);

   procedure Measured_Forms is
      use A.U;
      Single : constant Boolean := Real'Machine_Mantissa = 24;
      H      : constant Real := (if Single then 1.0E-2 else 1.0E-5);
      Tol    : constant Real := (if Single then 3.0E-3 else 1.0E-6);

      procedure Check
        (Name       : String;
         Plain      : not null access function (X, Y : Real) return A.Segment_Result;
         Call       : not null access function (X, Y : A.U.Measured) return A.Measured_Segment;
         X0, Y0     : Real)
      is
         Sx : constant Real := 0.01 * X0;
         Sy : constant Real := 0.02 * Y0;
         M  : constant A.Measured_Segment :=
           Call ((X0, Sx), (Y0, Sy));
         P  : constant A.Segment_Result := Plain (X0, Y0);
         Hi : constant A.Segment_Result := Plain (X0 * (1.0 + H), Y0);
         Lo : constant A.Segment_Result := Plain (X0 * (1.0 - H), Y0);
         Hj : constant A.Segment_Result := Plain (X0, Y0 * (1.0 + H));
         Lj : constant A.Segment_Result := Plain (X0, Y0 * (1.0 - H));
      begin
         --  Given a measured call, when it runs, then each value has the bits
         --  of the plain result and the gradient agrees with differences.
         Assert (M.Ok and then P.Ok, Name & ": measured call failed");
         for K in 1 .. 6 loop
            declare
               O  : constant Output := Output_Of (M, K);
               Gx : constant Real :=
                 (Component (Hi.Value, K) - Component (Lo.Value, K))
                 / (2.0 * H * X0);
               Gy : constant Real :=
                 (Component (Hj.Value, K) - Component (Lj.Value, K))
                 / (2.0 * H * Y0);
               G  : constant Real_Array := Gradient (O);
            begin
               Assert (Value (O) = Component (P.Value, K), Name & ": bits");
               Assert
                 (abs (G (1) - Gx) <= Tol * Real'Max (1.0, abs Gx),
                  Name & ": gradient of the first input");
               Assert
                 (abs (G (2) - Gy) <= Tol * Real'Max (1.0, abs Gy),
                  Name & ": gradient of the second input");
               Assert
                 (abs (Std_Dev (O) - A.F.Sqrt (G (1) ** 2 * Sx ** 2 + G (2) ** 2 * Sy ** 2))
                  <= Tol * Real'Max (Std_Dev (O), 1.0E-30),
                  Name & ": standard deviation");
            end;
         end loop;
      end Check;

      procedure Correlated is
         C  : Matrix (1 .. 2, 1 .. 2) := Identity (2);
         I  : constant A.Measured_Segment :=
           A.Arc_From_Radius_Angle ((2.0, 0.1), (1.0, 0.1));
         D  : A.Measured_Segment;
      begin
         --  Given a correlation of 0.5, when the call runs, then the
         --  variance has the cross term.
         C (1, 2) := 0.5;
         C (2, 1) := 0.5;
         D := A.Arc_From_Radius_Angle ((2.0, 0.1), (1.0, 0.1), C);
         declare
            G : constant Real_Array := Gradient (D.Chord);
            V : constant Real :=
              G (1) ** 2 * 0.01 + G (2) ** 2 * 0.01 + 2.0 * 0.5 * G (1) * G (2) * 0.01;
         begin
            Assert (abs (Std_Dev (D.Chord) ** 2 - V) <= Tol * V, "correlated variance");
            Assert (Std_Dev (D.Chord) /= Std_Dev (I.Chord), "correlation changes the result");
         end;
      end Correlated;

      function P_CR (X, Y : Real) return A.Segment_Result
      is (A.Arc_From_Chord_Rise (X, Y));
      function M_CR (X, Y : A.U.Measured) return A.Measured_Segment
      is (A.Arc_From_Chord_Rise (X, Y));
      function P_RA (X, Y : Real) return A.Segment_Result
      is (A.Arc_From_Radius_Angle (X, Y));
      function M_RA (X, Y : A.U.Measured) return A.Measured_Segment
      is (A.Arc_From_Radius_Angle (X, Y));
   begin
      Check ("chord_rise", P_CR'Access, M_CR'Access, 4.0, 1.0);
      Check ("radius_angle", P_RA'Access, M_RA'Access, 2.0, 1.0);
      Correlated;
      --  Given a bad input, when the measured call runs, then the plain error returns.
      Assert (not A.Arc_From_Radius_Angle ((1.0, 0.1), (7.0, 0.1)).Ok, "angle error");
      Assert (not A.Arc_From_Chord_Rise ((0.0, 0.1), (1.0, 0.1)).Ok, "chord error");
   end Measured_Forms;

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
      Measured_Forms;
   end Run;
end Arc_Tests;
