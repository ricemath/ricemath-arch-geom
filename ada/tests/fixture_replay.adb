with Ada.Containers.Indefinite_Vectors;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;

package body Fixture_Replay is
   package F is new Generic_Floats (Real);
   package D is new Generic_Floats (Long_Float);
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   use type Ada.Containers.Count_Type;
   Tab    : constant Character := ASCII.HT;
   Header : constant String :=
     "function"
     & Tab
     & "method"
     & Tab
     & "case"
     & Tab
     & "args"
     & Tab
     & "index"
     & Tab
     & "error"
     & Tab
     & "o"
     & Tab
     & "scale"
     & Tab
     & "k"
     & Tab
     & "x";

   function Split (Text : String; Separator : Character) return Fields.Vector
   is
      Result : Fields.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;

   function Number (Text : String) return Long_Float is
   begin
      if Text = "-" or else Text = "nan" then
         return D.Nan;
      elsif Text = "inf" then
         return D.Infinity;
      elsif Text = "-inf" then
         return -D.Infinity;
      end if;
      return Long_Float'Value (Text);
   end Number;

   function Arg (C : Fixture_Case; Index : Natural) return Real is
   begin
      if Index >= Natural (C.Args.Length) then
         return F.Nan;
      end if;
      return F.From_F64 (C.Args (Index));
   end Arg;

   function Parse_Row (Text : String; Line : Positive) return Fixture_Case is
      Parts : constant Fields.Vector := Split (Text, Tab);
      C     : Fixture_Case;
   begin
      if Parts.Length /= 10 then
         raise Ada.Text_IO.Data_Error with "expected 10 fields";
      end if;
      C.Line := Line;
      C.Function_Name := To_Unbounded_String (Parts (1));
      C.Method := To_Unbounded_String (Parts (2));
      C.Label := To_Unbounded_String (Parts (3));
      if Parts (4) /= "" then
         for Part of Split (Parts (4), ',') loop
            C.Args.Append (Number (Part));
         end loop;
      end if;
      C.Index := Natural'Value (Parts (5));
      C.Expected := To_Unbounded_String (Parts (6));
      C.Oracle := Number (Parts (7));
      C.Scale := Number (Parts (8));
      C.K := Number (Parts (9));
      C.Has_X := Parts (10) /= "-";
      C.X := Number (Parts (10));
      if C.Expected = "-" then
         if not (C.K >= 16.0
                 and then C.Scale > 0.0
                 and then D.Is_Finite (C.Oracle))
         then
            raise Ada.Text_IO.Data_Error with "invalid bound";
         end if;
      elsif not (D.Is_Nan (C.Oracle)
                 and then D.Is_Nan (C.K)
                 and then not C.Has_X)
      then
         raise Ada.Text_IO.Data_Error with "error row has a bound";
      end if;
      return C;
   exception
      when E : Constraint_Error | Ada.Text_IO.Data_Error =>
         raise Ada.Text_IO.Data_Error
           with
             "fixture line "
             & Image (Line)
             & ": "
             & Ada.Exceptions.Exception_Message (E);
   end Parse_Row;

   function Read (Path : String) return Cases.Vector is
      File        : Ada.Text_IO.File_Type;
      Result      : Cases.Vector;
      Line        : Natural := 0;
      Seen_Header : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line := Line + 1;
            if Text'Length > 0 and then Text (Text'First) = '#' then
               null;
            elsif not Seen_Header then
               if Text /= Header then
                  raise Ada.Text_IO.Data_Error
                    with "fixture line " & Image (Line) & ": invalid header";
               end if;
               Seen_Header := True;
            else
               Result.Append (Parse_Row (Text, Line));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Seen_Header then
         raise Ada.Text_IO.Data_Error with "fixture line 1: no header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Row_Count (Path : String) return Natural
   is (Natural (Read (Path).Length));

   function Discrete (C : Fixture_Case) return Boolean is
      Name : constant String := To_String (C.Function_Name);
   begin
      return
        (Name = "stair_layout" and then C.Index in 0 | 2)
        or else (Name = "ramp_layout" and then C.Index = 0)
        or else (Name = "shadow_angles" and then C.Index = 2)
        or else Name = "stair_check"
        or else Name = "ramp_check";
   end Discrete;

   function Error_Matches (Want : String; Got : Error) return Boolean is
      Prefix : constant String := "InvalidInput:";
   begin
      if Got.Kind = Invalid_Input then
         return Want = Prefix & Got.Name_Text (1 .. Got.Name_Last);
      end if;
      return Want = "NotFinite" and then Got.Kind = Not_Finite;
   end Error_Matches;

   procedure Compare (C : Fixture_Case; Got : Evaluation; R : in out Report) is
      Eps        : constant Long_Float := Long_Float (F.Epsilon);
      Bound      : constant Long_Float :=
        (if Discrete (C) then 0.0 else C.K * Eps * C.Scale);
      Y, X_Bound : Long_Float;
   begin
      R.Rows := R.Rows + 1;
      if C.Expected /= "-" then
         R.Error_Rows := R.Error_Rows + 1;
         if not Error_Matches (To_String (C.Expected), Got.Failure) then
            R.Failures := R.Failures + 1;
         end if;
         return;
      elsif Got.Failure.Kind /= Ok
        or else C.Index >= Natural (Got.Output.Length)
      then
         R.Failures := R.Failures + 1;
         return;
      end if;
      Y := Long_Float (Got.Output.Element (C.Index));
      R.Worst :=
        Long_Float'Max (R.Worst, abs (Y - C.Oracle) / (Eps * C.Scale));
      if D.Is_Nan (Y) or else abs (Y - C.Oracle) > Bound then
         R.Failures := R.Failures + 1;
      end if;
      if C.Has_X then
         R.X_Rows := R.X_Rows + 1;
         X_Bound :=
           (if Discrete (C) then 0.0 else Bound + abs (C.X - C.Oracle));
         if D.Is_Nan (Y) or else abs (Y - C.X) > X_Bound then
            R.Failures := R.Failures + 1;
         end if;
      end if;
   end Compare;

   function Replay
     (Path, Function_Name : String;
      Compute             :
        not null access function (C : Fixture_Case) return Evaluation;
      Method              : String := "-") return Report
   is
      R : Report;
   begin
      for C of Read (Path) loop
         if C.Function_Name = Function_Name and then C.Method = Method then
            Compare (C, Compute (C), R);
         end if;
      end loop;
      if R.Rows = 0 then
         R.Failures := R.Failures + 1;
      end if;
      return R;
   end Replay;

   procedure Check (Condition : Boolean; Message : String) is
   begin
      AUnit.Assertions.Assert (Condition, Message);
   end Check;

   procedure Test_Math is
      N : constant Real := F.Nan;
      Z : constant Real := Real'Copy_Sign (0.0, -1.0);
   begin
      --  Given Go helper test inputs, the Ada wrappers give the same values.
      Check
        (F.From_U32 (3) = 3.0
         and then F.Sqrt (4.0) = 2.0
         and then F.Sin (0.0) = 0.0
         and then F.Cos (0.0) = 1.0
         and then F.Atan (0.0) = 0.0
         and then F.Floor (2.5) = 2.0
         and then F.Ceil (-0.5) = 0.0
         and then F.Tan (0.0) = 0.0
         and then F.Hypot (3.0, 4.0) = 5.0,
         "Go helper values");
      Check
        (F.Minimum (N, 2.0) = 2.0
         and then F.Is_Nan (F.Minimum (2.0, N))
         and then F.Maximum (N, 2.0) = 2.0
         and then F.Is_Nan (F.Maximum (2.0, N)),
         "NaN selection");
      Check
        (Real'Copy_Sign (1.0, F.Minimum (0.0, Z)) < 0.0
         and then Real'Copy_Sign (1.0, F.Maximum (0.0, Z)) < 0.0
         and then Real'Copy_Sign (1.0, F.Absolute (Z)) > 0.0,
         "signed zeros");
      Check (F.To_Count (0.0).Valid, "zero count");
      Check
        (F.To_Count (16.0).Value = 16
         and then F.To_Count (16_777_216.0).Valid
         and then not F.To_Count (-1.0).Valid
         and then not F.To_Count (2.5).Valid
         and then not F.To_Count (N).Valid
         and then not F.To_Count (F.Infinity).Valid,
         "count limits");
      Check
        (F.Is_Nan (Real (Number ("nan")))
         and then not F.Is_Finite (Real (Number ("inf")))
         and then Number ("-inf") < 0.0
         and then D.Is_Nan (Number ("-")),
         "special numbers");
   end Test_Math;

   procedure Test_Edges is
      N : constant Real := F.Nan;
   begin
      Check
        (F.Is_Nan (F.Sqrt (-1.0))
         and then F.Is_Nan (F.Sin (N))
         and then F.Is_Nan (F.Cos (F.Infinity))
         and then F.Is_Nan (F.Tan (N))
         and then F.Is_Nan (F.Atan (N)),
         "math domains");
      Check
        (F.Atan2 (0.0, -1.0) = F.Pi and then F.Atan2 (-0.0, -1.0) = -F.Pi,
         "atan2 signed zero");
      Check
        (F.Hypot (N, F.Infinity) = F.Infinity
         and then F.Hypot (0.0, 0.0) = 0.0
         and then F.Is_Nan (F.Hypot (N, 1.0)),
         "hypot edges");
      Check (F.To_F64 (F.From_F64 (1.25)) = 1.25, "float conversions");
      if Real'Machine_Mantissa = 24 then
         Check
           (not F.Is_Finite (F.From_F64 (Long_Float'Last)),
            "narrowing overflow");
      end if;
      Check
        (abs (F.Atan2 (F.Infinity, F.Infinity) - F.Pi / 4.0) <= F.Epsilon,
         "atan2 infinite pair");
      Check
        (not F.Is_Finite (F.Hypot (Real'Last, Real'Last)), "hypot overflow");
   end Test_Edges;

   procedure Test_Guards is
      C   : Fixture_Case;
      Got : Evaluation;
      R   : Report;
   begin
      Check (Split ("a" & Tab, Tab) (2) = "", "empty final field");
      begin
         C := Parse_Row ("bad", 37);
         Check (False, "malformed row accepted");
      exception
         when E : Ada.Text_IO.Data_Error =>
            Check
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 37")
               > 0,
               "bad row must name its line");
      end;
      C.Function_Name := To_Unbounded_String ("stair_check");
      C.Expected := To_Unbounded_String ("-");
      C.Oracle := 1.0;
      C.Scale := 1.0;
      C.K := 16.0;
      Got.Output.Append (1.0 + F.Epsilon);
      Compare (C, Got, R);
      Check (R.Failures = 1, "counts and flags must be exact");
      C.Function_Name := To_Unbounded_String ("continuous");
      R := (others => <>);
      Compare (C, Got, R);
      Check (R.Failures = 0, "continuous tolerance");
      Got.Output.Replace_Element (0, F.Nan);
      Compare (C, Got, R);
      Check (R.Failures = 1, "NaN output rejected");
      C.Has_X := True;
      C.X := 0.5;
      Got.Output.Replace_Element (0, 1.0);
      R := (others => <>);
      Compare (C, Got, R);
      Check (R.Failures = 0 and then R.X_Rows = 1, "route X bound");
      C.Has_X := False;
      C.Expected := To_Unbounded_String ("InvalidInput:rise");
      Got.Failure := Invalid ("rise", "must be finite");
      R := (others => <>);
      Compare (C, Got, R);
      Check (R.Failures = 0 and then R.Error_Rows = 1, "error name");
      Got.Failure := Invalid ("run", "must be finite");
      Compare (C, Got, R);
      Check (R.Failures = 1, "wrong error name rejected");
      C.Expected := To_Unbounded_String ("NotFinite");
      Got.Failure := Not_Finite_Error;
      Compare (C, Got, R);
      Check (R.Failures = 1, "nonfinite error accepted");
   end Test_Guards;

   procedure Test_Rejections is
      C   : Fixture_Case;
      Got : Evaluation;
      R   : Report;
   begin
      --  Given an invalid numeric field, parsing reports its source line.
      begin
         C := Parse_Row (Header, 41);
         Check (False, "bad number accepted");
      exception
         when E : Ada.Text_IO.Data_Error =>
            Check
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 41")
               > 0,
               "bad number must name its line");
      end;
      C.Function_Name := To_Unbounded_String ("continuous");
      C.Expected := To_Unbounded_String ("-");
      C.Oracle := 1.0;
      C.Scale := 1.0;
      C.K := 16.0;
      Compare (C, Got, R);
      Check (R.Failures = 1, "missing component rejected");
      Got.Output.Append (1.0 + 32.0 * F.Epsilon);
      Compare (C, Got, R);
      Check (R.Failures = 2, "route O perturbation rejected");
      Got.Output.Replace_Element (0, 1.0);
      Got.Failure := Not_Finite_Error;
      Compare (C, Got, R);
      Check (R.Failures = 3, "unexpected error rejected");
      Got.Failure := No_Error;
      C.Function_Name := To_Unbounded_String ("stair_check");
      C.Has_X := True;
      C.X := 1.0 + Long_Float (F.Epsilon);
      Compare (C, Got, R);
      Check (R.Failures = 4, "discrete X must be exact");
   end Test_Rejections;

   function Slope (C : Fixture_Case) return Evaluation is
      Got : Evaluation;
      X   : constant Real := Arg (C, 0);
   begin
      if not F.Is_Finite (X) then
         Got.Failure := Invalid ("pitch", "must be finite");
      elsif X < 0.0 then
         Got.Failure := Invalid ("pitch", "must be finite and not negative");
      else
         Got.Output.Append (F.Hypot (1.0, X));
      end if;
      return Got;
   end Slope;

   procedure Test_Fixture_Math is
      Path : constant String :=
        "tests/fixtures/"
        & (if Real'Machine_Mantissa = 24
           then "cases_f32.tsv"
           else "cases.tsv");
      R    : Report := Replay (Path, "slope_factor", Slope'Access);
      Got  : Evaluation;
   begin
      Check
        (R.Rows = 13 and then R.Error_Rows = 3 and then R.Failures = 0,
         "slope helper fixture replay");
      R := Replay (Path, "missing", Slope'Access);
      Check (R.Failures = 1, "missing function rejected");
      R := (others => <>);
      for C of Read (Path) loop
         if C.Expected = "-" then
            Got.Output.Clear;
            if C.Function_Name = "pitch_angle" then
               Got.Output.Append (F.Atan2 (Arg (C, 0), Arg (C, 1)));
            elsif C.Function_Name = "pitch_from_angle" then
               Got.Output.Append (F.Tan (Arg (C, 0)));
            end if;
            if not Got.Output.Is_Empty then
               Compare (C, Got, R);
            end if;
         end if;
      end loop;
      Check
        (R.Rows > 0 and then R.Failures = 0, "atan2 and tan fixture bounds");
   end Test_Fixture_Math;

   procedure Self_Test is
   begin
      Test_Math;
      Test_Edges;
      Test_Guards;
      Test_Rejections;
      Test_Fixture_Math;
   end Self_Test;
end Fixture_Replay;
