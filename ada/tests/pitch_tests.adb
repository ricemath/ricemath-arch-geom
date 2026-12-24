with Ada.Strings.Fixed;
with Ada.Text_IO;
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

   --  Measured overloads.

   Ref_Path : constant String := "tests/data/uncertain_reference.tsv";
   Tol      : constant Real := (if Real'Machine_Mantissa = 24 then 1.0E-3 else 1.0E-9);

   function Near (A, B : Real) return Boolean
   is (abs (A - B) <= Tol * Real'Max (1.0, abs B));

   procedure Split (Line : String; Sep : Character; Parts : out P.U.Real_Array; N : out Natural) is
      From : Positive := Line'First;
   begin
      N := 0;
      for K in Line'First .. Line'Last + 1 loop
         if K > Line'Last or else Line (K) = Sep then
            N := N + 1;
            Parts (N) := Real'Value (Line (From .. K - 1));
            From := K + 1;
         end if;
      end loop;
   end Split;

   function Field (Line : String; Index : Positive) return String is
      From  : Positive := Line'First;
      Count : Positive := 1;
   begin
      for K in Line'Range loop
         if Line (K) = ASCII.HT then
            if Count = Index then
               return Line (From .. K - 1);
            end if;
            Count := Count + 1;
            From := K + 1;
         end if;
      end loop;
      return Line (From .. Line'Last);
   end Field;

   function Run_Row (Name : String; V, S : P.U.Real_Array) return P.U.Output is
   function M (K : Positive) return P.U.Measured is
      begin
         return Result : P.U.Measured do
            Result.Value := V (K);
            Result.Std_Dev := S (K);
         end return;
      end M;
   begin
      if Name = "pitch_angle" then
         return P.Pitch_Angle (M (1), M (2));
      elsif Name = "pitch_from_angle" then
         return P.Pitch_From_Angle (M (1));
      elsif Name = "slope_factor" then
         return P.Slope_Factor (M (1));
      else
         return P.Rafter_Length (M (1), M (2));
      end if;
   end Run_Row;

   procedure Reference_Rows is
      use P.U;
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      --  Given the reference table, when the measured overloads run, then
      --  value, standard deviation and gradient agree with it.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ref_Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Name : constant String := Field (Line, 1);
            V, S, G : Real_Array (1 .. 8);
            NV, NS, NG : Natural;
         begin
            if Name in "pitch_angle" | "pitch_from_angle" | "slope_factor" | "rafter_length" then
               Split (Field (Line, 2), ',', V, NV);
               Split (Field (Line, 3), ',', S, NS);
               Split (Field (Line, 6), ',', G, NG);
               declare
                  O : constant Output := Run_Row (Name, V, S);
               begin
                  Assert (O.Ok, Name & ": measured call failed");
                  Assert (Near (Value (O), Real'Value (Field (Line, 4))), Name & ": value");
                  Assert (Near (Std_Dev (O), Real'Value (Field (Line, 5))), Name & ": std_dev");
                  for K in 1 .. NG loop
                     Assert (Near (Gradient (O) (K), G (K)), Name & ": gradient");
                  end loop;
                  Seen := Seen + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 4, "reference rows were read");
   end Reference_Rows;

   procedure Measured_Behaviour is
      use P.U;
      O : Output;
   begin
      --  Given plain literals, when called, then the plain overload is used
      --  and the nominal result is the same bits.
      Assert (P.Slope_Factor (0.5).Ok, "plain literal call");
      O := P.Slope_Factor ((0.5, 0.01));
      Assert (Value (O) = P.Slope_Factor (0.5).Value, "nominal bits");
      --  Given exact inputs, then the standard deviation is zero.
      O := P.Rafter_Length (Exact (12.0), Exact (0.75));
      Assert (Std_Dev (O) = 0.0, "exact inputs");
      --  Given a bad standard deviation, then the error names std_dev.
      for Bad in 1 .. 3 loop
         O := P.Slope_Factor
           ((0.5, (case Bad is when 1 => -1.0, when 2 => P.F.Infinity, when others => P.F.Nan)));
         Assert (not O.Ok, "bad std_dev accepted");
         Assert (Message (O.Failure)'Length > 0 and then
                 Ada.Strings.Fixed.Index (Message (O.Failure), "std_dev") > 0, "std_dev named");
      end loop;
      --  Given an invalid nominal input, then the plain error is returned.
      O := P.Slope_Factor ((-1.0, 0.1));
      Assert (not O.Ok and then Message (O.Failure) = Message (P.Slope_Factor (-1.0).Failure), "plain error");
      --  Given an interval that leaves the range, then the call succeeds
      --  and the note names the input.
      O := P.Rafter_Length ((1.0, 0.6), (0.5, 0.01));
      Assert (O.Ok and then Image (Note_Of (O)) = "near_limit: run", "near limit");
      Assert (Image (Note_Of (P.Slope_Factor ((1.0, 0.1)))) = "none", "no note");
      --  Given a full correlation, then the variance is the correlated sum.
      O := P.Rafter_Length ((12.0, 0.1), (0.75, 0.01), [[1.0, 1.0], [1.0, 1.0]]);
      declare
         G : constant Real_Array := Gradient (O);
         Sum : constant Real := G (1) * 0.1 + G (2) * 0.01;
      begin
         Assert (Near (Std_Dev (O), abs Sum), "correlated variance");
      end;
      O := P.Rafter_Length ((12.0, 0.1), (0.75, 0.01), [[1.0, 2.0], [2.0, 1.0]]);
      Assert (not O.Ok, "bad correlation accepted");
      --  Given an unavailable output, then reading it raises.
      O := (Ok => True, Available => False, Flag => (Kind => Unavailable, others => <>), others => <>);
      begin
         declare
            X : constant Real := Value (O);
         begin
            Assert (X = X, "unreachable");
         end;
         Assert (False, "no exception");
      exception
         when Unavailable_Error => null;
      end;
   end Measured_Behaviour;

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
      Reference_Rows;
      Measured_Behaviour;
   end Run;
end Pitch_Tests;
