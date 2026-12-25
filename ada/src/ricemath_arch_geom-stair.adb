package body Ricemath_Arch_Geom.Stair is
   use F;
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   Too_Many : constant String := "gives more than 16 777 216 risers";
   function Stair_Layout
     (Total_Rise, Max_Riser, Tread : Real) return Layout_Result
   is
      E     : Error := No_Error;
      N, Tn : Real;
      C, Ct : Count_Result;
      V     : Layout;
   begin
      E := Check_Input (E, "total_rise", Total_Rise);
      E := Check_Input (E, "max_riser", Max_Riser);
      E := Check_Input (E, "tread", Tread);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      N := Maximum (Ceil (Total_Rise / Max_Riser), 1.0);
      C := To_Count (N);
      if not C.Valid then
         return (False, Invalid ("max_riser", Too_Many));
      end if;
      V.Riser := Total_Rise / N;
      Tn := N - 1.0;
      Ct := To_Count (Tn);
      if not Ct.Valid then
         return (False, Invalid ("max_riser", Too_Many));
      end if;
      V.Risers := C.Value;
      V.Treads := Ct.Value;
      V.Total_Run := Tn * Tread;
      V.Angle := Atan2 (V.Riser, Tread);
      V.Nosing := Tn * Hypot (V.Riser, Tread);
      V.Step_Sum := 2.0 * V.Riser + Tread;
      return
        (if All_Finite ([V.Riser, V.Total_Run, V.Angle, V.Nosing, V.Step_Sum])
         then (True, V)
         else (False, Not_Finite_Error));
   end Stair_Layout;
   function Range_Error
     (E : Error; Min_Name, Max_Name : String; Min, Max : Real) return Error;
   function Range_Error
     (E : Error; Min_Name, Max_Name : String; Min, Max : Real) return Error
   is
      R : Error := Check_Input (E, Min_Name, Min, Nonnegative => True);
   begin
      R := Check_Input (R, Max_Name, Max, Nonnegative => True);
      if R.Kind = Ok and then Max < Min then
         R := Invalid (Max_Name, "must not be less than the min");
      end if;
      return R;
   end Range_Error;
   function Stair_Check (Riser, Tread : Real; Lim : Limits) return Check_Result
   is
      E : Error := No_Error;
      S : Real;
   begin
      E := Check_Input (E, "riser", Riser);
      E := Check_Input (E, "tread", Tread);
      E :=
        Range_Error
          (E, "riser_min", "riser_max", Lim.Riser_Min, Lim.Riser_Max);
      E :=
        Range_Error
          (E, "tread_min", "tread_max", Lim.Tread_Min, Lim.Tread_Max);
      E :=
        Range_Error
          (E,
           "step_sum_min",
           "step_sum_max",
           Lim.Step_Sum_Min,
           Lim.Step_Sum_Max);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      S := 2.0 * Riser + Tread;
      return
        (True,
         (Lim.Riser_Min <= Riser and then Riser <= Lim.Riser_Max,
          Lim.Tread_Min <= Tread and then Tread <= Lim.Tread_Max,
          Lim.Step_Sum_Min <= S and then S <= Lim.Step_Sum_Max));
   end Stair_Check;
   function Spiral_Stair_Layout
     (Total_Rise, Max_Riser, Turn, Walkline_Radius : Real) return Spiral_Result
   is
      E     : Error := No_Error;
      N, Tn : Real;
      C, Ct : Count_Result;
      V     : Spiral;
   begin
      E := Check_Input (E, "total_rise", Total_Rise);
      E := Check_Input (E, "max_riser", Max_Riser);
      E := Check_Input (E, "turn", Turn);
      E := Check_Input (E, "walkline_radius", Walkline_Radius);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      N := Maximum (Ceil (Total_Rise / Max_Riser), 1.0);
      C := To_Count (N);
      if not C.Valid then
         return (False, Invalid ("max_riser", Too_Many));
      end if;
      Tn := N - 1.0;
      if Tn < 1.0 then
         return
           (False, Invalid ("max_riser", "gives one riser with no tread"));
      end if;
      Ct := To_Count (Tn);
      if not Ct.Valid then
         return (False, Invalid ("max_riser", Too_Many));
      end if;
      V.Risers := C.Value;
      V.Treads := Ct.Value;
      V.Riser := Total_Rise / N;
      V.Tread_Angle := Turn / Tn;
      V.Walkline_Tread := Walkline_Radius * V.Tread_Angle;
      V.Walkline_Angle := Atan2 (V.Riser, V.Walkline_Tread);
      V.Rise_Per_Turn := V.Riser * (Tau / V.Tread_Angle);
      return
        (if All_Finite
              ([V.Riser,
                V.Tread_Angle,
                V.Walkline_Tread,
                V.Walkline_Angle,
                V.Rise_Per_Turn])
         then (True, V)
         else (False, Not_Finite_Error));
   end Spiral_Stair_Layout;
   function Seam_Between (Q, Spread : Real) return Boolean;

   function Seam_Between (Q, Spread : Real) return Boolean
   is (Maximum (Ceil (Q - Spread), 1.0) /= Maximum (Ceil (Q + Spread), 1.0));

   function Spread_Of
     (Gradient : U.Real_Array; Std : U.Real_Array; C : U.Matrix) return Real;

   function Spread_Of
     (Gradient : U.Real_Array; Std : U.Real_Array; C : U.Matrix) return Real
   is
      V : Real := 0.0;
   begin
      for I in Gradient'Range loop
         for J in Gradient'Range loop
            V :=
              V + Gradient (I) * Std (I) * C (I, J) * Std (J) * Gradient (J);
         end loop;
      end loop;
      return 2.0 * Sqrt (Maximum (V, 0.0));
   end Spread_Of;

   Seam_Text : constant String :=
     "riser count changes within two standard deviations of "
     & "total_rise / max_riser";

   function Stair_Layout
     (Total_Rise, Max_Riser, Tread : U.Measured) return Measured_Layout
   is (Stair_Layout (Total_Rise, Max_Riser, Tread, U.Identity (3)));

   function Stair_Layout
     (Total_Rise, Max_Riser, Tread : U.Measured; Correlation : U.Matrix)
      return Measured_Layout
   is
      X : constant Layout_Result :=
        Stair_Layout (Total_Rise.Value, Max_Riser.Value, Tread.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         V    : constant Layout := X.Value;
         N    : constant Real := Real (V.Risers);
         Tn   : constant Real := N - 1.0;
         Ri   : constant Real := V.Riser;
         Run  : constant Real := Tread.Value;
         H    : constant Real := Hypot (Ri, Run);
         H2   : constant Real := Ri * Ri + Run * Run;
         Ins  : constant U.Input_Array :=
           [U.Make_Input ("total_rise", Total_Rise, 0.0, Infinity),
            U.Make_Input ("max_riser", Max_Riser, 0.0, Infinity),
            U.Make_Input ("tread", Tread, 0.0, Infinity)];
         Std  : constant U.Real_Array :=
           [Total_Rise.Std_Dev, Max_Riser.Std_Dev, Tread.Std_Dev];
         Q    : constant Real := Total_Rise.Value / Max_Riser.Value;
         Seam : constant Boolean :=
           Seam_Between
             (Q,
              Spread_Of
                ([1.0 / Max_Riser.Value,
                  -Total_Rise.Value / (Max_Riser.Value * Max_Riser.Value),
                  0.0],
                 Std,
                 Correlation));
         function Pick (Value : Real; G : U.Real_Array) return U.Output
         is (if Seam
             then U.Unavailable_Output (Value, 3, Seam_Text)
             else
               U.Propagate
                 (Value, Ins, U.Usable_Gradient (Ins, G), Correlation));
      begin
         return
           (Ok          => True,
            Risers      => V.Risers,
            Treads      => V.Treads,
            Riser       => Pick (V.Riser, [1.0 / N, 0.0, 0.0]),
            Total_Run   => Pick (V.Total_Run, [0.0, 0.0, Tn]),
            Angle       => Pick (V.Angle, [Run / H2 / N, 0.0, -Ri / H2]),
            Nosing_Line =>
              Pick (V.Nosing, [Tn * Ri / H / N, 0.0, Tn * Run / H]),
            Step_Sum    => Pick (V.Step_Sum, [2.0 / N, 0.0, 1.0]));
      end;
   end Stair_Layout;

   function Spiral_Stair_Layout
     (Total_Rise, Max_Riser, Turn, Walkline_Radius : U.Measured)
      return Measured_Spiral
   is (Spiral_Stair_Layout
         (Total_Rise, Max_Riser, Turn, Walkline_Radius, U.Identity (4)));

   function Spiral_Stair_Layout
     (Total_Rise, Max_Riser, Turn, Walkline_Radius : U.Measured;
      Correlation                                  : U.Matrix)
      return Measured_Spiral
   is
      X : constant Spiral_Result :=
        Spiral_Stair_Layout
          (Total_Rise.Value,
           Max_Riser.Value,
           Turn.Value,
           Walkline_Radius.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         V    : constant Spiral := X.Value;
         N    : constant Real := Real (V.Risers);
         Tn   : constant Real := N - 1.0;
         Ri   : constant Real := V.Riser;
         Rad  : constant Real := Walkline_Radius.Value;
         Ta   : constant Real := V.Tread_Angle;
         W    : constant Real := V.Walkline_Tread;
         H2   : constant Real := Ri * Ri + W * W;
         Ins  : constant U.Input_Array :=
           [U.Make_Input ("total_rise", Total_Rise, 0.0, Infinity),
            U.Make_Input ("max_riser", Max_Riser, 0.0, Infinity),
            U.Make_Input ("turn", Turn, 0.0, Infinity),
            U.Make_Input ("walkline_radius", Walkline_Radius, 0.0, Infinity)];
         Std  : constant U.Real_Array :=
           [Total_Rise.Std_Dev,
            Max_Riser.Std_Dev,
            Turn.Std_Dev,
            Walkline_Radius.Std_Dev];
         Q    : constant Real := Total_Rise.Value / Max_Riser.Value;
         Seam : constant Boolean :=
           Seam_Between
             (Q,
              Spread_Of
                ([1.0 / Max_Riser.Value,
                  -Total_Rise.Value / (Max_Riser.Value * Max_Riser.Value),
                  0.0,
                  0.0],
                 Std,
                 Correlation));
         function Pick (Value : Real; G : U.Real_Array) return U.Output
         is (if Seam
             then U.Unavailable_Output (Value, 4, Seam_Text)
             else
               U.Propagate
                 (Value, Ins, U.Usable_Gradient (Ins, G), Correlation));
      begin
         return
           (Ok             => True,
            Risers         => V.Risers,
            Treads         => V.Treads,
            Riser          => Pick (V.Riser, [1.0 / N, 0.0, 0.0, 0.0]),
            Tread_Angle    => Pick (Ta, [0.0, 0.0, 1.0 / Tn, 0.0]),
            Walkline_Tread => Pick (W, [0.0, 0.0, Rad / Tn, Ta]),
            Walkline_Angle =>
              Pick
                (V.Walkline_Angle,
                 [W / H2 / N, 0.0, -Ri / H2 * Rad / Tn, -Ri / H2 * Ta]),
            Rise_Per_Turn  =>
              Pick
                (V.Rise_Per_Turn,
                 [Tau / Ta / N, 0.0, -Ri * Tau / (Ta * Ta) / Tn, 0.0]));
      end;
   end Spiral_Stair_Layout;
end Ricemath_Arch_Geom.Stair;
