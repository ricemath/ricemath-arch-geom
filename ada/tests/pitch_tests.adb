with AUnit.Assertions;
with Fixture_Replay;
with Ricemath_Arch_Geom.Pitch;

package body Pitch_Tests is
   use Ricemath_Arch_Geom;
   use AUnit.Assertions;
   package P is new Ricemath_Arch_Geom.Pitch (Real);
   package R is new Fixture_Replay (Real);

   Path : constant String :=
     "tests/fixtures/"
     & (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
   Eps  : constant Real := Real'Model_Epsilon * 2.0;
   --  Real'Model_Epsilon is 2**(1-digits) for IEEE types, so Eps is the Rust EPSILON.

   function Eval (Got : P.T.Result) return R.Evaluation is
      Result : R.Evaluation;
   begin
      if Got.Ok then
         Result.Output.Append (Got.Value);
      else
         Result.Failure := Got.Failure;
      end if;
      return Result;
   end Eval;

   function Angle (C : R.Fixture_Case) return R.Evaluation
   is (Eval (P.Pitch_Angle (R.Arg (C, 0), R.Arg (C, 1))));
   function From_Angle (C : R.Fixture_Case) return R.Evaluation
   is (Eval (P.Pitch_From_Angle (R.Arg (C, 0))));
   function Factor (C : R.Fixture_Case) return R.Evaluation
   is (Eval (P.Slope_Factor (R.Arg (C, 0))));
   function Rafter (C : R.Fixture_Case) return R.Evaluation
   is (Eval (P.Rafter_Length (R.Arg (C, 0), R.Arg (C, 1))));

   procedure Check_Rows
     (Name         : String;
      Compute      : not null access function (C : R.Fixture_Case) return R.Evaluation;
      Rows, Errors : Natural)
   is
      Rep : constant R.Report := R.Replay (Path, Name, Compute);
   begin
      Assert (Rep.Failures = 0, Name & ": a fixture row failed");
      Assert
        (Rep.Rows = Rows and then Rep.Error_Rows = Errors,
         Name & ": row counts");
   end Check_Rows;

   function Is_Invalid (X : P.T.Result; Name : String) return Boolean
   is (not X.Ok
       and then X.Failure.Kind = Invalid_Input
       and then X.Failure.Name_Text (1 .. X.Failure.Name_Last) = Name);

   procedure Run is
      Single : constant Boolean := Real'Machine_Mantissa = 24;
   begin
      --  Given the fixture rows of src/pitch.rs, every row passes; error rows by kind and name.
      Check_Rows ("pitch_angle", Angle'Access, 16, 4);
      Check_Rows ("pitch_from_angle", From_Angle'Access, 14, 4);
      Check_Rows ("slope_factor", Factor'Access, 13, 3);
      Check_Rows ("rafter_length", Rafter'Access, 12, (if Single then 5 else 4));
      --  Port of inputs_are_checked.
      Assert (Is_Invalid (P.Pitch_Angle (-1.0, 1.0), "rise"), "rise");
      Assert (Is_Invalid (P.Pitch_Angle (1.0, 0.0), "run"), "run");
      Assert (Is_Invalid (P.Pitch_From_Angle (P.F.Half_Pi), "angle"), "half pi");
      Assert (Is_Invalid (P.Pitch_From_Angle (P.F.Nan), "angle"), "nan angle");
      Assert (Is_Invalid (P.Slope_Factor (-0.5), "pitch"), "pitch");
      Assert (Is_Invalid (P.Rafter_Length (1.0, P.F.Infinity), "pitch"), "inf pitch");
      Assert (Is_Invalid (P.Rafter_Length (0.0, -1.0), "run"), "run checked first");
      if Single then
         declare
            X : constant P.T.Result := P.Rafter_Length (1.0E30, 1.0E10);
         begin
            Assert (not X.Ok and then X.Failure.Kind = Not_Finite, "overflow");
         end;
      end if;
      --  Port of angle_and_pitch_are_inverse.
      declare
         A : constant P.T.Result := P.Pitch_Angle (5.0, 12.0);
         Q : constant P.T.Result := P.Pitch_From_Angle (A.Value);
         S : constant P.T.Result := P.Slope_Factor (0.75);
         L : constant P.T.Result := P.Rafter_Length (4.0, 0.75);
      begin
         Assert (abs (Q.Value - 5.0 / 12.0) <= 4.0 * Eps, "inverse");
         Assert (abs (S.Value - 1.25) <= 2.0 * Eps, "slope factor 0.75");
         Assert (abs (L.Value - 5.0) <= 4.0 * Eps, "3-4-5 rafter");
      end;
   end Run;
end Pitch_Tests;
