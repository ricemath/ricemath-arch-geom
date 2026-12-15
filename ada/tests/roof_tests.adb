with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Replay;
with Ricemath_Arch_Geom.Roof;
with Ricemath_Arch_Geom.Pitch;
package body Roof_Tests is
   use Ricemath_Arch_Geom;
   package A is new Ricemath_Arch_Geom.Roof (Real);
   package R is new Fixture_Replay (Real);
   Eps : constant Real := Real'Model_Epsilon;
   Single : constant Boolean := Real'Machine_Mantissa = 24;
   Path : constant String := "tests/fixtures/" &
     (if Single then "cases_f32.tsv" else "cases.tsv");
   Data : constant String := "tests/data/roof_corner" &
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
   function Eval (X : A.Hip_Result) return R.Evaluation is
   begin
      if not X.Ok then return (Failure => X.Failure, others => <>); end if;
      return (Output => [X.Value.Plan_Length, X.Value.Length, X.Value.Pitch,
        X.Value.Plan_Angle, X.Value.Dihedral], others => <>);
   end Eval;
   function Hip (C : R.Fixture_Case) return R.Evaluation
   is (Eval (A.Hip_Valley (R.Arg (C, 0), R.Arg (C, 1), R.Arg (C, 2))));
   function Corner (C : R.Fixture_Case) return R.Evaluation
   is (Eval (A.Hip_Valley_At_Corner (R.Arg (C, 0), R.Arg (C, 1), R.Arg (C, 2), R.Arg (C, 3))));
   function Area (C : R.Fixture_Case) return R.Evaluation is
      X : constant A.T.Result := A.Roof_Surface_Area (R.Arg (C, 0), R.Arg (C, 1));
   begin
      if not X.Ok then return (Failure => X.Failure, others => <>); end if;
      return (Output => [X.Value], others => <>);
   end Area;
   function Gable (C : R.Fixture_Case) return R.Evaluation is
      X : constant A.T.Result := A.Gable_End_Area (R.Arg (C, 0), R.Arg (C, 1));
   begin
      if not X.Ok then return (Failure => X.Failure, others => <>); end if;
      return (Output => [X.Value], others => <>);
   end Gable;
   procedure Properties is
      type Triple is array (1 .. 3) of Real;
      type Triples is array (Positive range <>) of Triple;
      package P is new Ricemath_Arch_Geom.Pitch (Real);
   begin
      for V of Triples'([[1.0, 1.0, 0.0], [1.0, 0.5, 0.0], [1.0, 2.0, 0.0],
        [1.0, 0.75, 0.0], [3.0, 1.0, 0.0]]) loop
         declare
            H : constant A.Hip_Result := A.Hip_Valley (V (1), V (2), V (2));
         begin
            Assert (abs (H.Value.Plan_Angle - A.F.Pi / 4.0) <= 8.0 * Eps, "bisector");
            Assert (abs (H.Value.Length - V (1) * A.F.Sqrt (2.0 + V (2) ** 2) / V (2))
              <= 8.0 * Eps, "equal pitch length");
         end;
      end loop;
      for V of Triples'([[1.0, 0.5, 0.75], [2.4, 0.5, 1.0],
        [1.0, 1.0 / 3.0, 1.5], [1.75, 0.5, 0.8]]) loop
         declare
            X : constant A.Hip_Result := A.Hip_Valley (V (1), V (2), V (3));
            Y : constant A.Hip_Result := A.Hip_Valley (V (1), V (3), V (2));
         begin
            Assert (abs (Y.Value.Plan_Angle - (A.F.Half_Pi - X.Value.Plan_Angle)) <= 8.0 * Eps
              and then abs (X.Value.Plan_Length - Y.Value.Plan_Length) <= 8.0 * Eps
              and then abs (X.Value.Length - Y.Value.Length) <= 8.0 * Eps, "mirror");
         end;
      end loop;
      for V of Triples'([[120.0, 0.5, 0.0], [55.5, 0.0, 0.0], [1.0, 1.0E-8, 0.0],
        [88.0, 1.25, 0.0], [4.0, 1.0, 0.0]]) loop
         Assert (A.Roof_Surface_Area (V (1), V (2)).Value
           = V (1) * P.Slope_Factor (V (2)).Value, "slope factor");
      end loop;
      Bad (A.Hip_Valley (0.0, 1.0, 1.0).Failure, "rise");
      Bad (A.Hip_Valley (1.0, 1.0, A.F.Nan).Failure, "pitch_b");
      Bad (A.Gable_End_Area (0.0, 1.0).Failure, "span");
   end Properties;
   procedure Corners is
      type Reals is array (Positive range <>) of Real;
   begin
      for C of Reals'([0.001, 0.5, 1.0, 2.0, 2.8, A.F.Pi - 0.001]) loop
         declare
            X : constant A.Hip_Result := A.Hip_Valley_At_Corner (2.0, 1.0, 1.0, C);
            Y : constant A.Hip_Result := A.Hip_Valley_At_Corner (2.0, 0.5, 1.0, C);
            Z : constant A.Hip_Result := A.Hip_Valley_At_Corner (2.0, 1.0, 0.5, C);
            Tol : constant Real := 64.0 * Eps / abs A.F.Sin (C);
         begin
            Assert (abs (X.Value.Plan_Angle - C / 2.0) <= Tol, "corner bisector");
            Assert (abs (Y.Value.Plan_Angle + Z.Value.Plan_Angle - C) <= Tol, "corner mirror");
         end;
      end loop;
      declare
         X : constant R.Evaluation := Eval (A.Hip_Valley (2.0, 0.5, 1.0));
         Y : constant R.Evaluation := Eval (A.Hip_Valley_At_Corner (2.0, 0.5, 1.0, A.F.Half_Pi));
      begin
         for I in 0 .. 4 loop
            Assert (abs (X.Output (I) - Y.Output (I)) <= 16.0 * Eps * abs X.Output (I), "right corner");
         end loop;
      end;
      for C of Reals'([A.F.Nan, A.F.Infinity, -1.0, 0.0, A.F.Pi]) loop
         Bad (A.Hip_Valley_At_Corner (1.0, 1.0, 1.0, C).Failure, "corner");
      end loop;
      for V of Reals'([A.F.Nan, A.F.Infinity, -1.0, 0.0]) loop
         Bad (A.Hip_Valley_At_Corner (V, V, V, A.F.Nan).Failure, "rise");
         Bad (A.Hip_Valley_At_Corner (1.0, V, V, A.F.Nan).Failure, "pitch_a");
         Bad (A.Hip_Valley_At_Corner (1.0, 1.0, V, A.F.Nan).Failure, "pitch_b");
      end loop;
   end Corners;
   procedure Run is
   begin
      --  Given all roof fixtures, when replayed, then values and errors match.
      Rows (Path, "hip_valley", Hip'Access, (if Single then 40 else 44), (if Single then 5 else 4));
      Rows (Path, "roof_surface_area", Area'Access, 8, (if Single then 4 else 3));
      Rows (Path, "gable_end_area", Gable'Access, 8, (if Single then 4 else 3));
      Rows (Data, "hip_valley_at_corner", Corner'Access, 46, 6);
      Properties;
      Corners;
   end Run;
end Roof_Tests;
