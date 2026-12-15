with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Replay;
with Ricemath_Arch_Geom.Ramp;
with Ricemath_Arch_Geom.Roof;
package body Ramp_Tests is
   use Ricemath_Arch_Geom;
   package A is new Ricemath_Arch_Geom.Ramp (Real);
   package H is new Ricemath_Arch_Geom.Roof (Real);
   package R is new Fixture_Replay (Real);
   Eps : constant Real := Real'Model_Epsilon;
   Single : constant Boolean := Real'Machine_Mantissa = 24;
   function Eval (C : R.Fixture_Case) return R.Evaluation is
      function Arg (I : Natural) return Real is (R.Arg (C, I));
      Name : constant String := To_String (C.Function_Name);
      L : A.Layout_Result;
      K : A.Check_Result;
      S : A.Curved_Result;
      V : H.Hip_Result;
      X : Real;
   begin
      if Name = "ramp_layout" then
         L := A.Ramp_Layout (Arg (0), Arg (1), Arg (2), Arg (3));
         if not L.Ok then return (Failure => L.Failure, others => <>); end if;
         Assert (abs (Real (L.Value.Runs) * L.Value.Run_Rise - Arg (0))
           <= 4.0 * Eps * Arg (0), "rebuild rise");
         Assert (abs (L.Value.Slope_Length ** 2 - (L.Value.Run_Length ** 2 + L.Value.Run_Rise ** 2))
           <= 8.0 * Eps * L.Value.Slope_Length ** 2, "hypotenuse");
         if Arg (3) = 0.0 then
            Assert (abs (L.Value.Total_Length - Arg (0) / Arg (1))
              <= 8.0 * Eps * abs L.Value.Total_Length, "no landing");
         end if;
         return (Output => [Real (L.Value.Runs), L.Value.Run_Rise, L.Value.Run_Length,
           L.Value.Slope_Length, L.Value.Total_Length, L.Value.Angle], others => <>);
      elsif Name = "ramp_check" then
         K := A.Ramp_Check (Arg (0), Arg (1), Arg (2), Arg (3));
         if not K.Ok then return (Failure => K.Failure, others => <>); end if;
         Assert (A.All_Ok (K.Value) = (K.Value.Slope_Ok and K.Value.Rise_Ok), "all flags");
         return (Output => [Real (Boolean'Pos (K.Value.Slope_Ok)),
           Real (Boolean'Pos (K.Value.Rise_Ok)), Real (Boolean'Pos (A.All_Ok (K.Value)))], others => <>);
      elsif Name = "curved_ramp_slopes" then
         S := A.Curved_Ramp_Slopes (Arg (0), Arg (1), Arg (2), Arg (3));
         if not S.Ok then return (Failure => S.Failure, others => <>); end if;
         Assert (S.Value.Inner >= S.Value.Centre and S.Value.Centre >= S.Value.Outer, "radii");
         return (Output => [S.Value.Inner, S.Value.Centre, S.Value.Outer, S.Value.Centre_Length], others => <>);
      elsif Name = "hip_valley" or else Name = "hip_valley_at_corner" then
         V := (if Name = "hip_valley" then H.Hip_Valley (Arg (0), Arg (1), Arg (2))
               else H.Hip_Valley_At_Corner (Arg (0), Arg (1), Arg (2), Arg (3)));
         if not V.Ok then return (Failure => V.Failure, others => <>); end if;
         return (Output => [V.Value.Plan_Length, V.Value.Length, V.Value.Pitch,
           V.Value.Plan_Angle, V.Value.Dihedral], others => <>);
      elsif Name = "resultant_slope" then
         declare
            Y : constant A.T.Result := A.Resultant_Slope (Arg (0), Arg (1));
         begin
            if not Y.Ok then return (Failure => Y.Failure, others => <>); end if;
            X := Y.Value;
         end;
      else
         declare
            Y : constant H.T.Result := (if Name = "roof_surface_area"
              then H.Roof_Surface_Area (Arg (0), Arg (1)) else H.Gable_End_Area (Arg (0), Arg (1)));
         begin
            if not Y.Ok then return (Failure => Y.Failure, others => <>); end if;
            X := Y.Value;
         end;
      end if;
      return (Output => [X], others => <>);
   end Eval;
   procedure Run is
      type Reals is array (Positive range <>) of Real;
      type Triple is array (1 .. 3) of Real;
      type Triples is array (Positive range <>) of Triple;
      X, Y, Z : H.Hip_Result;
      Tol : Real;
      procedure Rows (File, Name : String; Count, Errors : Natural) is
         Rep : constant R.Report := R.Replay
           ("tests/" & File & (if Single then "_f32.tsv" else ".tsv"), Name, Eval'Access);
      begin
         Assert (Rep.Failures = 0 and Rep.Rows = Count and Rep.Error_Rows = Errors, Name);
      end Rows;
   begin
      --  Given every fixture, when replayed in both types, then values and errors match.
      Rows ("fixtures/cases", "ramp_layout", (if Single then 54 else 59), (if Single then 6 else 5));
      Rows ("fixtures/cases", "ramp_check", 22, 4);
      Rows ("fixtures/cases", "hip_valley", (if Single then 40 else 44), (if Single then 5 else 4));
      Rows ("fixtures/cases", "roof_surface_area", 8, (if Single then 4 else 3));
      Rows ("fixtures/cases", "gable_end_area", 8, (if Single then 4 else 3));
      Rows ("data/curved_ramp", "curved_ramp_slopes", 25, 5);
      Rows ("data/curved_ramp", "resultant_slope", 3, 0);
      Rows ("data/roof_corner", "hip_valley_at_corner", 46, 6);
      --  Given swapped or equal pitches, when evaluated, then angles mirror or bisect.
      for P of Triples'([[1.0, 0.5, 0.75], [2.4, 0.5, 1.0], [1.0, 1.0 / 3.0, 1.5], [1.75, 0.5, 0.8]]) loop
         X := H.Hip_Valley (P (1), P (2), P (3)); Y := H.Hip_Valley (P (1), P (3), P (2));
         Assert (abs (Y.Value.Plan_Angle - (A.F.Half_Pi - X.Value.Plan_Angle)) <= 8.0 * Eps
           and abs (X.Value.Length - Y.Value.Length) <= 8.0 * Eps, "mirror");
      end loop;
      for C of Reals'([0.001, 0.5, 1.0, 2.0, 2.8, A.F.Pi - 0.001]) loop
         X := H.Hip_Valley_At_Corner (2.0, 1.0, 1.0, C);
         Y := H.Hip_Valley_At_Corner (2.0, 0.5, 1.0, C); Z := H.Hip_Valley_At_Corner (2.0, 1.0, 0.5, C);
         Tol := 64.0 * Eps / abs A.F.Sin (C);
         Assert (abs (X.Value.Plan_Angle - C / 2.0) <= Tol
           and abs (Y.Value.Plan_Angle + Z.Value.Plan_Angle - C) <= Tol, "corner symmetry");
      end loop;
      Assert (A.Resultant_Slope (-2.0, 0.0).Value = 2.0 and
        A.Resultant_Slope (3.0, 4.0).Value = A.Resultant_Slope (4.0, 3.0).Value, "resultant");
      Assert (A.Ramp_Layout (16_777_216.0, 1.0, 1.0, 0.0).Value.Runs = 16_777_216, "count boundary");
      Assert (A.Resultant_Slope (Real'Last, Real'Last).Failure.Kind = Not_Finite, "overflow");
   end Run;
end Ramp_Tests;
