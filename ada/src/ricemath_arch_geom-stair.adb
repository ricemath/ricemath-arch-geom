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
   --  First limit error of one min/max pair, after the error E.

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
end Ricemath_Arch_Geom.Stair;
