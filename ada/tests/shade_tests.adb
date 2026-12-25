with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Replay;
with Ricemath_Arch_Geom.Shade;
procedure Shade_Tests is
   --  Float arithmetic and fixture containers need SPARK_Mode Off.
   use Ricemath_Arch_Geom;
   package S is new Ricemath_Arch_Geom.Shade (Real);
   package R is new Fixture_Replay (Real);
   use S.F;
   Eps : constant Real := Real'Model_Epsilon;
   function Eval (C : R.Fixture_Case) return R.Evaluation is
      function A (I : Natural) return Real is (R.Arg (C, I));
      Name : constant String := To_String (C.Function_Name);
      Angles : S.Angles_Result;
      V : S.T.Result;
   begin
      if Name = "shadow_angles" then
         Angles := S.Shadow_Angles (A (0), A (1), A (2));
         if not Angles.Ok then return (Failure => Angles.Failure, others => <>); end if;
         return (Output => [Angles.Value.Horizontal, Angles.Value.Vertical,
           Real (Boolean'Pos (Angles.Value.Facing))], others => <>);
      elsif Name = "overhang_shade" then
         V := S.Overhang_Shade (A (0), A (1), A (2), A (3));
      elsif Name = "overhang_projection" then
         V := S.Overhang_Projection (A (0), A (1), A (2), A (3));
      elsif Name = "fin_shade" then
         V := S.Fin_Shade (A (0), A (1), A (2), A (3));
      else
         V := S.Finite_Overhang_Shade (S.T.Finite_Overhang'(A (0), A (3), A (4), A (5)),
           A (1), A (2), A (6), A (7));
      end if;
      return (if V.Ok then (Output => [V.Value], others => <>)
              else (Failure => V.Failure, others => <>));
   end Eval;
   procedure Rows (File, Name : String; Count, Errors : Natural) is
      Rep : constant R.Report := R.Replay ("tests/" & File &
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"), Name, Eval'Access);
   begin
      Assert (Rep.Failures = 0 and Rep.Rows = Count and Rep.Error_Rows = Errors, Name);
   end Rows;
   procedure Properties is
      P, V, W : Real;
      Plate : S.T.Finite_Overhang := (1.0, 0.2, 0.3, 0.7);
   begin
      for Gap of Reals'([0.0, 0.2, 2.0]) loop
         for Height of Reals'([2.0, 1.5, 4.0]) loop
            for Angle of Reals'([0.3, 0.8, 1.2]) loop
               for Fraction of Reals'([0.25, 0.5, 1.0]) loop
                  P := S.Overhang_Projection (Gap, Height, Angle, Fraction).Value;
                  V := S.Overhang_Shade (P, Gap, Height, Angle).Value;
                  Assert (abs (V - Fraction) <= 16.0 * Eps, "inverse");
               end loop;
            end loop;
         end loop;
      end loop;
      for Angle of Reals'([0.0, 0.2, 0.7, 1.4]) loop
         Assert (abs (S.Fin_Shade (0.8, 0.1, 1.5, Angle).Value -
           S.Fin_Shade (0.8, 0.1, 1.5, -Angle).Value) <= Eps, "fin symmetry");
      end loop;
      for D of Reals'([-6.0, -3.0, -0.1, 0.0]) loop
         Assert (abs (S.Shadow_Angles (0.5, D, 0.0).Value.Horizontal -
           S.Shadow_Angles (0.5, D + Tau, 0.0).Value.Horizontal) <= 8.0 * Eps, "wrap");
      end loop;
      for Angle of Reals'([-1.4, -0.2, 0.0, 0.7, 1.4]) loop
         Plate := (1.0, 0.2, 0.3, 0.7);
         V := S.Finite_Overhang_Shade (Plate, 2.0, 3.0, 1.0, Angle).Value;
         Plate := (1.0, 0.2, 0.7, 0.3);
         W := S.Finite_Overhang_Shade (Plate, 2.0, 3.0, 1.0, -Angle).Value;
         Assert (abs (W - V) <= 64.0 * Eps, "plate mirror");
         Plate.Projection := 2.0;
         W := S.Finite_Overhang_Shade (Plate, 2.0, 3.0, 1.0, -Angle).Value;
         Assert (W + 64.0 * Eps >= V and W in 0.0 .. 1.0, "larger plate");
         Plate.Left := 1.0E6;
         Plate.Right := 1.0E6;
         W := S.Finite_Overhang_Shade (Plate, 2.0, 3.0, 1.0, Angle).Value;
         Assert (abs (W - S.Overhang_Shade (2.0, 0.2, 3.0, 1.0).Value)
           <= 64.0 * Eps, "wide plate");
      end loop;
   end Properties;
   procedure Errors is
      C : R.Fixture_Case;
      Got : R.Evaluation;
   begin
      for I in 0 .. 7 loop
         for Bad of Reals'([Nan, Infinity]) loop
            C.Args.Clear;
            for J in 0 .. 7 loop
               C.Args.Append (Long_Float (if I = J then Bad else 1.0));
            end loop;
            Got := Eval (C);
            Assert (Got.Failure.Kind = Invalid_Input, "nonfinite plate input");
         end loop;
      end loop;
      Assert (Message (S.Shadow_Angles (2.0, Nan, Nan).Failure) =
        "invalid input altitude: must be in [-pi/2, pi/2]", "first error");
      Assert (Message (S.Overhang_Projection (0.2, 1.0, 0.0, 1.5).Failure) =
        "invalid input vertical_angle: must be in (0, pi/2)", "angle before fraction");
      Assert (S.Overhang_Projection (Real'Last, Real'Last, 0.5, 1.0).Failure.Kind
        = Not_Finite, "projection overflow");
   end Errors;
   procedure Measured_Angles is
      --  Given measured inputs, when Shadow_Angles runs, then the values keep the
      --  plain bits, the slopes match central differences, and a wrap is unavailable.
      Single : constant Boolean := Real'Machine_Mantissa = 24;
      H : constant Real := (if Single then 1.0E-2 else 1.0E-4);
      Gate : constant Real := (if Single then 5.0E-2 else 1.0E-6);
      function M (V : Real; Sd : Real := 0.01) return S.U.Measured
      is (S.U.Measured'(V, Sd));
      R1 : constant S.Measured_Angles := S.Shadow_Angles (M (0.5), M (0.9), M (0.2));
      P1 : constant S.Angles_Result := S.Shadow_Angles (0.5, 0.9, 0.2);
      Wrap : constant S.Measured_Angles := S.Shadow_Angles (M (0.5), M (3.14), M (0.0));
      Bad : constant S.Measured_Angles := S.Shadow_Angles (M (0.5, -1.0), M (0.9), M (0.2));
   begin
      Assert (R1.Ok and then P1.Ok, "measured angles ok");
      Assert (S.U.Value (R1.Horizontal) = P1.Value.Horizontal, "horizontal bits");
      Assert (S.U.Value (R1.Vertical) = P1.Value.Vertical, "vertical bits");
      Assert (R1.Facing = P1.Value.Facing, "facing");
      declare
         Gv : constant S.U.Real_Array := S.U.Gradient (R1.Vertical);
         Up : constant S.Angles_Result := S.Shadow_Angles (0.5 + H, 0.9, 0.2);
         Dn : constant S.Angles_Result := S.Shadow_Angles (0.5 - H, 0.9, 0.2);
         Fd : constant Real := (Up.Value.Vertical - Dn.Value.Vertical) / (2.0 * H);
      begin
         Assert (abs (Gv (1) - Fd) <= Gate * Real'Max (1.0, abs Fd), "altitude slope");
      end;
      Assert (Wrap.Ok and then not S.U.Is_Available (Wrap.Horizontal),
              "wrap is unavailable");
      Assert (not Bad.Ok, "negative standard deviation fails");
   end Measured_Angles;
begin
   --  Given every fixture, when replayed in both types, then values and named errors match.
   Rows ("fixtures/cases", "shadow_angles", 124, 4);
   Rows ("fixtures/cases", "overhang_shade", 12, 5);
   Rows ("fixtures/cases", "overhang_projection", 9, 4);
   Rows ("fixtures/cases", "fin_shade", 10, 4);
   Rows ("data/finite_overhang", "finite_overhang_shade", 40, 10);
   --  Given each public function, when exercised, then its Rust properties hold.
   Assert (S.Shadow_Angles (0.5, -Pi, 0.0).Value.Horizontal = Pi and
     S.Shadow_Angles (0.5, Pi, 0.0).Value.Horizontal = Pi, "half-turn boundary");
   Assert (not S.Shadow_Angles (0.0, 0.0, 0.0).Value.Facing, "horizon");
   Properties;
   Errors;
   Measured_Angles;
end Shade_Tests;
