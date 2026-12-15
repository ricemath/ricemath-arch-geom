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
   use type Fields.Vector;
   Tab    : constant Character := ASCII.HT;
   Header : constant Fields.Vector :=
     ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"];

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
               if Split (Text, Tab) /= Header then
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
      type Pair is record
         Got, Want : Real;
      end record;
      --  Given the Go helper inputs, each helper returns its expected value.
      Tests : constant array (Positive range <>) of Pair :=
        [(F.From_U32 (3), 3.0), (F.Sqrt (4.0), 2.0), (F.Sin (0.0), 0.0),
         (F.Cos (0.0), 1.0), (F.Atan (0.0), 0.0), (F.Floor (2.5), 2.0),
         (F.Ceil (-0.5), 0.0), (F.Tan (0.0), 0.0), (F.Hypot (3.0, 4.0), 5.0),
         (F.Minimum (N, 2.0), 2.0), (F.Maximum (N, 2.0), 2.0),
         (F.Atan2 (0.0, -1.0), F.Pi), (F.Atan2 (-0.0, -1.0), -F.Pi),
         (F.Hypot (N, F.Infinity), F.Infinity), (F.Hypot (0.0, 0.0), 0.0)];
   begin
      for I in Tests'Range loop
         Check (Tests (I).Got = Tests (I).Want, "Go helper " & Image (I));
      end loop;
      for X of Values.Vector'([0.0, 16.0, 16_777_216.0, -1.0, 2.5, N, F.Infinity]) loop
         Check (F.To_Count (X).Valid =
           (X >= 0.0 and then X <= 16_777_216.0 and then F.Floor (X) = X),
           "count range");
         if F.To_Count (X).Valid then
            Check (Real (F.To_Count (X).Value) = X, "count value");
         end if;
      end loop;
      for X of Values.Vector'
        ([F.Minimum (2.0, N), F.Maximum (2.0, N), F.Sqrt (-1.0),
          F.Sin (N), F.Cos (F.Infinity), F.Tan (N), F.Atan (N),
          F.Hypot (N, 1.0), Real (Number ("nan")), Real (Number ("-"))]) loop
         Check (F.Is_Nan (X), "NaN helper result");
      end loop;
      Check (Real'Copy_Sign (1.0, F.Minimum (0.0, Z)) < 0.0
        and then Real'Copy_Sign (1.0, F.Maximum (0.0, Z)) < 0.0
        and then Real'Copy_Sign (1.0, F.Absolute (Z)) > 0.0, "signed zeros");
      Check (not F.Is_Finite (Real (Number ("inf")))
        and then Number ("-inf") < 0.0, "infinity parsing");
      Check (F.To_F64 (F.From_F64 (1.25)) = 1.25, "conversion");
      Check (abs (F.Atan2 (F.Infinity, F.Infinity) - F.Pi / 4.0)
        <= F.Epsilon, "infinite atan2");
      Check (not F.Is_Finite (F.Hypot (Real'Last, Real'Last)), "overflow");
      if Real'Machine_Mantissa = 24 then
         Check (not F.Is_Finite (F.From_F64 (Long_Float'Last)), "narrowing");
      end if;
   end Test_Math;

   procedure Test_Guards is
      C : Fixture_Case;
      Got : Evaluation;
      R : Report;
   begin
      Check (Split ("a" & Tab, Tab) (2) = "", "empty final field");
      --  Given a malformed row, parsing reports its line number.
      for Text of Fields.Vector'(["bad", "f" & Tab & "-" & Tab & "c" & Tab &
        "no-number" & Tab & "0" & Tab & "-" & Tab & "1" & Tab & "1" & Tab & "16" & Tab & "-"]) loop
         begin
            C := Parse_Row (Text, 37);
            Check (False, "bad row accepted");
         exception
            when E : Ada.Text_IO.Data_Error =>
               Check (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 37") > 0,
                 "bad row must name its line");
         end;
      end loop;
      C.Expected := To_Unbounded_String ("-");
      C.Oracle := 1.0;
      C.Scale := 1.0;
      C.K := 16.0;
      --  Given a row and an evaluation, only permitted differences pass.
      for I in 1 .. 10 loop
         R := (others => <>);
         Got := (others => <>);
         C.Function_Name := To_Unbounded_String ("continuous");
         C.Expected := To_Unbounded_String ("-");
         C.Has_X := I = 5 or I = 6;
         C.X := (if I = 5 then 0.5 else 1.0 + Long_Float (F.Epsilon));
         if I /= 1 then
            Got.Output.Append
              ((case I is when 2 => F.Nan, when 3 => 1.0 + 32.0 * F.Epsilon,
                when 4 | 6 => 1.0 + F.Epsilon, when others => 1.0));
         end if;
         if I = 6 then
            C.Function_Name := To_Unbounded_String ("stair_check");
         elsif I >= 7 then
            C.Expected := To_Unbounded_String
              ((if I = 10 then "NotFinite" else "InvalidInput:rise"));
            Got.Failure := (case I is
              when 7 => Invalid ("rise", "must be finite"),
              when 8 => Invalid ("run", "must be finite"),
              when others => Not_Finite_Error);
         end if;
         Compare (C, Got, R);
         Check (R.Failures = (if I in 4 | 5 | 7 | 10 then 0 else 1),
           "comparison guard " & Image (I));
      end loop;
   end Test_Guards;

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

   procedure Self_Test is
      Path : constant String := "tests/fixtures/" &
        (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
      R : Report := Replay (Path, "slope_factor", Slope'Access);
      Got : Evaluation;
   begin
      Test_Math;
      Test_Guards;
      Check (R.Rows = 13 and then R.Error_Rows = 3 and then R.Failures = 0,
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
      Check (R.Rows > 0 and then R.Failures = 0, "atan2 and tan fixture bounds");
   end Self_Test;
end Fixture_Replay;
