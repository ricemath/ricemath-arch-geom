with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Replay;
with Ricemath_Arch_Geom.Stair;
procedure Stair_Tests is
   use Ricemath_Arch_Geom;
   package A is new Ricemath_Arch_Geom.Stair (Real);
   package R is new Fixture_Replay (Real);
   Eps    : constant Real := Real'Model_Epsilon;
   Single : constant Boolean := Real'Machine_Mantissa = 24;
   function Flag (B : Boolean) return Real is (Real (Boolean'Pos (B)));
   function Eval (C : R.Fixture_Case) return R.Evaluation is
      function Arg (I : Natural) return Real is (R.Arg (C, I));
      Name : constant String := To_String (C.Function_Name);
      L : A.Layout_Result;
      K : A.Check_Result;
      S : A.Spiral_Result;
   begin
      if Name = "stair_layout" then
         L := A.Stair_Layout (Arg (0), Arg (1), Arg (2));
         if not L.Ok then return (Failure => L.Failure, others => <>); end if;
         Assert (L.Value.Treads = L.Value.Risers - 1, "treads");
         Assert (abs (Real (L.Value.Risers) * L.Value.Riser - Arg (0))
           <= 4.0 * Eps * Arg (0), "total rise");
         return (Output => [Real (L.Value.Risers), L.Value.Riser, Real (L.Value.Treads),
           L.Value.Total_Run, L.Value.Angle, L.Value.Nosing, L.Value.Step_Sum], others => <>);
      elsif Name = "stair_check" then
         K := A.Stair_Check (Arg (0), Arg (1), (Arg (2), Arg (3), Arg (4), Arg (5), Arg (6), Arg (7)));
         if not K.Ok then return (Failure => K.Failure, others => <>); end if;
         return (Output => [Flag (K.Value.Riser_Ok), Flag (K.Value.Tread_Ok),
           Flag (K.Value.Step_Sum_Ok), Flag (A.All_Ok (K.Value))], others => <>);
      else
         S := A.Spiral_Stair_Layout (Arg (0), Arg (1), Arg (2), Arg (3));
         if not S.Ok then return (Failure => S.Failure, others => <>); end if;
         return (Output => [Real (S.Value.Risers), S.Value.Riser, Real (S.Value.Treads),
           S.Value.Tread_Angle, S.Value.Walkline_Tread, S.Value.Walkline_Angle,
           S.Value.Rise_Per_Turn], others => <>);
      end if;
   end Eval;
   procedure Rows (File, Name : String; Count, Errors : Natural) is
      Rep : constant R.Report := R.Replay
        ("tests/" & File & (if Single then "_f32.tsv" else ".tsv"), Name, Eval'Access);
   begin
      Assert (Rep.Failures = 0 and Rep.Rows = Count and Rep.Error_Rows = Errors, Name);
   end Rows;
   function Bad_Name (E : Error; Name : String) return Boolean is
     (E.Kind = Invalid_Input and then E.Name_Text (1 .. E.Name_Last) = Name);
   Lim : constant A.Limits := (1.0, 2.0, 3.0, 4.0, 5.0, 8.0);
   Big : constant Real := Real'Last;
begin
   --  Given every fixture, when replayed in both types, then values and errors match.
   Rows ("fixtures/cases", "stair_layout", (if Single then 76 else 82), (if Single then 6 else 5));
   Rows ("fixtures/cases", "stair_check", 42, 6);
   Rows ("data/spiral_stair", "spiral_stair_layout", 132, 6);
   --  Given exact inputs, when laid out, then the counts are exact.
   Assert (A.Stair_Layout (2800.0, 175.0, 280.0).Value.Risers = 16
     and A.Stair_Layout (2800.0, 175.0, 280.0).Value.Riser = 175.0, "exact risers");
   --  Given limits, when values sit on a limit, then the flags are true.
   Assert (A.All_Ok (A.Stair_Check (2.0, 4.0, Lim).Value)
     and A.All_Ok (A.Stair_Check (1.0, 3.0, Lim).Value), "inclusive");
   Assert (not A.All_Ok (A.Stair_Check (2.0, 5.0, Lim).Value), "outside");
   Assert (Bad_Name (A.Stair_Check (1.0, 1.0, (3.0, 2.0, 0.0, 4.0, 0.0, 8.0)).Failure, "riser_max"),
     "order");
   Assert (not A.Stair_Check (Big, Big, (0.0, Big, 0.0, Big, 0.0, Big)).Value.Step_Sum_Ok,
     "step sum overflow");
   --  Given bad or large counts, then max_riser is named.
   Assert (Bad_Name (A.Stair_Layout (16_777_217.0, 1.0, 1.0).Failure, "max_riser"), "count");
   Assert (A.Stair_Layout (16_777_216.0, 1.0, 1.0).Ok, "count boundary");
   Assert (Bad_Name (A.Spiral_Stair_Layout (1.0, 2.0, 3.0, 1.0).Failure, "max_riser"), "one riser");
   Assert (Bad_Name (A.Spiral_Stair_Layout (3.0, 1.0, 1.0, 0.0).Failure, "walkline_radius"), "radius");
   Assert (A.Stair_Layout (3.0, 1.0, Big).Failure.Kind = Not_Finite, "overflow");
   declare
      Turn : constant Real := A.F.Tau;
      One  : constant A.Spiral_Result := A.Spiral_Stair_Layout (3.0, 1.0, Turn, 1.0);
      Two  : constant A.Spiral_Result := A.Spiral_Stair_Layout (3.0, 1.0, Turn, 2.0);
   begin
      Assert (abs (Real (One.Value.Treads) * One.Value.Tread_Angle - Turn) <= 8.0 * Eps * Turn, "turn");
      Assert (abs (Two.Value.Walkline_Tread - 2.0 * One.Value.Walkline_Tread)
        <= 8.0 * Eps * Two.Value.Walkline_Tread, "radius scaling");
   end;
end Stair_Tests;
