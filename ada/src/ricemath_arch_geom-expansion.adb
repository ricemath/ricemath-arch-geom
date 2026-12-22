package body Ricemath_Arch_Geom.Expansion is
   use F;
   function Winder_Tread
     (Angle, Inner_Distance, Stair_Width, Walkline_Distance : Real)
      return Winder_Results.Result
   is
      E : Error := Check_Input (No_Error, "angle", Angle);
      V : Winder_Tread_Value;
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
      V := (2.0 * Inner_Distance * Tangent,
            2.0 * (Inner_Distance + Walkline_Distance) * Tangent,
            2.0 * (Inner_Distance + Stair_Width) * Tangent,
            Tangent * Stair_Width * (2.0 * Inner_Distance + Stair_Width));
      return
        (if All_Finite ([V.Narrow_Width, V.Walkline_Width, V.Wide_Width, V.Area])
         then (True, V) else (False, Not_Finite_Error));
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
      return (if All_Finite ([V.Vertical, V.Normal]) then (True, V)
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
      return (if Is_Finite (V) then (True, V)
              else (False, Not_Finite_Error));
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
      return (if Is_Finite (V) then (True, V)
              else (False, Not_Finite_Error));
   end Headroom_Opening_Start;

   function Stair_Landings
     (Total_Rise, Max_Riser, Max_Flight_Rise, Tread_Depth, Landing_Depth : Real)
      return Landing_Results.Result
   is
      E : Error := Check_Input (No_Error, "total_rise", Total_Rise);
      N, G : Real;
      C, D : Count_Result;
      V : Landing_Layout;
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
         return (False, Invalid
           ("max_riser", "gives more than 16 777 216 risers"));
      elsif not D.Valid then
         return (False, Invalid
           ("max_flight_rise", "gives more than 16 777 216 flights"));
      elsif D.Value > C.Value then
         return (False, Invalid
           ("max_flight_rise", "gives a flight with no riser"));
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
         then (True, V) else (False, Not_Finite_Error));
   end Stair_Landings;

   type Vector is record
      X, Y, Z : Real;
   end record;
   function Angle (U, V : Vector) return Real is
      C : constant Vector :=
        (U.Y * V.Z - U.Z * V.Y, U.Z * V.X - U.X * V.Z,
         U.X * V.Y - U.Y * V.X);
   begin
      return Atan2 (Hypot (Hypot (C.X, C.Y), C.Z),
                    U.X * V.X + U.Y * V.Y + U.Z * V.Z);
   end Angle;

   function Rafter_Cuts (Pitch_A, Pitch_B : Real) return Cut_Results.Result is
      E : Error := Check_Input (No_Error, "pitch_a", Pitch_A);
      D, N : Vector;
      V : Rafter_Cut_Angles;
   begin
      E := Check_Input (E, "pitch_b", Pitch_B);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      D := (Pitch_A, Pitch_B, Pitch_A * Pitch_B);
      N := (-(Pitch_A * Pitch_A * Pitch_B),
            -(Pitch_A * Pitch_B * Pitch_B),
            Pitch_A * Pitch_A + Pitch_B * Pitch_B);
      V := (Angle (N, (0.0, -Pitch_A, 1.0)),
            Angle (N, (-Pitch_B, 0.0, 1.0)),
            Half_Pi - Angle ((0.0, 1.0, Pitch_A), D),
            Half_Pi - Angle ((1.0, 0.0, Pitch_B), D));
      return
        (if All_Finite ([V.Backing_A, V.Backing_B, V.Side_Cut_A, V.Side_Cut_B])
         then (True, V) else (False, Not_Finite_Error));
   end Rafter_Cuts;

   procedure Hip_Roof_Framing
     (Length, Width, Pitch, Spacing : Real;
      Output : in out Rafter_Groups; Result : out Buffer_Result)
   is
      E : Error := Check_Input (No_Error, "length", Length);
      Steps, Half_Width, Top, K, X, Slope, Common_Length, Hip_Length : Real;
      Commons, Jacks, Needed : Natural := 0;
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
         Result.Failure := Invalid
           ("spacing", "too small: over 1000000 spacings fit");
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
