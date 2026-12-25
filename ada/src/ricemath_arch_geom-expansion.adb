package body Ricemath_Arch_Geom.Expansion is
   use F;
   function Winder_Tread
     (Angle, Inner_Distance, Stair_Width, Walkline_Distance : Real)
      return Winder_Results.Result
   is
      E       : Error := Check_Input (No_Error, "angle", Angle);
      V       : Winder_Tread_Value;
      Tangent : Real;
   begin
      if E.Kind = Ok and then Angle >= Pi then
         E := Invalid ("angle", "must be less than PI");
      end if;
      E := Check_Input (E, "inner_distance", Inner_Distance, True);
      E := Check_Input (E, "stair_width", Stair_Width);
      E := Check_Input (E, "walkline_distance", Walkline_Distance, True);
      if E.Kind = Ok and then Walkline_Distance > Stair_Width then
         E := Invalid ("walkline_distance", "must not exceed stair_width");
      end if;
      if E.Kind /= Ok then
         return (False, E);
      end if;
      Tangent := Tan (Angle * 0.5);
      V :=
        (2.0 * Inner_Distance * Tangent,
         2.0 * (Inner_Distance + Walkline_Distance) * Tangent,
         2.0 * (Inner_Distance + Stair_Width) * Tangent,
         Tangent * Stair_Width * (2.0 * Inner_Distance + Stair_Width));
      return
        (if All_Finite
              ([V.Narrow_Width, V.Walkline_Width, V.Wide_Width, V.Area])
         then (True, V)
         else (False, Not_Finite_Error));
   end Winder_Tread;

   function Flight_Clear_Height
     (Total_Rise, Total_Run, Opening_Start, Opening_Height : Real)
      return Clearance_Results.Result
   is
      E : Error := Check_Input (No_Error, "total_rise", Total_Rise);
      V : Flight_Clearance;
   begin
      E := Check_Input (E, "total_run", Total_Run);
      E := Check_Input (E, "opening_start", Opening_Start, True);
      if E.Kind = Ok and then Opening_Start > Total_Run then
         E := Invalid ("opening_start", "must not exceed total_run");
      end if;
      E := Check_Input (E, "opening_height", Opening_Height);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      V.Vertical := Opening_Height - Total_Rise * Opening_Start / Total_Run;
      V.Normal := V.Vertical * Total_Run / Hypot (Total_Rise, Total_Run);
      return
        (if All_Finite ([V.Vertical, V.Normal])
         then (True, V)
         else (False, Not_Finite_Error));
   end Flight_Clear_Height;

   function Winder_Clear_Height
     (Turn, Winder_Rise, Opening_Angle, Opening_Height : Real) return T.Result
   is
      E : Error := Check_Input (No_Error, "turn", Turn);
      V : Real;
   begin
      E := Check_Input (E, "winder_rise", Winder_Rise);
      E := Check_Input (E, "opening_angle", Opening_Angle, True);
      if E.Kind = Ok and then Opening_Angle > Turn then
         E := Invalid ("opening_angle", "must not exceed turn");
      end if;
      E := Check_Input (E, "opening_height", Opening_Height);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      V := Opening_Height - Winder_Rise * Opening_Angle / Turn;
      return (if Is_Finite (V) then (True, V) else (False, Not_Finite_Error));
   end Winder_Clear_Height;

   function Headroom_Opening_Start
     (Total_Rise, Total_Run, Opening_Height, Min_Clear : Real) return T.Result
   is
      E : Error := Check_Input (No_Error, "total_rise", Total_Rise);
      V : Real;
   begin
      E := Check_Input (E, "total_run", Total_Run);
      E := Check_Input (E, "opening_height", Opening_Height);
      E := Check_Input (E, "min_clear", Min_Clear);
      if E.Kind = Ok and then Min_Clear > Opening_Height then
         E := Invalid ("min_clear", "must not exceed opening_height");
      end if;
      if E.Kind /= Ok then
         return (False, E);
      end if;
      V := (Opening_Height - Min_Clear) * Total_Run / Total_Rise;
      return (if Is_Finite (V) then (True, V) else (False, Not_Finite_Error));
   end Headroom_Opening_Start;

   function Stair_Landings
     (Total_Rise, Max_Riser, Max_Flight_Rise, Tread_Depth, Landing_Depth :
        Real) return Landing_Results.Result
   is
      E    : Error := Check_Input (No_Error, "total_rise", Total_Rise);
      N, G : Real;
      C, D : Count_Result;
      V    : Landing_Layout;
   begin
      E := Check_Input (E, "max_riser", Max_Riser);
      E := Check_Input (E, "max_flight_rise", Max_Flight_Rise);
      E := Check_Input (E, "tread_depth", Tread_Depth);
      E := Check_Input (E, "landing_depth", Landing_Depth, True);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      N := Maximum (Ceil (Total_Rise / Max_Riser), 1.0);
      G := Maximum (Ceil (Total_Rise / Max_Flight_Rise), 1.0);
      C := To_Count (N);
      D := To_Count (G);
      if not C.Valid then
         return
           (False, Invalid ("max_riser", "gives more than 16 777 216 risers"));
      elsif not D.Valid then
         return
           (False,
            Invalid ("max_flight_rise", "gives more than 16 777 216 flights"));
      elsif D.Value > C.Value then
         return
           (False,
            Invalid ("max_flight_rise", "gives a flight with no riser"));
      end if;
      V.Risers := C.Value;
      V.Flights := D.Value;
      V.Landings := D.Value - 1;
      V.Risers_Shortest := C.Value / D.Value;
      V.Risers_Longest := (C.Value + D.Value - 1) / D.Value;
      V.Riser := Total_Rise / N;
      V.Landing_Height := Real (V.Risers_Longest) * V.Riser;
      V.Total_Run := (N - G) * Tread_Depth + (G - 1.0) * Landing_Depth;
      return
        (if All_Finite ([V.Riser, V.Landing_Height, V.Total_Run])
         then (True, V)
         else (False, Not_Finite_Error));
   end Stair_Landings;

   type Vector is record
      X, Y, Z : Real;
   end record;
   function Angle (U, V : Vector) return Real;
   function Angle (U, V : Vector) return Real is
      C : constant Vector :=
        (U.Y * V.Z - U.Z * V.Y, U.Z * V.X - U.X * V.Z, U.X * V.Y - U.Y * V.X);
   begin
      return
        Atan2
          (Hypot (Hypot (C.X, C.Y), C.Z), U.X * V.X + U.Y * V.Y + U.Z * V.Z);
   end Angle;

   function Rafter_Cuts (Pitch_A, Pitch_B : Real) return Cut_Results.Result is
      E    : Error := Check_Input (No_Error, "pitch_a", Pitch_A);
      D, N : Vector;
      V    : Rafter_Cut_Angles;
   begin
      E := Check_Input (E, "pitch_b", Pitch_B);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      D := (Pitch_A, Pitch_B, Pitch_A * Pitch_B);
      N :=
        (-(Pitch_A * Pitch_A * Pitch_B),
         -(Pitch_A * Pitch_B * Pitch_B),
         Pitch_A * Pitch_A + Pitch_B * Pitch_B);
      V :=
        (Angle (N, (0.0, -Pitch_A, 1.0)),
         Angle (N, (-Pitch_B, 0.0, 1.0)),
         Half_Pi - Angle ((0.0, 1.0, Pitch_A), D),
         Half_Pi - Angle ((1.0, 0.0, Pitch_B), D));
      return
        (if All_Finite ([V.Backing_A, V.Backing_B, V.Side_Cut_A, V.Side_Cut_B])
         then (True, V)
         else (False, Not_Finite_Error));
   end Rafter_Cuts;

   function Rafter_Cuts
     (Pitch_A, Pitch_B : U.Measured) return Rafter_Cuts_Output
   is (Rafter_Cuts (Pitch_A, Pitch_B, U.Identity (2)));

   function Rafter_Cuts
     (Pitch_A, Pitch_B : U.Measured; Correlation : U.Matrix)
      return Rafter_Cuts_Output
   is
      X : constant Cut_Results.Result :=
        Rafter_Cuts (Pitch_A.Value, Pitch_B.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         Pa  : constant Real := Pitch_A.Value;
         Pb  : constant Real := Pitch_B.Value;
         Ins : constant U.Input_Array :=
           [U.Make_Input ("pitch_a", Pitch_A, 0.0, F.Infinity),
            U.Make_Input ("pitch_b", Pitch_B, 0.0, F.Infinity)];
         Nn  : constant Real := Hypot (Hypot (Pa, Pb), Pa * Pb);
         Dna : constant Real := Pa * (1.0 + Pb * Pb) / Nn;
         Dnb : constant Real := Pb * (1.0 + Pa * Pa) / Nn;
         Ha  : constant Real := Hypot (1.0, Pa);
         Hb  : constant Real := Hypot (1.0, Pb);

         function Backing
           (P, Dnp, Dnq, Nominal : Real; Swap : Boolean) return U.Output;
         function Backing
           (P, Dnp, Dnq, Nominal : Real; Swap : Boolean) return U.Output
         is
            --  atan (p*p / n) with its slopes for p and the other pitch.
            Qv  : constant Real := P * P / Nn;
            Dp  : constant Real := 2.0 * P / Nn - P * P * Dnp / (Nn * Nn);
            Dq  : constant Real := -P * P * Dnq / (Nn * Nn);
            Den : constant Real := 1.0 + Qv * Qv;
         begin
            return
              U.Propagate
                (Nominal,
                 Ins,
                 U.Usable_Gradient
                   (Ins,
                    (if Swap
                     then [Dq / Den, Dp / Den]
                     else [Dp / Den, Dq / Den])),
                 Correlation);
         end Backing;

         Ba : constant U.Output :=
           Backing (Pa, Dna, Dnb, X.Value.Backing_A, False);
         Bb : constant U.Output :=
           Backing (Pb, Dnb, Dna, X.Value.Backing_B, True);
         Da : constant Real := Pa * Pa + Pb * Pb * Ha * Ha;
         Db : constant Real := Pb * Pb + Pa * Pa * Hb * Hb;
         Sa : constant U.Output :=
           U.Propagate
             (X.Value.Side_Cut_A,
              Ins,
              U.Usable_Gradient
                (Ins, [(Pa * Pb * Pa / Ha - Pb * Ha) / Da, Pa * Ha / Da]),
              Correlation);
         Sb : constant U.Output :=
           U.Propagate
             (X.Value.Side_Cut_B,
              Ins,
              U.Usable_Gradient
                (Ins, [Pb * Hb / Db, (Pa * Pb * Pb / Hb - Pa * Hb) / Db]),
              Correlation);
      begin
         if not Ba.Ok then
            return (Ok => False, Failure => Ba.Failure);
         end if;
         return (True, Ba, Bb, Sa, Sb);
      end;
   end Rafter_Cuts;

   procedure Hip_Roof_Framing
     (Length, Width, Pitch, Spacing : Real;
      Output                        : in out Rafter_Groups;
      Result                        : out Buffer_Result)
   is
      E                                                              : Error :=
        Check_Input (No_Error, "length", Length);
      Steps, Half_Width, Top, K, X, Slope, Common_Length, Hip_Length : Real;
      Commons, Jacks, Needed                                         :
        Natural := 0;
   begin
      Result := (others => <>);
      E := Check_Input (E, "width", Width);
      if E.Kind = Ok and then Width > Length then
         E := Invalid ("width", "must not exceed length");
      end if;
      E := Check_Input (E, "pitch", Pitch);
      E := Check_Input (E, "spacing", Spacing);
      Result.Failure := E;
      if E.Kind /= Ok then
         return;
      end if;
      Steps := Length / Spacing;
      if not Is_Finite (Steps) then
         Result.Failure := Not_Finite_Error;
         return;
      elsif Steps > 1_000_000.0 then
         Result.Failure :=
           Invalid ("spacing", "too small: over 1000000 spacings fit");
         return;
      end if;
      Half_Width := Width * 0.5;
      Top := Length - Half_Width;
      K := 0.0;
      X := 0.0;
      while X <= Top loop
         if X >= Half_Width then
            Commons := Commons + 1;
         elsif X > 0.0 then
            Jacks := Jacks + 1;
         end if;
         K := K + 1.0;
         X := K * Spacing;
      end loop;
      Needed := 2 + Jacks;
      Result.Needed := Needed;
      if Output'Length < Needed then
         Result.Too_Small := True;
         return;
      end if;
      Slope := Sqrt (1.0 + Pitch * Pitch);
      Common_Length := Half_Width * Slope;
      Hip_Length := Half_Width * Hypot (Sqrt (2.0), Pitch);
      if not All_Finite ([Common_Length, Hip_Length]) then
         Result.Failure := Not_Finite_Error;
         return;
      end if;
      Output (Output'First) := (Common, 2 * Commons, Common_Length);
      Output (Output'First + 1) := (Hip, 4, Hip_Length);
      for I in 1 .. Jacks loop
         X := Real (I) * Spacing * Slope;
         if not Is_Finite (X) then
            Result.Failure := Not_Finite_Error;
            return;
         end if;
         Output (Output'First + 1 + I) := (Jack, 8, X);
      end loop;
      Result.Written := Needed;
   end Hip_Roof_Framing;

   function Check_Common
     (Plate : T.Finite_Overhang; Fin_Projection, Va, Ha : Real) return Error;
   function Check_Common
     (Plate : T.Finite_Overhang; Fin_Projection, Va, Ha : Real) return Error
   is
      E : Error := Check_Input (No_Error, "projection", Plate.Projection);
   begin
      E := Check_Input (E, "gap", Plate.Gap, True);
      E := Check_Input (E, "left", Plate.Left, True);
      E := Check_Input (E, "right", Plate.Right, True);
      E := Check_Input (E, "fin_projection", Fin_Projection, True);
      if E.Kind /= Ok then
         return E;
      elsif not Is_Finite (Va) or else Va < 0.0 or else Va >= Half_Pi then
         return Invalid ("vertical_angle", "must be in [0, pi/2)");
      elsif not Is_Finite (Ha) or else abs Ha >= Half_Pi then
         return
           Invalid
             ("horizontal_angle", "must have absolute value less than pi/2");
      end if;
      return No_Error;
   end Check_Common;

   function Clamp (V : Real) return Real
   is (Minimum (Maximum (V, 0.0), 1.0));
   type Window is record
      Projection, Gap, Far, Width, Height, V, Tangent : Real;
   end record;
   function Shaded (W : Window; Span, U : Real) return Real
   is (Clamp
         ((Minimum (W.Projection, (Span - U) / W.Tangent) * W.V - W.Gap)
          / W.Height));
   function Integral (W : Window; X : Real) return T.Result;
   function Integral (W : Window; X : Real) return T.Result is
      Reach                                                  : constant Real :=
        W.Projection * W.V;
      Plateau, Span, Bottom, Depth, Full, Last, Upper, Value : Real;
   begin
      if not Is_Finite (Reach) then
         return (False, Not_Finite_Error);
      elsif Reach <= W.Gap then
         return (True, 0.0);
      end if;
      Plateau := Clamp ((Reach - W.Gap) / W.Height);
      if W.Tangent = 0.0 then
         return (True, Plateau * X);
      end if;
      Span := W.Width + W.Far;
      Bottom := W.Gap + W.Height;
      Depth := Minimum (W.Projection, Bottom / W.V) * W.Tangent;
      if not All_Finite ([Span, Bottom, Depth]) then
         return (False, Not_Finite_Error);
      end if;
      Full := Minimum (Maximum (Span - Depth, 0.0), W.Width);
      Last := Minimum (Maximum (Span - W.Gap / W.V * W.Tangent, 0.0), W.Width);
      if X <= Full then
         return (True, Plateau * X);
      end if;
      Upper := Minimum (X, Last);
      Value :=
        Plateau
        * Full
        + (Upper - Full)
          * (Shaded (W, Span, Full) * 0.5 + Shaded (W, Span, Upper) * 0.5);
      return
        (if Is_Finite (Value)
         then (True, Value)
         else (False, Not_Finite_Error));
   end Integral;

   function Fraction (W : Window; Fw, Offset : Real) return T.Result;
   function Fraction (W : Window; Fw, Offset : Real) return T.Result is
      Start : constant Real :=
        Minimum (Maximum (W.Width + Offset - Fw, 0.0), W.Width);
      I     : constant T.Result := Integral (W, Start);
      V     : Real;
   begin
      if not I.Ok then
         return I;
      end if;
      V := Clamp ((I.Value + (W.Width - Start)) / W.Width);
      return (if Is_Finite (V) then (True, V) else (False, Not_Finite_Error));
   end Fraction;

   function Overhang_Fins_Shade
     (Plate                                                           :
        T.Finite_Overhang;
      Fin_Projection, Width, Height, Vertical_Angle, Horizontal_Angle : Real)
      return T.Result
   is
      E                : Error := Check_Input (No_Error, "width", Width);
      Tangent, Fw, Far : Real;
   begin
      E := Check_Input (E, "height", Height);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      E :=
        Check_Common (Plate, Fin_Projection, Vertical_Angle, Horizontal_Angle);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      Tangent := abs Tan (Horizontal_Angle);
      Fw := Fin_Projection * Tangent;
      if not Is_Finite (Fw) then
         return (False, Not_Finite_Error);
      end if;
      Far := (if Horizontal_Angle > 0.0 then Plate.Right else Plate.Left);
      return
        Fraction
          ((Plate.Projection,
            Plate.Gap,
            Far,
            Width,
            Height,
            Tan (Vertical_Angle),
            Tangent),
           Fw,
           0.0);
   end Overhang_Fins_Shade;

   function Check_Grid (Grid : Window_Grid) return Error;
   function Check_Grid (Grid : Window_Grid) return Error is
      E : Error := Check_Input (No_Error, "window_width", Grid.Window_Width);
   begin
      E := Check_Input (E, "window_height", Grid.Window_Height);
      E := Check_Input (E, "spacing_x", Grid.Spacing_X, True);
      E := Check_Input (E, "spacing_y", Grid.Spacing_Y, True);
      if E.Kind /= Ok then
         return E;
      elsif Grid.Columns = 0 or else Grid.Columns > 16_777_216 then
         return Invalid ("columns", "must be in 1..=16777216");
      elsif Grid.Rows = 0 or else Grid.Rows > 16_777_216 then
         return Invalid ("rows", "must be in 1..=16777216");
      end if;
      return No_Error;
   end Check_Grid;

   procedure Window_Grid_Shade
     (Plate                            : T.Finite_Overhang;
      Fin_Projection                   : Real;
      Grid                             : Window_Grid;
      Vertical_Angle, Horizontal_Angle : Real;
      Output                           : in out Areas;
      Result                           : out Buffer_Result)
   is
      E                                                       : Error :=
        Check_Grid (Grid);
      Tangent, Fw, Base, Step_X, Step_Y, V, Gap, Offset, Area : Real;
      Beyond, Index                                           : Natural := 0;
      Part                                                    : T.Result;
      Right                                                   :
        constant Boolean := Horizontal_Angle > 0.0;
   begin
      Result := (others => <>);
      if E.Kind = Ok then
         E :=
           Check_Common
             (Plate, Fin_Projection, Vertical_Angle, Horizontal_Angle);
      end if;
      Result.Failure := E;
      if E.Kind /= Ok then
         return;
      elsif Grid.Columns > Natural'Last / Grid.Rows then
         Result.Failure := Not_Finite_Error;
         return;
      end if;
      Result.Needed := Grid.Columns * Grid.Rows;
      if Output'Length < Result.Needed then
         Result.Too_Small := True;
         return;
      end if;
      Tangent := abs Tan (Horizontal_Angle);
      Fw := Fin_Projection * Tangent;
      if not Is_Finite (Fw) then
         Result.Failure := Not_Finite_Error;
         return;
      end if;
      Base := (if Right then Plate.Right else Plate.Left);
      Step_X := Grid.Window_Width + Grid.Spacing_X;
      Step_Y := Grid.Window_Height + Grid.Spacing_Y;
      V := Tan (Vertical_Angle);
      for Row in 0 .. Grid.Rows - 1 loop
         Gap := Plate.Gap + Real (Row) * Step_Y;
         for Col in 0 .. Grid.Columns - 1 loop
            Beyond := (if Right then Grid.Columns - 1 - Col else Col);
            Offset := Real (Beyond) * Step_X;
            if not All_Finite ([Gap, Offset]) then
               Result.Failure := Not_Finite_Error;
               return;
            end if;
            Part :=
              Fraction
                ((Plate.Projection,
                  Gap,
                  Base + Offset,
                  Grid.Window_Width,
                  Grid.Window_Height,
                  V,
                  Tangent),
                 Fw,
                 Offset);
            if not Part.Ok then
               Result.Failure := Part.Failure;
               return;
            end if;
            Area := Part.Value * Grid.Window_Width * Grid.Window_Height;
            Result.Total := Result.Total + Area;
            if not Is_Finite (Result.Total) then
               Result.Failure := Not_Finite_Error;
               return;
            end if;
            Output (Output'First + Index) := Area;
            Index := Index + 1;
         end loop;
      end loop;
      Result.Written := Index;
   end Window_Grid_Shade;
   --  Measured forms of the stair clearance functions.

   function Pair_Warning
     (Gradient : U.Real_Array; Std : U.Real_Array; C : U.Matrix; A, B : Real)
      return Boolean;
   --  True when A - B reaches 0 within two standard deviations of the
   --  difference (the rule of the Rust core).

   function Pair_Warning
     (Gradient : U.Real_Array; Std : U.Real_Array; C : U.Matrix; A, B : Real)
      return Boolean
   is
      V : Real := 0.0;
   begin
      for I in Gradient'Range loop
         for J in Gradient'Range loop
            V :=
              V + Gradient (I) * Std (I) * C (I, J) * Std (J) * Gradient (J);
         end loop;
      end loop;
      declare
         Spread : constant Real := 2.0 * Sqrt (Maximum (V, 0.0));
      begin
         return Spread > 0.0 and then A - B + Spread >= 0.0;
      end;
   end Pair_Warning;

   function Four_Inputs
     (Names : String; A, B, C, D : U.Measured) return U.Input_Array;

   function Four_Inputs
     (Names : String; A, B, C, D : U.Measured) return U.Input_Array
   is
      --  Names holds four names joined by commas.
      Start : Positive := Names'First;
      Parts : array (1 .. 4) of String (1 .. Max_Text) :=
        [others => [others => ' ']];
      Lens  : array (1 .. 4) of Natural := [others => 0];
      K     : Positive := 1;
   begin
      for I in Names'Range loop
         if Names (I) = ',' or else I = Names'Last then
            declare
               Stop : constant Positive :=
                 (if Names (I) = ',' then I - 1 else I);
            begin
               Lens (K) := Stop - Start + 1;
               Parts (K) (1 .. Lens (K)) := Names (Start .. Stop);
               K := K + 1;
               Start := I + 1;
            end;
         end if;
      end loop;
      return
        [U.Make_Input (Parts (1) (1 .. Lens (1)), A, 0.0, Infinity),
         U.Make_Input (Parts (2) (1 .. Lens (2)), B, 0.0, Infinity),
         U.Make_Input (Parts (3) (1 .. Lens (3)), C, 0.0, Infinity),
         U.Make_Input (Parts (4) (1 .. Lens (4)), D, 0.0, Infinity)];
   end Four_Inputs;

   function Make_Output
     (Nominal : Real;
      Ins     : U.Input_Array;
      G       : U.Real_Array;
      C       : U.Matrix;
      Extra   : Boolean;
      Name    : String) return U.Output;

   function Make_Output
     (Nominal : Real;
      Ins     : U.Input_Array;
      G       : U.Real_Array;
      C       : U.Matrix;
      Extra   : Boolean;
      Name    : String) return U.Output
   is
      O : constant U.Output :=
        U.Propagate (Nominal, Ins, U.Usable_Gradient (Ins, G), C);
   begin
      return (if Extra and then O.Ok then U.With_Near_Limit (O, Name) else O);
   end Make_Output;

   function Winder_Tread
     (Angle, Inner_Distance, Stair_Width, Walkline_Distance : U.Measured)
      return Measured_Winder_Tread
   is (Winder_Tread
         (Angle,
          Inner_Distance,
          Stair_Width,
          Walkline_Distance,
          U.Identity (4)));

   function Winder_Tread
     (Angle, Inner_Distance, Stair_Width, Walkline_Distance : U.Measured;
      Correlation                                           : U.Matrix)
      return Measured_Winder_Tread
   is
      X : constant Winder_Results.Result :=
        Winder_Tread
          (Angle.Value,
           Inner_Distance.Value,
           Stair_Width.Value,
           Walkline_Distance.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         V     : constant Winder_Tread_Value := X.Value;
         Ins   : constant U.Input_Array :=
           Four_Inputs
             ("angle,inner_distance,stair_width,walkline_distance",
              Angle,
              Inner_Distance,
              Stair_Width,
              Walkline_Distance);
         D     : constant Real := Inner_Distance.Value;
         W     : constant Real := Stair_Width.Value;
         K     : constant Real := Walkline_Distance.Value;
         T2    : constant Real := Tan (Angle.Value * 0.5);
         Dt    : constant Real := (1.0 + T2 * T2) * 0.5;
         Std   : constant U.Real_Array :=
           [Angle.Std_Dev,
            Inner_Distance.Std_Dev,
            Stair_Width.Std_Dev,
            Walkline_Distance.Std_Dev];
         Extra : constant Boolean :=
           Pair_Warning ([0.0, 0.0, -1.0, 1.0], Std, Correlation, K, W);
         function Make (Nom : Real; G : U.Real_Array) return U.Output
         is (Make_Output
               (Nom, Ins, G, Correlation, Extra, "walkline_distance"));
         Probe : constant U.Output :=
           Make (V.Narrow_Width, [0.0, 0.0, 0.0, 0.0]);
      begin
         if not Probe.Ok then
            return (Ok => False, Failure => Probe.Failure);
         end if;
         return
           (Ok             => True,
            Narrow_Width   =>
              Make (V.Narrow_Width, [2.0 * D * Dt, 2.0 * T2, 0.0, 0.0]),
            Walkline_Width =>
              Make
                (V.Walkline_Width,
                 [2.0 * (D + K) * Dt, 2.0 * T2, 0.0, 2.0 * T2]),
            Wide_Width     =>
              Make
                (V.Wide_Width, [2.0 * (D + W) * Dt, 2.0 * T2, 2.0 * T2, 0.0]),
            Area           =>
              Make
                (V.Area,
                 [Dt * W * (2.0 * D + W),
                  2.0 * T2 * W,
                  T2 * (2.0 * D + 2.0 * W),
                  0.0]));
      end;
   end Winder_Tread;

   function Flight_Clear_Height
     (Total_Rise, Total_Run, Opening_Start, Opening_Height : U.Measured)
      return Measured_Clearance
   is (Flight_Clear_Height
         (Total_Rise,
          Total_Run,
          Opening_Start,
          Opening_Height,
          U.Identity (4)));

   function Flight_Clear_Height
     (Total_Rise, Total_Run, Opening_Start, Opening_Height : U.Measured;
      Correlation                                          : U.Matrix)
      return Measured_Clearance
   is
      X : constant Clearance_Results.Result :=
        Flight_Clear_Height
          (Total_Rise.Value,
           Total_Run.Value,
           Opening_Start.Value,
           Opening_Height.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         V     : constant Flight_Clearance := X.Value;
         Ins   : constant U.Input_Array :=
           Four_Inputs
             ("total_rise,total_run,opening_start,opening_height",
              Total_Rise,
              Total_Run,
              Opening_Start,
              Opening_Height);
         R     : constant Real := Total_Rise.Value;
         L     : constant Real := Total_Run.Value;
         S     : constant Real := Opening_Start.Value;
         H2    : constant Real := Hypot (R, L);
         Std   : constant U.Real_Array :=
           [Total_Rise.Std_Dev,
            Total_Run.Std_Dev,
            Opening_Start.Std_Dev,
            Opening_Height.Std_Dev];
         Extra : constant Boolean :=
           Pair_Warning ([0.0, -1.0, 1.0, 0.0], Std, Correlation, S, L);
         --  Vertical = h - r*s/l; Normal = Vertical*l/hypot(r,l).
         Gv    : constant U.Real_Array :=
           [-S / L, R * S / (L * L), -R / L, 1.0];
         Gn    : constant U.Real_Array :=
           [Gv (1) * L / H2 - V.Vertical * L * R / (H2 * H2 * H2),
            (Gv (2) * L + V.Vertical)
            / H2
            - V.Vertical * L * L / (H2 * H2 * H2),
            Gv (3) * L / H2,
            Gv (4) * L / H2];
         Probe : constant U.Output :=
           Make_Output
             (V.Vertical, Ins, [0.0, 0.0, 0.0, 0.0], Correlation, False, "");
      begin
         if not Probe.Ok then
            return (Ok => False, Failure => Probe.Failure);
         end if;
         return
           (Ok       => True,
            Vertical =>
              Make_Output
                (V.Vertical, Ins, Gv, Correlation, Extra, "opening_start"),
            Normal   =>
              Make_Output
                (V.Normal, Ins, Gn, Correlation, Extra, "opening_start"));
      end;
   end Flight_Clear_Height;

   function Winder_Clear_Height
     (Turn, Winder_Rise, Opening_Angle, Opening_Height : U.Measured)
      return U.Output
   is (Winder_Clear_Height
         (Turn, Winder_Rise, Opening_Angle, Opening_Height, U.Identity (4)));

   function Winder_Clear_Height
     (Turn, Winder_Rise, Opening_Angle, Opening_Height : U.Measured;
      Correlation                                      : U.Matrix)
      return U.Output
   is
      X : constant T.Result :=
        Winder_Clear_Height
          (Turn.Value,
           Winder_Rise.Value,
           Opening_Angle.Value,
           Opening_Height.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         Ins   : constant U.Input_Array :=
           Four_Inputs
             ("turn,winder_rise,opening_angle,opening_height",
              Turn,
              Winder_Rise,
              Opening_Angle,
              Opening_Height);
         Tn    : constant Real := Turn.Value;
         R     : constant Real := Winder_Rise.Value;
         A     : constant Real := Opening_Angle.Value;
         Std   : constant U.Real_Array :=
           [Turn.Std_Dev,
            Winder_Rise.Std_Dev,
            Opening_Angle.Std_Dev,
            Opening_Height.Std_Dev];
         Extra : constant Boolean :=
           Pair_Warning ([-1.0, 0.0, 1.0, 0.0], Std, Correlation, A, Tn);
      begin
         return
           Make_Output
             (X.Value,
              Ins,
              [R * A / (Tn * Tn), -A / Tn, -R / Tn, 1.0],
              Correlation,
              Extra,
              "opening_angle");
      end;
   end Winder_Clear_Height;

   function Headroom_Opening_Start
     (Total_Rise, Total_Run, Opening_Height, Min_Clear : U.Measured)
      return U.Output
   is (Headroom_Opening_Start
         (Total_Rise, Total_Run, Opening_Height, Min_Clear, U.Identity (4)));

   function Headroom_Opening_Start
     (Total_Rise, Total_Run, Opening_Height, Min_Clear : U.Measured;
      Correlation                                      : U.Matrix)
      return U.Output
   is
      X : constant T.Result :=
        Headroom_Opening_Start
          (Total_Rise.Value,
           Total_Run.Value,
           Opening_Height.Value,
           Min_Clear.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         Ins   : constant U.Input_Array :=
           Four_Inputs
             ("total_rise,total_run,opening_height,min_clear",
              Total_Rise,
              Total_Run,
              Opening_Height,
              Min_Clear);
         R     : constant Real := Total_Rise.Value;
         L     : constant Real := Total_Run.Value;
         H     : constant Real := Opening_Height.Value;
         C     : constant Real := Min_Clear.Value;
         Std   : constant U.Real_Array :=
           [Total_Rise.Std_Dev,
            Total_Run.Std_Dev,
            Opening_Height.Std_Dev,
            Min_Clear.Std_Dev];
         Extra : constant Boolean :=
           Pair_Warning ([0.0, 0.0, -1.0, 1.0], Std, Correlation, C, H);
      begin
         return
           Make_Output
             (X.Value,
              Ins,
              [-(H - C) * L / (R * R), (H - C) / R, L / R, -L / R],
              Correlation,
              Extra,
              "min_clear");
      end;
   end Headroom_Opening_Start;

   function Overhang_Fins_Shade
     (Plate                                                           :
        Measured_Overhang;
      Fin_Projection, Width, Height, Vertical_Angle, Horizontal_Angle :
        U.Measured) return U.Output
   is (Overhang_Fins_Shade
         (Plate,
          Fin_Projection,
          Width,
          Height,
          Vertical_Angle,
          Horizontal_Angle,
          U.Identity (9)));

   function Overhang_Fins_Shade
     (Plate                                                           :
        Measured_Overhang;
      Fin_Projection, Width, Height, Vertical_Angle, Horizontal_Angle :
        U.Measured;
      Correlation                                                     :
        U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Overhang_Fins_Shade
          ((Projection => Plate.Projection.Value,
            Gap        => Plate.Gap.Value,
            Left       => Plate.Left.Value,
            Right      => Plate.Right.Value),
           Fin_Projection.Value,
           Width.Value,
           Height.Value,
           Vertical_Angle.Value,
           Horizontal_Angle.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      return
        W.Propagate_Window
          (X.Value,
           [U.Make_Input ("projection", Plate.Projection, 0.0, Infinity),
            U.Make_Input ("gap", Plate.Gap, 0.0, Infinity),
            U.Make_Input ("left", Plate.Left, 0.0, Infinity),
            U.Make_Input ("right", Plate.Right, 0.0, Infinity),
            U.Make_Input ("fin_projection", Fin_Projection, 0.0, Infinity),
            U.Make_Input ("width", Width, 0.0, Infinity),
            U.Make_Input ("height", Height, 0.0, Infinity),
            U.Make_Input ("vertical_angle", Vertical_Angle, 0.0, Half_Pi),
            U.Make_Input
              ("horizontal_angle", Horizontal_Angle, -Half_Pi, Half_Pi)],
           True,
           Correlation);
   end Overhang_Fins_Shade;

   function Stair_Landings
     (Total_Rise, Max_Riser, Max_Flight_Rise, Tread_Depth, Landing_Depth :
        U.Measured) return Measured_Landings
   is (Stair_Landings
         (Total_Rise,
          Max_Riser,
          Max_Flight_Rise,
          Tread_Depth,
          Landing_Depth,
          U.Identity (5)));

   type Count_Pair is record
      N, G : Real := 0.0;
   end record;
   type Pair_List is array (1 .. 32) of Count_Pair;

   function Landing_Counts
     (Raw : U.Real_Array; Valid : out Boolean) return Count_Pair;
   function Landing_Counts
     (Raw : U.Real_Array; Valid : out Boolean) return Count_Pair
   is
      P : Count_Pair;
   begin
      Valid := False;
      if not (Raw (1) > 0.0 and then Raw (2) > 0.0 and then Raw (3) > 0.0) then
         return P;
      end if;
      P.N := Maximum (Ceil (Raw (1) / Raw (2)), 1.0);
      P.G := Maximum (Ceil (Raw (1) / Raw (3)), 1.0);
      Valid := P.G <= P.N and then Is_Finite (P.N) and then Is_Finite (P.G);
      return P;
   end Landing_Counts;

   function Stair_Landings
     (Total_Rise, Max_Riser, Max_Flight_Rise, Tread_Depth, Landing_Depth :
        U.Measured;
      Correlation                                                        :
        U.Matrix) return Measured_Landings
   is
      X    : constant Landing_Results.Result :=
        Stair_Landings
          (Total_Rise.Value,
           Max_Riser.Value,
           Max_Flight_Rise.Value,
           Tread_Depth.Value,
           Landing_Depth.Value);
      Jump : constant String :=
        "a riser or flight count changes within two standard deviations";
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         V      : constant Landing_Layout := X.Value;
         Ins    : constant U.Input_Array :=
           [U.Make_Input ("total_rise", Total_Rise, 0.0, Infinity),
            U.Make_Input ("max_riser", Max_Riser, 0.0, Infinity),
            U.Make_Input ("max_flight_rise", Max_Flight_Rise, 0.0, Infinity),
            U.Make_Input ("tread_depth", Tread_Depth, 0.0, Infinity),
            U.Make_Input ("landing_depth", Landing_Depth, 0.0, Infinity)];
         Raw    : constant U.Real_Array :=
           [Total_Rise.Value,
            Max_Riser.Value,
            Max_Flight_Rise.Value,
            Tread_Depth.Value,
            Landing_Depth.Value];
         Std    : constant U.Real_Array :=
           [Total_Rise.Std_Dev,
            Max_Riser.Std_Dev,
            Max_Flight_Rise.Std_Dev,
            Tread_Depth.Std_Dev,
            Landing_Depth.Std_Dev];
         Pair   : constant Count_Pair :=
           (N => Real (V.Risers), G => Real (V.Flights));
         Sides  : Pair_List;
         Len    : Natural := 0;
         Moving : array (1 .. 5) of Positive := [others => 1];
         Moved  : Natural := 0;

         function Sigma (G : U.Real_Array) return Real;
         function Sigma (G : U.Real_Array) return Real is
            S : Real := 0.0;
         begin
            for I in 1 .. 5 loop
               for J in 1 .. 5 loop
                  S :=
                    S + G (I) * Std (I) * Correlation (I, J) * Std (J) * G (J);
               end loop;
            end loop;
            return Sqrt (Maximum (S, 0.0));
         end Sigma;

         --  Length K (1 riser, 2 landing height, 3 total run) for counts P.
         function Length_Value (K : Positive; P : Count_Pair) return Real
         is (case K is
               when 1      => Raw (1) / P.N,
               when 2      => Raw (1) / P.N * Ceil (P.N / P.G),
               when others => (P.N - P.G) * Raw (4) + (P.G - 1.0) * Raw (5));

         function Length_Gradient
           (K : Positive; P : Count_Pair) return U.Real_Array
         is (case K is
               when 1      => [1.0 / P.N, 0.0, 0.0, 0.0, 0.0],
               when 2      => [Ceil (P.N / P.G) / P.N, 0.0, 0.0, 0.0, 0.0],
               when others => [0.0, 0.0, 0.0, P.N - P.G, P.G - 1.0]);

         function Make (K : Positive; Plain : Real) return U.Output;
         function Make (K : Positive; Plain : Real) return U.Output is
            Nominal  : constant Real := Length_Value (K, Pair);
            Gradient : U.Real_Array := Length_Gradient (K, Pair);
            U_Best   : Real := Sigma (Gradient);
            Step     : Real := 0.0;
         begin
            for S in 1 .. Len loop
               declare
                  Side_G : constant U.Real_Array :=
                    Length_Gradient (K, Sides (S));
                  Side_U : constant Real := Sigma (Side_G);
               begin
                  Step :=
                    Maximum
                      (Step, Absolute (Length_Value (K, Sides (S)) - Nominal));
                  if Side_U > U_Best then
                     U_Best := Side_U;
                     Gradient := Side_G;
                  end if;
               end;
            end loop;
            if Len > 0 then
               if Step > 0.01 * U_Best then
                  return U.Unavailable_Output (Plain, 5, Jump);
               end if;
               if U_Best > 0.0 then
                  for I in Gradient'Range loop
                     Gradient (I) := Gradient (I) * ((U_Best + Step) / U_Best);
                  end loop;
               end if;
            end if;
            declare
               R : constant U.Output :=
                 U.Propagate
                   (Plain,
                    Ins,
                    U.Usable_Gradient (Ins, Gradient),
                    Correlation);
            begin
               if Len > 0 and then Moved > 0 and then R.Ok then
                  return
                    U.With_Near_Limit
                      (R, Ins (Moving (1)).Name (1 .. Ins (Moving (1)).Last));
               end if;
               return R;
            end;
         end Make;
      begin
         for I in 1 .. 5 loop
            if Std (I) > 0.0 then
               Moved := Moved + 1;
               Moving (Moved) := I;
            end if;
         end loop;
         for C in 0 .. 2**Moved - 1 loop
            declare
               P  : Count_Pair;
               Ok : Boolean;
               Pt : U.Real_Array := Raw;
            begin
               for K in 1 .. Moved loop
                  Pt (Moving (K)) :=
                    Pt (Moving (K))
                    + (if (C / 2**(K - 1)) mod 2 = 1
                       then 2.0 * Std (Moving (K))
                       else -2.0 * Std (Moving (K)));
               end loop;
               P := Landing_Counts (Pt, Ok);
               if Ok and then (P.N /= Pair.N or else P.G /= Pair.G) then
                  declare
                     Seen : Boolean := False;
                  begin
                     for S in 1 .. Len loop
                        if Sides (S).N = P.N and then Sides (S).G = P.G then
                           Seen := True;
                        end if;
                     end loop;
                     if not Seen then
                        Len := Len + 1;
                        Sides (Len) := P;
                     end if;
                  end;
               end if;
            end;
         end loop;
         return
           (Ok             => True,
            Risers         => V.Risers,
            Flights        => V.Flights,
            Riser          => Make (1, V.Riser),
            Landing_Height => Make (2, V.Landing_Height),
            Total_Run      => Make (3, V.Total_Run));
      end;
   end Stair_Landings;
end Ricemath_Arch_Geom.Expansion;
