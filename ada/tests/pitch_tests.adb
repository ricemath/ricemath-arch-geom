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
   Eps  : constant Real := Real'Model_Epsilon;
   --  Model_Epsilon equals Rust EPSILON for the two IEEE instances.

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

   procedure Check_Invalid (X : P.T.Result; Name, Reason : String) is
   begin
      Assert (not X.Ok, "invalid input accepted: " & Name);
      Assert (X.Failure.Kind = Invalid_Input, "error kind: " & Name);
      Assert
        (Message (X.Failure) = "invalid input " & Name & ": " & Reason,
         "error text: " & Name);
   end Check_Invalid;

   procedure Inputs_Are_Checked is
      Finite          : constant String := "must be finite";
      Positive_Reason : constant String := "must be finite and greater than 0";
      Nonnegative     : constant String := "must be finite and not negative";
      Domain          : constant String := "must be in [0, pi/2)";
      type Inputs is array (Positive range <>) of Real;
      Bad             : constant Inputs :=
        [P.F.Nan, P.F.Infinity, -P.F.Infinity];
   begin
      --  Given invalid inputs, when checked, then Rust names and texts match.
      Check_Invalid (P.Pitch_Angle (-1.0, 0.0), "rise", Nonnegative);
      Check_Invalid (P.Pitch_Angle (1.0, 0.0), "run", Positive_Reason);
      Check_Invalid (P.Pitch_From_Angle (P.F.Half_Pi), "angle", Domain);
      Check_Invalid (P.Pitch_From_Angle (-0.5), "angle", Domain);
      Check_Invalid (P.Slope_Factor (-0.5), "pitch", Nonnegative);
      Check_Invalid (P.Rafter_Length (0.0, -1.0), "run", Positive_Reason);
      Check_Invalid (P.Rafter_Length (-1.0, 0.0), "run", Positive_Reason);
      Check_Invalid (P.Rafter_Length (1.0, -1.0), "pitch", Nonnegative);
      for V of Bad loop
         Check_Invalid (P.Pitch_Angle (V, 0.0), "rise", Finite);
         Check_Invalid (P.Pitch_Angle (1.0, V), "run", Finite);
         Check_Invalid (P.Pitch_From_Angle (V), "angle", Finite);
         Check_Invalid (P.Slope_Factor (V), "pitch", Finite);
         Check_Invalid (P.Rafter_Length (V, -1.0), "run", Finite);
         Check_Invalid (P.Rafter_Length (1.0, V), "pitch", Finite);
      end loop;
      declare
         X : constant P.T.Result := P.Rafter_Length (Real'Last, 2.0);
      begin
         Assert
           (not X.Ok and then X.Failure.Kind = Not_Finite,
            "overflow returns an error value");
         Assert
           (Message (X.Failure) = "the result is not finite in the type",
            "overflow text");
      end;
   end Inputs_Are_Checked;

   procedure Angle_And_Pitch_Are_Inverse is
      A : constant P.T.Result := P.Pitch_Angle (5.0, 12.0);
      Q : constant P.T.Result := P.Pitch_From_Angle (A.Value);
      S : constant P.T.Result := P.Slope_Factor (0.75);
      L : constant P.T.Result := P.Rafter_Length (4.0, 0.75);
   begin
      Assert (abs (Q.Value - 5.0 / 12.0) <= 4.0 * Eps, "inverse");
      Assert (abs (S.Value - 1.25) <= 2.0 * Eps, "slope factor 0.75");
      Assert (abs (L.Value - 5.0) <= 4.0 * Eps, "3-4-5 rafter");
   end Angle_And_Pitch_Are_Inverse;

   procedure Angle_And_Pitch_Round_Trip is
      type Rises is array (Positive range <>) of Real;
   begin
      --  Given rises, when converted to angles and back, then pitches agree.
      for Rise of Rises'([1.0, 6.0, 12.0, 30.0]) loop
         declare
            A : constant P.T.Result := P.Pitch_Angle (Rise, 12.0);
            Q : constant P.T.Result := P.Pitch_From_Angle (A.Value);
         begin
            Assert
              (abs (Q.Value - Rise / 12.0) <= 8.0 * Eps * (Rise / 12.0),
               "round trip");
         end;
      end loop;
   end Angle_And_Pitch_Round_Trip;

   procedure Rafter_Is_Run_Times_Slope_Factor is
      type Pair is record
         Run, Pitch : Real;
      end record;
      type Pairs is array (Positive range <>) of Pair;
   begin
      --  Given runs and pitches, when scaled, then rafter lengths agree.
      for C of Pairs'([(4.0, 0.75), (12.0, 0.5), (3.3, 1.25)]) loop
         declare
            L : constant P.T.Result := P.Rafter_Length (C.Run, C.Pitch);
            S : constant P.T.Result := P.Slope_Factor (C.Pitch);
         begin
            Assert
              (abs (L.Value - C.Run * S.Value) <= 2.0 * Eps * L.Value,
               "rafter identity");
         end;
      end loop;
   end Rafter_Is_Run_Times_Slope_Factor;

   procedure Run is
      Single : constant Boolean := Real'Machine_Mantissa = 24;
   begin
      --  Given pitch fixtures, when replayed, then values and errors match.
      Check_Rows ("pitch_angle", Angle'Access, 16, 4);
      Check_Rows ("pitch_from_angle", From_Angle'Access, 14, 4);
      Check_Rows ("slope_factor", Factor'Access, 13, 3);
      Check_Rows
        ("rafter_length", Rafter'Access, 12, (if Single then 5 else 4));
      Inputs_Are_Checked;
      Angle_And_Pitch_Are_Inverse;
      Angle_And_Pitch_Round_Trip;
      Rafter_Is_Run_Times_Slope_Factor;
   end Run;
end Pitch_Tests;
