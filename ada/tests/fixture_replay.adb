with Ada.Containers.Indefinite_Vectors;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
use AUnit.Assertions;

package body Fixture_Replay is
   package F is new Generic_Floats (Real);
   package D renames Long_Float_Helpers;
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   use type Ada.Containers.Count_Type;
   use type Fields.Vector;
   Tab    : constant Character := ASCII.HT;
   Header : constant Fields.Vector :=
     ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"];

   function Split (Text : String; Separator : Character) return Fields.Vector is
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
     (if Text in "-" | "nan" then D.Nan
      elsif Text = "inf" then D.Infinity
      elsif Text = "-inf" then -D.Infinity
      else Long_Float'Value (Text));
   function Arg (C : Fixture_Case; Index : Natural) return Real is
     (if Index >= Natural (C.Args.Length) then F.Nan
      else F.From_F64 (C.Args (Index)));
   function Parse_Row (Text : String; Line : Positive) return Fixture_Case is
      Parts : constant Fields.Vector := Split (Text, Tab);
      C     : Fixture_Case;
   begin
      if Parts.Length /= 10 then
         raise Ada.Text_IO.Data_Error with "expected 10 fields";
      end if;
      C := (Function_Name => To_Unbounded_String (Parts (1)),
            Method => To_Unbounded_String (Parts (2)),
            Label => To_Unbounded_String (Parts (3)),
            Expected => To_Unbounded_String (Parts (6)),
            Index => Natural'Value (Parts (5)), Line => Line,
            Oracle => Number (Parts (7)), Scale => Number (Parts (8)),
            K => Number (Parts (9)), X => Number (Parts (10)),
            Has_X => Parts (10) /= "-", Args => <>, Ring_Lengths => <>);
      if Parts (4) /= "" then
         for Ring of Split (Parts (4), ';') loop
            declare
               Start : constant Natural := Natural (C.Args.Length);
            begin
               if Ring /= "" then
                  for Part of Split (Ring, ',') loop
                     C.Args.Append (Number (Part));
                  end loop;
               end if;
               C.Ring_Lengths.Append
                 (Long_Float (Natural (C.Args.Length) - Start));
            end;
         end loop;
      end if;
      if not (if C.Expected = "-"
              then C.K >= 16.0 and then C.Scale > 0.0 and then D.Is_Finite (C.Oracle)
              else D.Is_Nan (C.Oracle) and then D.Is_Nan (C.K) and then not C.Has_X)
      then
         raise Ada.Text_IO.Data_Error with "invalid bound";
      end if;
      return C;
   exception
      when E : Constraint_Error | Ada.Text_IO.Data_Error =>
         raise Ada.Text_IO.Data_Error with
           "fixture line " & Image (Line) & ": " & Ada.Exceptions.Exception_Message (E);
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
   function Discrete (C : Fixture_Case) return Boolean is
     ((C.Function_Name = "stair_layout" and then C.Index in 0 | 2)
      or else (C.Function_Name = "ramp_layout" and then C.Index = 0)
      or else (C.Function_Name = "shadow_angles" and then C.Index = 2)
      or else C.Function_Name = "stair_check" or else C.Function_Name = "ramp_check");
   function Error_Matches (Want : String; Got : Error) return Boolean is
     (if Got.Kind = Invalid_Input
      then Want = "InvalidInput:" & Got.Name_Text (1 .. Got.Name_Last)
      else Want = "NotFinite" and then Got.Kind = Not_Finite);
   procedure Compare (C : Fixture_Case; Got : Evaluation; R : in out Report) is
      Eps        : constant Long_Float := Long_Float (F.Epsilon);
      Bound      : constant Long_Float :=
        (if Discrete (C) then 0.0 else C.K * Eps * C.Scale);
      Y, X_Bound : Long_Float;
   begin
      R.Rows := R.Rows + 1;
      if C.Expected /= "-" then
         R.Error_Rows := R.Error_Rows + 1;
         R.Failures := R.Failures + Boolean'Pos
           (not Error_Matches (To_String (C.Expected), Got.Failure));
         return;
      elsif Got.Failure.Kind /= Ok
        or else C.Index >= Natural (Got.Output.Length)
      then
         R.Failures := R.Failures + 1;
         return;
      end if;
      Y := Long_Float (Got.Output.Element (C.Index));
      R.Worst := Long_Float'Max (R.Worst, abs (Y - C.Oracle) / (Eps * C.Scale));
      R.Failures := R.Failures + Boolean'Pos
        (D.Is_Nan (Y) or else abs (Y - C.Oracle) > Bound);
      if C.Has_X then
         R.X_Rows := R.X_Rows + 1;
         X_Bound := (if Discrete (C) then 0.0 else Bound + abs (C.X - C.Oracle));
         R.Failures := R.Failures + Boolean'Pos
           (D.Is_Nan (Y) or else abs (Y - C.X) > X_Bound);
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
      R.Failures := Boolean'Pos (R.Rows = 0) + R.Failures;
      return R;
   end Replay;
   procedure Test_Math is
      N : constant Real := F.Nan;
      Z : constant Real := Real'Copy_Sign (0.0, -1.0);
      use type Values.Vector;
   begin
      --  Given the Go helper inputs, each helper returns its expected value.
      Assert (Values.Vector'
        ([F.From_U32 (3), F.Sqrt (4.0), F.Sin (0.0), F.Cos (0.0),
          F.Atan (0.0), F.Floor (2.5), F.Ceil (-0.5), F.Minimum (1.0, 2.0),
          F.Maximum (1.0, 2.0), F.Tan (0.0), F.Hypot (3.0, 4.0),
          F.Atan2 (0.0, -1.0), F.From_F64 (1.25)]) =
        Values.Vector'([3.0, 2.0, 0.0, 1.0, 0.0, 2.0, 0.0, 1.0, 2.0,
                        0.0, 5.0, F.Pi, 1.25]), "Go helpers");
      for X of Values.Vector'([0.0, 16.0, 16_777_216.0, -1.0, 2.5, N, F.Infinity]) loop
         Assert (F.To_Count (X).Valid =
           (X >= 0.0 and then X <= 16_777_216.0 and then F.Floor (X) = X),
           "count range");
         if F.To_Count (X).Valid then
            Assert (Real (F.To_Count (X).Value) = X, "count value");
         end if;
      end loop;
      Assert (F.Is_Nan (F.Minimum (2.0, N))
        and then F.Is_Nan (F.Maximum (2.0, N)), "NaN selection");
      Assert (Real'Copy_Sign (1.0, F.Minimum (0.0, Z)) < 0.0
        and then Real'Copy_Sign (1.0, F.Maximum (0.0, Z)) < 0.0
        and then Real'Copy_Sign (1.0, F.Absolute (Z)) > 0.0, "signed zeros");
      Assert (F.Is_Nan (Real (Number ("nan")))
        and then not F.Is_Finite (Real (Number ("inf")))
        and then Number ("-inf") < 0.0 and then D.Is_Nan (Number ("-")),
        "special values");
   end Test_Math;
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
      C : Fixture_Case;
      Got : Evaluation;
   begin
      Assert (Natural (Read (Path).Length) =
        (if Real'Machine_Mantissa = 24 then 703 else 731), "Go reader row count");
      Test_Math;
      Assert (R.Rows = 13 and then R.Error_Rows = 3 and then R.Failures = 0,
        "slope helper fixture replay");
      R := Replay (Path, "missing", Slope'Access);
      Assert (R.Failures = 1, "missing function rejected");
      R := (others => <>);
      Assert (Split ("a" & Tab, Tab) (2) = "", "empty final field");
      --  Given a malformed row, parsing reports its line number.
      begin
         C := Parse_Row ("bad", 37);
         Assert (False, "bad row accepted");
      exception
         when E : Ada.Text_IO.Data_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 37") > 0,
              "bad row must name its line");
      end;
      C.Expected := To_Unbounded_String ("-");
      C.Oracle := 1.0;
      C.Scale := 1.0;
      C.K := 16.0;
      Got.Output.Append (1.0 + F.Epsilon);
      Compare (C, Got, R);
      Assert (R.Failures = 0, "continuous tolerance");
      C.Function_Name := To_Unbounded_String ("stair_check");
      Compare (C, Got, R);
      Assert (R.Failures = 1, "flags must be exact");
      Got.Output.Replace_Element (0, F.Nan);
      Compare (C, Got, R);
      Assert (R.Failures = 2, "NaN rejected");
   end Self_Test;
end Fixture_Replay;
