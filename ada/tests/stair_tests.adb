with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Replay;
with Ricemath_Arch_Geom.Stair;
procedure Stair_Tests is
   --  Float arithmetic and fixture containers need SPARK_Mode Off.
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
   procedure Properties is
      type Triple is array (1 .. 3) of Real;
      type Inputs is array (Positive range <>) of Triple;
      V : A.Layout_Result;
      S, Wide : A.Spiral_Result;
      Flat : A.Layout_Result;
      Scale : Real;
      K : A.Check_Result;
   begin
      --  Given Rust inputs, when laid out, then total rise is preserved.
      for Args of Inputs'([[2800.0, 175.0, 280.0], [3.1, 0.2, 0.3],
                          [1.0E-30, 1.0, 2.0], [1.0E30, 1.0E29, 1.0E29]]) loop
         V := A.Stair_Layout (Args (1), Args (2), Args (3));
         Assert (V.Ok and then V.Value.Treads = V.Value.Risers - 1
           and then abs (Real (V.Value.Risers) * V.Value.Riser - Args (1))
           <= 4.0 * Eps * Args (1), "preserves total rise");
      end loop;
      for X in Boolean loop
         for Y in Boolean loop
            for Z in Boolean loop
               Assert (A.All_Ok ((X, Y, Z)) = (X and Y and Z), "all flags");
            end loop;
         end loop;
      end loop;
      K := A.Stair_Check (2.0, 5.0, (1.0, 2.0, 3.0, 4.0, 5.0, 8.0));
      Assert (K.Ok and then K.Value.Riser_Ok and then not K.Value.Tread_Ok
        and then not K.Value.Step_Sum_Ok, "individual outside flags");
      --  Given three turns, when radius doubles, then walkline tread doubles.
      for Turn of A.F.Reals'([A.F.Half_Pi, A.F.Pi, A.F.Tau]) loop
         S := A.Spiral_Stair_Layout (3.0, 1.0, Turn, 1.0);
         Wide := A.Spiral_Stair_Layout (3.0, 1.0, Turn, 2.0);
         Flat := A.Stair_Layout (3.0, 1.0, 1.0);
         Assert (S.Ok and then Wide.Ok and then Flat.Ok
           and then S.Value.Risers = Flat.Value.Risers, "spiral risers");
         Assert (abs (Real (S.Value.Treads) * S.Value.Tread_Angle - Turn)
           <= 8.0 * Eps * Turn, "total turn");
         Assert (abs (Wide.Value.Walkline_Tread - 2.0 * S.Value.Walkline_Tread)
           <= 8.0 * Eps * Wide.Value.Walkline_Tread, "radius scaling");
      end loop;
      Scale := S.Value.Riser * Real (S.Value.Treads);
      Assert (abs (S.Value.Rise_Per_Turn - Scale) <= 8.0 * Eps * Scale,
        "rise per turn");
   end Properties;
   procedure Errors is
      C : R.Fixture_Case;
      Got : R.Evaluation;
      function Name (I : Natural) return String is
        (case I is when 0 => "total_rise", when 1 => "max_riser",
         when 2 => "turn", when others => "walkline_radius");
   begin
      --  Given multiple bad inputs, when checked, then the first argument wins.
      for Spiral in Boolean loop
         C.Function_Name := To_Unbounded_String
           (if Spiral then "spiral_stair_layout" else "stair_layout");
         for I in 0 .. (if Spiral then 3 else 2) loop
            for Bad of A.F.Reals'([0.0, -1.0, A.F.Nan, A.F.Infinity, -A.F.Infinity]) loop
               C.Args.Clear;
               for J in 0 .. 3 loop
                  C.Args.Append (Long_Float (if J >= I then Bad else 1.0));
               end loop;
               Got := Eval (C);
               Assert (Bad_Name (Got.Failure,
                 (if not Spiral and I = 2 then "tread" else Name (I))), "input order");
            end loop;
         end loop;
      end loop;
      Assert (Message (A.Stair_Layout (0.0, 0.0, 0.0).Failure) =
        "invalid input total_rise: must be finite and greater than 0", "positive text");
      Assert (Message (A.Spiral_Stair_Layout (1.0, 2.0, 1.0, 1.0).Failure) =
        "invalid input max_riser: gives one riser with no tread", "single riser text");
      Assert (A.Spiral_Stair_Layout (16_777_216.0, 1.0, 1.0, 1.0).Ok,
        "spiral count boundary");
      Assert (Bad_Name (A.Spiral_Stair_Layout (33_554_432.0, 1.0, 1.0, 1.0).Failure,
        "max_riser"), "spiral count limit");
      if not Single then
         Assert (Bad_Name (A.Stair_Layout (Real (Long_Float'(16_777_217.0)), 1.0, 1.0)
           .Failure, "max_riser"), "first excessive count");
      end if;
      Assert (A.Spiral_Stair_Layout
        (3.0, 1.0, Real'Succ (0.0), 1.0).Failure.Kind = Not_Finite,
        "spiral angle underflow");
      Assert (A.Spiral_Stair_Layout (3.0, 1.0, Real'Last, Real'Last).Failure.Kind
        = Not_Finite, "spiral overflow");
      Assert (A.Stair_Layout (Real'Last, Real'Last, 1.0).Failure.Kind
        = Not_Finite, "step sum overflow");
   end Errors;
   procedure Limit_Errors is
      type Names is array (Natural range <>) of Unbounded_String;
      Fields : constant Names :=
        [To_Unbounded_String ("riser_min"), To_Unbounded_String ("riser_max"),
         To_Unbounded_String ("tread_min"), To_Unbounded_String ("tread_max"),
         To_Unbounded_String ("step_sum_min"), To_Unbounded_String ("step_sum_max")];
      Values : A.F.Reals (1 .. 6);
      K : A.Check_Result;
   begin
      --  Given a bad limit, when checked, then its name and reason match Rust.
      for I in Fields'Range loop
         for Bad of A.F.Reals'([-1.0, A.F.Nan, A.F.Infinity]) loop
            Values := [0.0, 4.0, 0.0, 4.0, 0.0, 8.0];
            Values (I + 1) := Bad;
            K := A.Stair_Check (1.0, 1.0,
              (Values (1), Values (2), Values (3), Values (4), Values (5), Values (6)));
            Assert (Message (K.Failure) = "invalid input " & To_String (Fields (I))
              & (if Bad = -1.0 then ": must be finite and not negative"
                 else ": must be finite"), "limit error text");
         end loop;
      end loop;
      for I in 1 .. 3 loop
         Values := [0.0, 4.0, 0.0, 4.0, 0.0, 8.0];
         Values (2 * I - 1) := 3.0;
         Values (2 * I) := 2.0;
         K := A.Stair_Check (1.0, 1.0,
           (Values (1), Values (2), Values (3), Values (4), Values (5), Values (6)));
         Assert (Message (K.Failure) = "invalid input " & To_String (Fields (2 * I - 1))
           & ": must not be less than the min", "inverted limit");
      end loop;
      for Bad of A.F.Reals'([0.0, -1.0, A.F.Nan, A.F.Infinity, -A.F.Infinity]) loop
         Assert (Bad_Name (A.Stair_Check (Bad, Bad, (others => 0.0)).Failure, "riser"),
           "riser before tread");
         Assert (Bad_Name (A.Stair_Check (1.0, Bad, (others => 0.0)).Failure, "tread"),
           "tread before limits");
      end loop;
      Assert (Message (A.Stair_Check
        (1.0, 1.0, (3.0, 2.0, A.F.Nan, 4.0, 0.0, 8.0)).Failure) =
        "invalid input riser_max: must not be less than the min", "range before later NaN");
   end Limit_Errors;
   Lim : constant A.Limits := (1.0, 2.0, 3.0, 4.0, 5.0, 8.0);
   Big : constant Real := Real'Last;
begin
   Properties;
   Errors;
   Limit_Errors;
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
   Assert (Bad_Name (A.Stair_Layout (33_554_432.0, 1.0, 1.0).Failure, "max_riser"), "count");
   Assert (A.Stair_Layout (16_777_216.0, 1.0, 1.0).Ok, "count boundary");
   Assert (Bad_Name (A.Spiral_Stair_Layout (1.0, 2.0, 3.0, 1.0).Failure, "max_riser"), "one riser");
   Assert (Bad_Name (A.Spiral_Stair_Layout (3.0, 1.0, 1.0, 0.0).Failure, "walkline_radius"), "radius");
   Assert (A.Stair_Layout (3.0, 1.0, Big).Failure.Kind = Not_Finite, "overflow");
end Stair_Tests;
