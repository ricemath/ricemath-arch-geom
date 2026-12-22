with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Replay;
with Ricemath_Arch_Geom.Expansion;
procedure Expansion_Tests is
   --  Float arithmetic and test containers need SPARK_Mode Off.
   use Ricemath_Arch_Geom;
   package A is new Ricemath_Arch_Geom.Expansion (Real);
   package R is new Fixture_Replay (Real);
   function Eval (C : R.Fixture_Case) return R.Evaluation is
      function Arg (I : Natural) return Real is (R.Arg (C, I));
      Name : constant String := To_String (C.Function_Name);
      W : A.Winder_Results.Result;
      H : A.Clearance_Results.Result;
      L : A.Landing_Results.Result;
      K : A.Cut_Results.Result;
      S : A.T.Result;
      Groups : A.Rafter_Groups (3 .. 66);
      Cells : A.Areas (3 .. 66) := [others => 0.0];
      B : A.Buffer_Result;
      V : R.Evaluation;
   begin
      if Name = "winder_tread" then
         W := A.Winder_Tread (Arg (0), Arg (1), Arg (2), Arg (3));
         if not W.Ok then return (Failure => W.Failure, others => <>); end if;
         return (Output => [W.Value.Narrow_Width, W.Value.Walkline_Width,
           W.Value.Wide_Width, W.Value.Area], others => <>);
      elsif Name = "flight_clear_height" then
         H := A.Flight_Clear_Height (Arg (0), Arg (1), Arg (2), Arg (3));
         if not H.Ok then return (Failure => H.Failure, others => <>); end if;
         return (Output => [H.Value.Vertical, H.Value.Normal], others => <>);
      elsif Name = "winder_clear_height" then
         S := A.Winder_Clear_Height (Arg (0), Arg (1), Arg (2), Arg (3));
      elsif Name = "headroom_opening_start" then
         S := A.Headroom_Opening_Start (Arg (0), Arg (1), Arg (2), Arg (3));
      elsif Name = "stair_landings" then
         L := A.Stair_Landings (Arg (0), Arg (1), Arg (2), Arg (3), Arg (4));
         if not L.Ok then return (Failure => L.Failure, others => <>); end if;
         return (Output => [Real (L.Value.Risers), Real (L.Value.Flights),
           Real (L.Value.Landings), Real (L.Value.Risers_Longest),
           Real (L.Value.Risers_Shortest), L.Value.Riser,
           L.Value.Landing_Height, L.Value.Total_Run], others => <>);
      elsif Name = "rafter_cuts" then
         K := A.Rafter_Cuts (Arg (0), Arg (1));
         if not K.Ok then return (Failure => K.Failure, others => <>); end if;
         return (Output => [K.Value.Backing_A, K.Value.Backing_B,
           K.Value.Side_Cut_A, K.Value.Side_Cut_B], others => <>);
      elsif Name = "hip_roof_framing" then
         A.Hip_Roof_Framing
           (Arg (0), Arg (1), Arg (2), Arg (3), Groups, B);
         if B.Failure.Kind /= Ok then
            return (Failure => B.Failure, others => <>);
         end if;
         Assert (not B.Too_Small, "reference framing capacity");
         V.Output.Append (Real (B.Written));
         for I in Groups'First .. Groups'First + B.Written - 1 loop
            V.Output.Append (Real (A.Rafter_Kind'Pos (Groups (I).Kind)));
            V.Output.Append (Real (Groups (I).Count));
            V.Output.Append (Groups (I).Length);
         end loop;
         return V;
      elsif Name = "overhang_fins_shade" then
         S := A.Overhang_Fins_Shade
           (A.T.Finite_Overhang'(Arg (0), Arg (1), Arg (2), Arg (3)), Arg (4), Arg (5), Arg (6),
            Arg (11), Arg (12));
         if S.Ok then S.Value := S.Value * Arg (5) * Arg (6); end if;
      else
         A.Window_Grid_Shade
           (A.T.Finite_Overhang'(Arg (0), Arg (1), Arg (2), Arg (3)), Arg (4),
            (Arg (5), Arg (6), Arg (7), Arg (8),
             Natural (Arg (9)), Natural (Arg (10))), Arg (11), Arg (12),
            Cells, B);
         if B.Failure.Kind /= Ok then
            return (Failure => B.Failure, others => <>);
         end if;
         Assert (not B.Too_Small, "reference grid capacity");
         for I in Cells'First .. Cells'First + B.Written - 1 loop
            V.Output.Append (Cells (I));
         end loop;
         V.Output.Append (B.Total);
         return V;
      end if;
      if not S.Ok then
         if S.Failure.Kind = Invalid_Input and then Name = "overhang_fins_shade"
         then
            --  Single window uses width/height instead of the grid names.
            return (Failure => S.Failure, others => <>);
         end if;
         return (Failure => S.Failure, others => <>);
      end if;
      return (Output => [S.Value], others => <>);
   end Eval;
   procedure Rows (File, Name : String) is
      Rep : R.Report;
      C : R.Fixture_Case;
   begin
      for Row of R.Read ("tests/data/" & File &
         (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv")) loop
         if Row.Function_Name = Name then
            C := Row;
            if Name = "overhang_fins_shade" then
               if C.Expected = "InvalidInput:window_width" then
                  C.Expected := To_Unbounded_String ("InvalidInput:width");
               elsif C.Expected = "InvalidInput:window_height" then
                  C.Expected := To_Unbounded_String ("InvalidInput:height");
               end if;
            end if;
            R.Compare (C, Eval (C), Rep);
         end if;
      end loop;
      Assert (Rep.Failures = 0 and Rep.Rows > 0 and Rep.Error_Rows > 0, Name);
   end Rows;
begin
   Rows ("stair_winder", "winder_tread");
   Rows ("stair_headroom", "flight_clear_height");
   Rows ("stair_headroom", "winder_clear_height");
   Rows ("stair_headroom", "headroom_opening_start");
   Rows ("stair_headroom", "stair_landings");
   Rows ("rust/rafter_cuts", "rafter_cuts");
   Rows ("rust/framing", "hip_roof_framing");
   Rows ("rust/shade_window", "window_grid_shade");
   Rows ("rust/shade_window", "overhang_fins_shade");
end Expansion_Tests;
