with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Replay;
with Ricemath_Arch_Geom.Ramp;
with Ricemath_Arch_Geom.Roof;
with Ricemath_Arch_Geom.Pitch;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package body Ramp_Tests is
   use Ricemath_Arch_Geom;
   package A is new Ricemath_Arch_Geom.Ramp (Real);
   package H is new Ricemath_Arch_Geom.Roof (Real);
   package R is new Fixture_Replay (Real);
   Eps : constant Real := Real'Model_Epsilon;
   Single : constant Boolean := Real'Machine_Mantissa = 24;
   Path : constant String := "tests/fixtures/" &
     (if Single then "cases_f32.tsv" else "cases.tsv");
   Data : constant String := "tests/data/curved_ramp" &
     (if Single then "_f32.tsv" else ".tsv");
   procedure Rows
     (File, Name : String;
      Compute : not null access function (C : R.Fixture_Case) return R.Evaluation;
      Count, Errors : Natural) is
      Rep : constant R.Report := R.Replay (File, Name, Compute);
   begin
      Assert (Rep.Failures = 0, Name & ": fixture failure");
      Assert (Rep.Rows = Count and then Rep.Error_Rows = Errors, Name & ": counts");
   end Rows;
   procedure Bad (E : Error; Name : String) is
   begin
      Assert (E.Kind = Invalid_Input, "invalid kind: " & Name);
      Assert (E.Name_Text (1 .. E.Name_Last) = Name, "invalid name: " & Name);
   end Bad;
   function Layout (C : R.Fixture_Case) return R.Evaluation is
      X : constant A.Layout_Result := A.Ramp_Layout
        (R.Arg (C, 0), R.Arg (C, 1), R.Arg (C, 2), R.Arg (C, 3));
   begin
      if not X.Ok then return (Failure => X.Failure, others => <>); end if;
      return (Output => [Real (X.Value.Runs), X.Value.Run_Rise,
        X.Value.Run_Length, X.Value.Slope_Length, X.Value.Total_Length,
        X.Value.Angle], others => <>);
   end Layout;
   function Check (C : R.Fixture_Case) return R.Evaluation is
      X : constant A.Check_Result := A.Ramp_Check
        (R.Arg (C, 0), R.Arg (C, 1), R.Arg (C, 2), R.Arg (C, 3));
   begin
      if not X.Ok then return (Failure => X.Failure, others => <>); end if;
      return (Output => [Real (Boolean'Pos (X.Value.Slope_Ok)),
        Real (Boolean'Pos (X.Value.Rise_Ok)),
        Real (Boolean'Pos (A.All_Ok (X.Value)))], others => <>);
   end Check;
   function Curved (C : R.Fixture_Case) return R.Evaluation is
      X : constant A.Curved_Result := A.Curved_Ramp_Slopes
        (R.Arg (C, 0), R.Arg (C, 1), R.Arg (C, 2), R.Arg (C, 3));
   begin
      if not X.Ok then return (Failure => X.Failure, others => <>); end if;
      return (Output => [X.Value.Inner, X.Value.Centre, X.Value.Outer,
        X.Value.Centre_Length], others => <>);
   end Curved;
   function Scalar (C : R.Fixture_Case) return R.Evaluation is
      X : constant A.T.Result :=
        (if C.Function_Name = "resultant_slope" then A.Resultant_Slope (R.Arg (C, 0), R.Arg (C, 1))
         else A.T.Success (0.0));
      Y : constant H.T.Result :=
        (if C.Function_Name = "roof_surface_area" then H.Roof_Surface_Area (R.Arg (C, 0), R.Arg (C, 1))
         elsif C.Function_Name = "gable_end_area" then H.Gable_End_Area (R.Arg (C, 0), R.Arg (C, 1))
         else H.T.Success (0.0));
   begin
      if not X.Ok then return (Failure => X.Failure, others => <>); end if;
      if not Y.Ok then return (Failure => Y.Failure, others => <>); end if;
      return (Output => [X.Value + Y.Value], others => <>);
   end Scalar;
   procedure Layout_Properties is
      type Quad is array (1 .. 4) of Real;
      type Quads is array (Positive range <>) of Quad;
   begin
      for P of Quads'([[3.0, 0.75, 3.0, 0.0], [4.0, 0.5, 2.0, 1.0],
        [2.25, 0.07, 0.4, 1.2], [5.0, 0.2, 1.5, 0.0],
        [1.0E-6, 0.1, 1.0, 0.0], [9.0, 0.25, 2.0, 3.0],
        [7.5, 0.4, 2.0, 1.5]]) loop
         declare
            X : constant A.Layout_Result := A.Ramp_Layout (P (1), P (2), P (3), P (4));
            V : constant A.Layout := X.Value;
         begin
            Assert (abs (Real (V.Runs) * V.Run_Rise - P (1)) <= 4.0 * Eps * P (1), "rise");
            Assert (abs (V.Slope_Length ** 2 - (V.Run_Length ** 2 + V.Run_Rise ** 2))
              <= 8.0 * Eps * V.Slope_Length ** 2, "hypotenuse");
         end;
      end loop;
      for P of Quads'([[3.0, 0.75, 3.0, 0.0], [4.0, 0.5, 4.0, 0.0],
        [8.0, 0.25, 2.0, 0.0], [1.0, 0.5, 1.0, 0.0],
        [16.0, 0.5, 4.0, 0.0], [2.0, 0.125, 2.0, 0.0]]) loop
         Assert (abs (A.Ramp_Layout (P (1), P (2), P (3), 0.0).Value.Total_Length
           - P (1) / P (2)) <= 8.0 * Eps, "no landing");
      end loop;
      Bad (A.Ramp_Layout (1.0, 0.1, 1.0, -1.0).Failure, "landing");
      Bad (A.Ramp_Layout (1.0, 0.0, 1.0, 0.0).Failure, "max_slope");
      Bad (A.Ramp_Layout (33_554_432.0, 0.1, 1.0, 0.0).Failure, "max_run_rise");
      Assert (A.Ramp_Layout (16_777_216.0, 1.0, 1.0, 0.0).Value.Runs
        = 16_777_216, "count boundary");
      if not Single then
         Bad (A.Ramp_Layout (16_777_217.0, 0.1, 1.0, 0.0).Failure, "max_run_rise");
      end if;
      if Single then
         Assert (A.Ramp_Layout (1.0E30, 1.0E-10, 1.0E30, 0.0).Failure.Kind
           = Not_Finite, "overflow");
      end if;
   end Layout_Properties;
   procedure Check_Properties is
      type Row is record
         Rise, Run, Slope, Limit : Real;
         Slope_Ok, Rise_Ok : Boolean;
      end record;
      type Table is array (Positive range <>) of Row;
   begin
      for P of Table'([(0.4, 5.0, 0.1, 0.5, True, True),
        (0.5, 4.0, 0.1, 0.5, False, True), (0.4, 5.0, 0.1, 0.3, True, False),
        (3.0, 4.0, 0.75, 3.0, True, True), (3.0, 4.0, 0.75, 2.9, True, False),
        (1.0, 1.0, 0.5, 1.0, False, True)]) loop
         declare
            X : constant A.Check_Result := A.Ramp_Check (P.Rise, P.Run, P.Slope, P.Limit);
         begin
            Assert (X.Value.Slope_Ok = P.Slope_Ok and then X.Value.Rise_Ok = P.Rise_Ok
              and then A.All_Ok (X.Value) = (P.Slope_Ok and P.Rise_Ok), "flags");
         end;
      end loop;
      Bad (A.Ramp_Check (0.0, 1.0, 0.1, 1.0).Failure, "rise");
      Bad (A.Ramp_Check (1.0, A.F.Infinity, 0.1, 1.0).Failure, "run");
      Bad (A.Ramp_Check (1.0, 1.0, -0.1, 1.0).Failure, "max_slope");
      Bad (A.Ramp_Check (1.0, 1.0, 0.1, A.F.Nan).Failure, "max_run_rise");
   end Check_Properties;
   procedure Curved_Properties is
      type Quad is array (1 .. 4) of Real;
      type Quads is array (Positive range <>) of Quad;
   begin
      for P of Quads'([[3.0, 1.2, 5.0, 2.0], [1.0, 0.5, 2.0, 0.5],
        [8.0, 3.0, 10.0, 6.0]]) loop
         declare
            X : constant A.Curved_Result := A.Curved_Ramp_Slopes (P (1), P (2), P (3), P (4));
         begin
            Assert (X.Value.Inner > X.Value.Centre and then X.Value.Centre > X.Value.Outer, "radii");
            Assert (abs (X.Value.Centre - (P (1) / P (2)) / P (3))
              <= 8.0 * Eps * X.Value.Centre, "centre slope");
         end;
      end loop;
      Assert (A.Resultant_Slope (-2.0, 0.0).Value = 2.0, "signed slope");
      Assert (A.Resultant_Slope (3.0, 4.0).Value = A.Resultant_Slope (4.0, 3.0).Value
        and then A.Resultant_Slope (3.0, 4.0).Value >= 4.0, "symmetric resultant");
      Bad (A.Curved_Ramp_Slopes (A.F.Nan, 1.0, 1.0, 1.0).Failure, "rise");
      Bad (A.Curved_Ramp_Slopes (1.0, 0.0, 1.0, 1.0).Failure, "turn");
      Bad (A.Curved_Ramp_Slopes (1.0, 1.0, 0.0, 1.0).Failure, "centre_radius");
      Bad (A.Curved_Ramp_Slopes (1.0, 1.0, 1.0, 0.0).Failure, "width");
      Bad (A.Curved_Ramp_Slopes (1.0, 1.0, 1.0, 2.0).Failure, "width");
      Bad (A.Resultant_Slope (1.0, A.F.Nan).Failure, "cross");
      Assert (A.Resultant_Slope (Real'Last, Real'Last).Failure.Kind = Not_Finite, "resultant overflow");
      Assert (Message (A.Curved_Ramp_Slopes (1.0, 1.0, 1.0, 2.0).Failure)
        = "invalid input width: must be less than twice centre_radius", "width text");
      Assert (Message (A.Ramp_Layout (33_554_432.0, 1.0, 1.0, 0.0).Failure)
        = "invalid input max_run_rise: gives more than 16 777 216 runs", "count text");
      Assert (Message (A.Resultant_Slope (A.F.Infinity, 0.0).Failure)
        = "invalid input running: must be finite", "resultant text");
   end Curved_Properties;
   function Eval (X : H.Hip_Result) return R.Evaluation is
   begin
      if not X.Ok then return (Failure => X.Failure, others => <>); end if;
      return (Output => [X.Value.Plan_Length, X.Value.Length, X.Value.Pitch,
        X.Value.Plan_Angle, X.Value.Dihedral], others => <>);
   end Eval;
   function Hip (C : R.Fixture_Case) return R.Evaluation
   is (Eval (H.Hip_Valley (R.Arg (C, 0), R.Arg (C, 1), R.Arg (C, 2))));
   function Corner (C : R.Fixture_Case) return R.Evaluation
   is (Eval (H.Hip_Valley_At_Corner (R.Arg (C, 0), R.Arg (C, 1), R.Arg (C, 2), R.Arg (C, 3))));
   procedure Roof_Properties is
      type Triple is array (1 .. 3) of Real;
      type Triples is array (Positive range <>) of Triple;
      package P is new Ricemath_Arch_Geom.Pitch (Real);
   begin
      for V of Triples'([[1.0, 1.0, 0.0], [1.0, 0.5, 0.0], [1.0, 2.0, 0.0],
        [1.0, 0.75, 0.0], [3.0, 1.0, 0.0]]) loop
         declare
            H : constant H.Hip_Result := H.Hip_Valley (V (1), V (2), V (2));
         begin
            Assert (abs (H.Value.Plan_Angle - H.F.Pi / 4.0) <= 8.0 * Eps, "bisector");
            Assert (abs (H.Value.Length - V (1) * H.F.Sqrt (2.0 + V (2) ** 2) / V (2))
              <= 8.0 * Eps, "equal pitch length");
         end;
      end loop;
      for V of Triples'([[1.0, 0.5, 0.75], [2.4, 0.5, 1.0],
        [1.0, 1.0 / 3.0, 1.5], [1.75, 0.5, 0.8]]) loop
         declare
            X : constant H.Hip_Result := H.Hip_Valley (V (1), V (2), V (3));
            Y : constant H.Hip_Result := H.Hip_Valley (V (1), V (3), V (2));
         begin
            Assert (abs (Y.Value.Plan_Angle - (H.F.Half_Pi - X.Value.Plan_Angle)) <= 8.0 * Eps
              and then abs (X.Value.Plan_Length - Y.Value.Plan_Length) <= 8.0 * Eps
              and then abs (X.Value.Length - Y.Value.Length) <= 8.0 * Eps, "mirror");
         end;
      end loop;
      for V of Triples'([[120.0, 0.5, 0.0], [55.5, 0.0, 0.0], [1.0, 1.0E-8, 0.0],
        [88.0, 1.25, 0.0], [4.0, 1.0, 0.0]]) loop
         Assert (H.Roof_Surface_Area (V (1), V (2)).Value
           = V (1) * P.Slope_Factor (V (2)).Value, "slope factor");
      end loop;
      Bad (H.Hip_Valley (0.0, 1.0, 1.0).Failure, "rise");
      Bad (H.Hip_Valley (1.0, 1.0, H.F.Nan).Failure, "pitch_b");
      Bad (H.Gable_End_Area (0.0, 1.0).Failure, "span");
   end Roof_Properties;
   procedure Corners is
      type Reals is array (Positive range <>) of Real;
   begin
      for C of Reals'([0.001, 0.5, 1.0, 2.0, 2.8, H.F.Pi - 0.001]) loop
         declare
            X : constant H.Hip_Result := H.Hip_Valley_At_Corner (2.0, 1.0, 1.0, C);
            Y : constant H.Hip_Result := H.Hip_Valley_At_Corner (2.0, 0.5, 1.0, C);
            Z : constant H.Hip_Result := H.Hip_Valley_At_Corner (2.0, 1.0, 0.5, C);
            Tol : constant Real := 64.0 * Eps / abs H.F.Sin (C);
         begin
            Assert (abs (X.Value.Plan_Angle - C / 2.0) <= Tol, "corner bisector");
            Assert (abs (Y.Value.Plan_Angle + Z.Value.Plan_Angle - C) <= Tol, "corner mirror");
         end;
      end loop;
      declare
         X : constant R.Evaluation := Eval (H.Hip_Valley (2.0, 0.5, 1.0));
         Y : constant R.Evaluation := Eval (H.Hip_Valley_At_Corner (2.0, 0.5, 1.0, H.F.Half_Pi));
      begin
         for I in 0 .. 4 loop
            Assert (abs (X.Output (I) - Y.Output (I)) <= 16.0 * Eps * abs X.Output (I), "right corner");
         end loop;
      end;
      for C of Reals'([H.F.Nan, H.F.Infinity, -1.0, 0.0, H.F.Pi]) loop
         Bad (H.Hip_Valley_At_Corner (1.0, 1.0, 1.0, C).Failure, "corner");
      end loop;
      for V of Reals'([H.F.Nan, H.F.Infinity, -1.0, 0.0]) loop
         Bad (H.Hip_Valley_At_Corner (V, V, V, H.F.Nan).Failure, "rise");
         Bad (H.Hip_Valley_At_Corner (1.0, V, V, H.F.Nan).Failure, "pitch_a");
         Bad (H.Hip_Valley_At_Corner (1.0, 1.0, V, H.F.Nan).Failure, "pitch_b");
      end loop;
   end Corners;
   procedure Run is
   begin
      --  Given all ramp fixtures, when replayed, then values and errors match.
      Rows (Path, "ramp_layout", Layout'Access, (if Single then 54 else 59), (if Single then 6 else 5));
      Rows (Path, "ramp_check", Check'Access, 22, 4);
      Rows (Data, "curved_ramp_slopes", Curved'Access, 25, 5);
      Rows (Data, "resultant_slope", Scalar'Access, 3, 0);
      Layout_Properties;
      Check_Properties;
      Curved_Properties;
      Rows (Path, "hip_valley", Hip'Access, (if Single then 40 else 44), (if Single then 5 else 4));
      Rows (Path, "roof_surface_area", Scalar'Access, 8, (if Single then 4 else 3));
      Rows (Path, "gable_end_area", Scalar'Access, 8, (if Single then 4 else 3));
      Rows ("tests/data/roof_corner" & (if Single then "_f32.tsv" else ".tsv"),
        "hip_valley_at_corner", Corner'Access, 46, 6);
      Roof_Properties;
      Corners;
   end Run;
end Ramp_Tests;
