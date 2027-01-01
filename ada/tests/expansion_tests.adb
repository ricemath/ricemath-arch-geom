with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Replay;
with Ricemath_Arch_Geom.Expansion;
with Ricemath_Arch_Geom.Whole_Task;
procedure Expansion_Tests is
   --  Float arithmetic and test containers need SPARK_Mode Off.
   use Ricemath_Arch_Geom;
   package A is new Ricemath_Arch_Geom.Expansion (Real);
   package R is new Fixture_Replay (Real);
   package Whole is new Ricemath_Arch_Geom.Whole_Task (Real);
   function Eval (C : R.Fixture_Case) return R.Evaluation is
      function Arg (I : Natural) return Real is (R.Arg (C, I));
      Name : constant String := To_String (C.Function_Name);
      Design : Whole.Design_Results.Result;
      Roof : Whole.Roof_Results.Result;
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
      if Name = "stair_design" then
         Design := Whole.Stair_Design (Arg (0), Arg (1), Arg (2),
           Whole.S.Limits'(Arg (3), Arg (4), Arg (5), Arg (6), Arg (7), Arg (8)), Arg (9), Arg (10));
         if not Design.Ok then return (Failure => Design.Failure, others => <>); end if;
         return (Output => [Real (Design.Value.Layout.Risers), Design.Value.Layout.Riser,
           Real (Design.Value.Layout.Treads), Design.Value.Layout.Total_Run,
           Design.Value.Layout.Angle, Design.Value.Layout.Nosing, Design.Value.Layout.Step_Sum,
           Real (Boolean'Pos (Design.Value.All_Ok)), Design.Value.Opening_Start], others => <>);
      elsif Name = "roof_areas" then
         Roof := Whole.Roof_Areas (Whole.Roof_Kind'Val (Integer (Arg (0))),
           Arg (1), Arg (2), Arg (3), Arg (4));
         if not Roof.Ok then return (Failure => Roof.Failure, others => <>); end if;
         return (Output => [Roof.Value.Plan_Area, Roof.Value.Roof_Area,
           Roof.Value.Eave_Length, Roof.Value.Ridge_Length, Roof.Value.Rake_Length,
           Roof.Value.Hip_Length, Roof.Value.Gable_Wall_Area, Roof.Value.Rise,
           Roof.Value.Rafter_Length], others => <>);
      elsif Name = "winder_tread" then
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
   procedure Examples is
      W : constant A.Winder_Results.Result :=
        A.Winder_Tread (A.F.Half_Pi, 1.0, 3.0, 1.5);
      H : constant A.Clearance_Results.Result :=
        A.Flight_Clear_Height (3.0, 4.0, 2.0, 5.0);
      L : constant A.Landing_Results.Result :=
        A.Stair_Landings (3.0, 0.25, 1.5, 0.25, 1.0);
      K : constant A.Cut_Results.Result := A.Rafter_Cuts (1.0, 1.0);
      S : A.T.Result;
      Groups : A.Rafter_Groups (7 .. 9);
      Small : A.Rafter_Groups (1 .. 1) := [others => (A.Jack, 7, 1.0)];
      Cells : A.Areas (5 .. 5) := [others => 7.0];
      B : A.Buffer_Result;
      Tol : constant Real := 64.0 * A.F.Epsilon;
   begin
      Assert (W.Ok and then abs (W.Value.Narrow_Width - 2.0) <= Tol
        and then abs (W.Value.Walkline_Width - 5.0) <= Tol
        and then abs (W.Value.Wide_Width - 8.0) <= Tol
        and then abs (W.Value.Area - 15.0) <= Tol, "winder example");
      Assert (H.Ok and then abs (H.Value.Vertical - 3.5) <= Tol
        and then abs (H.Value.Normal - 2.8) <= Tol, "flight example");
      S := A.Winder_Clear_Height (1.5, 1.0, 0.75, 4.0);
      Assert (S.Ok and then S.Value = 3.5, "winder headroom example");
      S := A.Headroom_Opening_Start (3.0, 4.0, 5.0, 3.5);
      Assert (S.Ok and then S.Value = 2.0, "opening example");
      Assert (L.Ok and then L.Value.Risers = 12 and then L.Value.Flights = 2
        and then L.Value.Landings = 1 and then L.Value.Total_Run = 3.5,
        "landing example");
      Assert (K.Ok and then abs (K.Value.Backing_A - 0.523599) < 0.000001
        and then abs (K.Value.Backing_B - 0.523599) < 0.000001
        and then abs (K.Value.Side_Cut_A - 0.955317) < 0.000001
        and then abs (K.Value.Side_Cut_B - 0.955317) < 0.000001,
        "rafter cut example");
      A.Hip_Roof_Framing (10.0, 6.0, 0.75, 2.0, Groups, B);
      Assert (B.Failure.Kind = Ok and then not B.Too_Small
        and then B.Written = 3 and then Groups (7).Count = 4
        and then Groups (7).Length = 3.75, "framing example");
      A.Hip_Roof_Framing (10.0, 6.0, 0.75, 2.0, Small, B);
      Assert (B.Too_Small and then B.Needed = 3 and then B.Written = 0
        and then Small (1).Count = 7, "framing short buffer unchanged");
      S := A.Overhang_Fins_Shade
        (A.T.Finite_Overhang'(1.0, 0.0, 0.0, 0.0), 0.5, 2.0, 3.0,
         0.0, A.F.Pi / 4.0);
      Assert (S.Ok and then abs (S.Value - 0.25) <= Tol, "fin example");
      A.Window_Grid_Shade
        (A.T.Finite_Overhang'(1.0, 0.0, 0.0, 0.0), 0.5,
         (2.0, 3.0, 0.0, 0.0, 1, 1), 0.0, A.F.Pi / 4.0, Cells, B);
      Assert (B.Failure.Kind = Ok and then not B.Too_Small
        and then B.Written = 1 and then abs (Cells (5) - 1.5) <= Tol
        and then abs (B.Total - 1.5) <= Tol, "grid example");
      Cells := [others => 7.0];
      A.Window_Grid_Shade
        (A.T.Finite_Overhang'(1.0, 0.0, 0.0, 0.0), 0.5,
         (2.0, 3.0, 0.0, 0.0, 3, 2), 0.0, 0.4, Cells, B);
      Assert (B.Too_Small and then B.Needed = 6 and then Cells (5) = 7.0,
        "grid short buffer unchanged");
   end Examples;

   procedure Measured_Cuts is
      procedure Check (C : Boolean; M : String) is
      begin
         if not C then
            Ada.Text_IO.Put_Line (M);
         end if;
         AUnit.Assertions.Assert (C, M);
      end Check;
      --  The slopes of the measured form agree with central differences of the
      --  plain call; the value has the plain bits.
      Single : constant Boolean := Real'Machine_Mantissa = 24;
      H    : constant Real := (if Single then 1.0E-2 else 1.0E-4);
      Pa   : constant Real := 0.75;
      Pb   : constant Real := 1.25;
      M    : constant A.Rafter_Cuts_Output :=
        A.Rafter_Cuts (A.U.Measured'(Pa, 0.01), A.U.Measured'(Pb, 0.02));
      Plain : constant A.Cut_Results.Result := A.Rafter_Cuts (Pa, Pb);
      Up_A  : constant A.Cut_Results.Result := A.Rafter_Cuts (Pa + H, Pb);
      Dn_A  : constant A.Cut_Results.Result := A.Rafter_Cuts (Pa - H, Pb);
      Up_B  : constant A.Cut_Results.Result := A.Rafter_Cuts (Pa, Pb + H);
      Dn_B  : constant A.Cut_Results.Result := A.Rafter_Cuts (Pa, Pb - H);
      Gate  : constant Real := (if Single then 2.0E-2 else 1.0E-6);
      Bad   : constant A.Rafter_Cuts_Output :=
        A.Rafter_Cuts (A.U.Measured'(Pa, -1.0), A.U.Measured'(Pb, 0.02));
      Neg   : constant A.Rafter_Cuts_Output :=
        A.Rafter_Cuts (A.U.Measured'(-1.0, 0.0), A.U.Measured'(Pb, 0.0));
   begin
      Check (M.Ok and then Plain.Ok, "measured cuts ok");
      Check (A.U.Value (M.Backing_A) = Plain.Value.Backing_A, "bits a");
      Check (A.U.Value (M.Side_Cut_B) = Plain.Value.Side_Cut_B, "bits b");
      declare
         Ga : constant A.U.Real_Array := A.U.Gradient (M.Backing_A);
         Gb : constant A.U.Real_Array := A.U.Gradient (M.Backing_B);
         Gc : constant A.U.Real_Array := A.U.Gradient (M.Side_Cut_A);
         Gd : constant A.U.Real_Array := A.U.Gradient (M.Side_Cut_B);
         function Near (X, Y : Real) return Boolean
         is (abs (X - Y) <= Gate * Real'Max (1.0, abs Y));
      begin
         Check
           (Near (Ga (1), (Up_A.Value.Backing_A - Dn_A.Value.Backing_A) / (2.0 * H))
            and then Near (Ga (2), (Up_B.Value.Backing_A - Dn_B.Value.Backing_A) / (2.0 * H)),
            "slope backing a");
         Check
           (Near (Gb (1), (Up_A.Value.Backing_B - Dn_A.Value.Backing_B) / (2.0 * H))
            and then Near (Gb (2), (Up_B.Value.Backing_B - Dn_B.Value.Backing_B) / (2.0 * H)),
            "slope backing b");
         Check
           (Near (Gc (1), (Up_A.Value.Side_Cut_A - Dn_A.Value.Side_Cut_A) / (2.0 * H))
            and then Near (Gc (2), (Up_B.Value.Side_Cut_A - Dn_B.Value.Side_Cut_A) / (2.0 * H)),
            "slope side a");
         Check
           (Near (Gd (1), (Up_A.Value.Side_Cut_B - Dn_A.Value.Side_Cut_B) / (2.0 * H))
            and then Near (Gd (2), (Up_B.Value.Side_Cut_B - Dn_B.Value.Side_Cut_B) / (2.0 * H)),
            "slope side b");
      end;
      Check (not Bad.Ok, "negative standard deviation fails");
      Check (not Neg.Ok, "plain input error passes through");
   end Measured_Cuts;

   procedure Measured_Stair is
      procedure Check (C : Boolean; Msg : String) is
      begin
         if not C then
            Ada.Text_IO.Put_Line (Msg);
         end if;
         AUnit.Assertions.Assert (C, Msg);
      end Check;
      --  Slopes of the measured forms agree with central differences of the
      --  plain calls; values keep the plain bits.
      Single : constant Boolean := Real'Machine_Mantissa = 24;
      H      : constant Real := (if Single then 1.0E-2 else 1.0E-4);
      Gate   : constant Real := (if Single then 5.0E-2 else 1.0E-6);
      function Near (X, Y : Real) return Boolean
      is (abs (X - Y) <= Gate * Real'Max (1.0, abs Y));
      function M (V : Real) return A.U.Measured
      is (A.U.Measured'(V, 0.01));
      Wt : constant A.Measured_Winder_Tread :=
        A.Winder_Tread (M (1.0), M (0.1), M (0.9), M (0.5));
      Wp : constant A.Winder_Results.Result :=
        A.Winder_Tread (1.0, 0.1, 0.9, 0.5);
      Fc : constant A.Measured_Clearance :=
        A.Flight_Clear_Height (M (2.8), M (3.6), M (1.0), M (2.1));
      Fp : constant A.Clearance_Results.Result :=
        A.Flight_Clear_Height (2.8, 3.6, 1.0, 2.1);
      Wc : constant A.U.Output :=
        A.Winder_Clear_Height (M (1.5), M (0.5), M (0.5), M (2.1));
      Hs : constant A.U.Output :=
        A.Headroom_Opening_Start (M (2.8), M (3.6), M (2.5), M (2.0));
      Bad : constant A.Measured_Winder_Tread :=
        A.Winder_Tread
          (A.U.Measured'(1.0, -1.0), M (0.1), M (0.9), M (0.5));
      Neg : constant A.U.Output :=
        A.Headroom_Opening_Start (M (-1.0), M (3.6), M (2.5), M (2.0));
   begin
      Check (Wt.Ok and then Wp.Ok, "measured winder tread ok");
      Check (A.U.Value (Wt.Area) = Wp.Value.Area, "winder area bits");
      Check (Fc.Ok and then Fp.Ok, "measured flight clearance ok");
      Check (A.U.Value (Fc.Normal) = Fp.Value.Normal, "flight normal bits");
      Check (not Bad.Ok, "negative standard deviation fails");
      Check (not Neg.Ok, "plain input error passes through");
      declare
         Gw : constant A.U.Real_Array := A.U.Gradient (Wt.Area);
         Gv : constant A.U.Real_Array := A.U.Gradient (Fc.Vertical);
         Gn : constant A.U.Real_Array := A.U.Gradient (Fc.Normal);
         Gc : constant A.U.Real_Array := A.U.Gradient (Wc);
         Gh : constant A.U.Real_Array := A.U.Gradient (Hs);
      begin
         Check
           (Near (Gw (1), (A.Winder_Tread (1.0 + H, 0.1, 0.9, 0.5).Value.Area
                           - A.Winder_Tread (1.0 - H, 0.1, 0.9, 0.5).Value.Area)
                          / (2.0 * H))
            and then Near (Gw (3), (A.Winder_Tread (1.0, 0.1, 0.9 + H, 0.5).Value.Area
                           - A.Winder_Tread (1.0, 0.1, 0.9 - H, 0.5).Value.Area)
                          / (2.0 * H)),
            "slope winder area");
         Check
           (Near (Gv (2), (A.Flight_Clear_Height (2.8, 3.6 + H, 1.0, 2.1).Value.Vertical
                           - A.Flight_Clear_Height (2.8, 3.6 - H, 1.0, 2.1).Value.Vertical)
                          / (2.0 * H)),
            "slope flight vertical");
         Check
           (Near (Gn (1), (A.Flight_Clear_Height (2.8 + H, 3.6, 1.0, 2.1).Value.Normal
                           - A.Flight_Clear_Height (2.8 - H, 3.6, 1.0, 2.1).Value.Normal)
                          / (2.0 * H))
            and then Near (Gn (2), (A.Flight_Clear_Height (2.8, 3.6 + H, 1.0, 2.1).Value.Normal
                           - A.Flight_Clear_Height (2.8, 3.6 - H, 1.0, 2.1).Value.Normal)
                          / (2.0 * H)),
            "slope flight normal");
         Check
           (Near (Gc (1), (A.Winder_Clear_Height (1.5 + H, 0.5, 0.5, 2.1).Value
                           - A.Winder_Clear_Height (1.5 - H, 0.5, 0.5, 2.1).Value)
                          / (2.0 * H)),
            "slope winder clear height");
         Check
           (Near (Gh (2), (A.Headroom_Opening_Start (2.8, 3.6 + H, 2.5, 2.0).Value
                           - A.Headroom_Opening_Start (2.8, 3.6 - H, 2.5, 2.0).Value)
                          / (2.0 * H))
            and then Near (Gh (1), (A.Headroom_Opening_Start (2.8 + H, 3.6, 2.5, 2.0).Value
                           - A.Headroom_Opening_Start (2.8 - H, 3.6, 2.5, 2.0).Value)
                          / (2.0 * H)),
            "slope headroom start");
      end;
   end Measured_Stair;

begin
   declare
      Lim : constant Whole.S.Limits := (0.0, 3.0, 0.0, 3.0, 0.0, 9.0);
      One : constant Whole.Design_Results.Result :=
        Whole.Stair_Design (1.0, 2.0, 1.0, Lim, 3.0, 2.0);
      Roof : constant Whole.Roof_Results.Result :=
        Whole.Roof_Areas (Whole.Gable, 10.0, 8.0, 0.5, 0.5);
      Bad : constant Whole.Design_Results.Result :=
        Whole.Stair_Design (1.0, 2.0, 1.0, Lim, 2.0, 3.0);
   begin
      Assert (Roof.Ok and then Roof.Value.Plan_Area = 11.0 * 9.0
        and then Roof.Value.Roof_Area > Roof.Value.Plan_Area,
        "roof includes overhang");
      Assert (One.Ok and then One.Value.All_Ok
        and then not One.Value.Has_Opening_Start
        and then One.Value.Opening_Start = 0.0, "single riser has no opening");
      Assert (not Bad.Ok and then Bad.Failure.Kind = Invalid_Input,
        "single riser still checks clearance");
   end;
   Examples;
   Measured_Cuts;
   Measured_Stair;
   --  Whole-task reference data is supplied only in double precision.
   if Real'Machine_Mantissa /= 24 then
      Rows ("whole_task", "stair_design");
      Rows ("whole_task", "roof_areas");
   end if;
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
