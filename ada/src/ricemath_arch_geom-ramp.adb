package body Ricemath_Arch_Geom.Ramp is
   use F;
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   function Finite (V : Real) return T.Result
   is (if Is_Finite (V) then T.Success (V) else T.Failed (Not_Finite_Error));
   function Ramp_Layout
     (Total_Rise, Max_Slope, Max_Run_Rise, Landing : Real) return Layout_Result
   is
      E     : Error := No_Error;
      N     : Real;
      Count : Count_Result;
      V     : Layout;
   begin
      E := Check_Input (E, "total_rise", Total_Rise);
      E := Check_Input (E, "max_slope", Max_Slope);
      E := Check_Input (E, "max_run_rise", Max_Run_Rise);
      E := Check_Input (E, "landing", Landing, Nonnegative => True);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      N := Maximum (Ceil (Total_Rise / Max_Run_Rise), 1.0);
      Count := To_Count (N);
      if not Count.Valid then
         return
           (False,
            Invalid ("max_run_rise", "gives more than 16 777 216 runs"));
      end if;
      V.Runs := Count.Value;
      V.Run_Rise := Total_Rise / N;
      V.Run_Length := V.Run_Rise / Max_Slope;
      V.Slope_Length := Hypot (V.Run_Length, V.Run_Rise);
      V.Total_Length := N * V.Run_Length + (N - 1.0) * Landing;
      V.Angle := Atan (Max_Slope);
      return
        (if All_Finite
              ([V.Run_Rise,
                V.Run_Length,
                V.Slope_Length,
                V.Total_Length,
                V.Angle])
         then (True, V)
         else (False, Not_Finite_Error));
   end Ramp_Layout;
   function Ramp_Check
     (Rise, Run, Max_Slope, Max_Run_Rise : Real) return Check_Result
   is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "rise", Rise);
      E := Check_Input (E, "run", Run);
      E := Check_Input (E, "max_slope", Max_Slope);
      E := Check_Input (E, "max_run_rise", Max_Run_Rise);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return (True, (Rise / Run <= Max_Slope, Rise <= Max_Run_Rise));
   end Ramp_Check;
   function Curved_Ramp_Slopes
     (Rise, Turn, Centre_Radius, Width : Real) return Curved_Result
   is
      E                             : Error := No_Error;
      Inner_Radius, Outer_Radius, Q : Real;
      V                             : T.Curved_Ramp_Slopes;
   begin
      E := Check_Input (E, "rise", Rise);
      E := Check_Input (E, "turn", Turn);
      E := Check_Input (E, "centre_radius", Centre_Radius);
      E := Check_Input (E, "width", Width);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      if Width >= 2.0 * Centre_Radius then
         return
           (False, Invalid ("width", "must be less than twice centre_radius"));
      end if;
      Inner_Radius := Centre_Radius - Width * 0.5;
      Outer_Radius := Centre_Radius + Width * 0.5;
      Q := Rise / Turn;
      V :=
        (Q / Inner_Radius,
         Q / Centre_Radius,
         Q / Outer_Radius,
         Hypot (Centre_Radius * Turn, Rise));
      return
        (if All_Finite ([V.Inner, V.Centre, V.Outer, V.Centre_Length])
         then (True, V)
         else (False, Not_Finite_Error));
   end Curved_Ramp_Slopes;
   function Resultant_Slope (Running, Cross : Real) return T.Result is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "running", Running, Finite_Only => True);
      E := Check_Input (E, "cross", Cross, Finite_Only => True);
      return
        (if E.Kind /= Ok
         then T.Failed (E)
         else Finite (Hypot (Running, Cross)));
   end Resultant_Slope;

   function Resultant_Slope (Running, Cross : U.Measured) return U.Output
   is (Resultant_Slope (Running, Cross, U.Identity (2)));

   function Resultant_Slope
     (Running, Cross : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result := Resultant_Slope (Running.Value, Cross.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         H      : constant Real := X.Value;
         Spread : constant Real := Hypot (Running.Std_Dev, Cross.Std_Dev);
         Ins    : constant U.Input_Array :=
           [U.Make_Input ("running", Running, -Infinity, Infinity),
            U.Make_Input ("cross", Cross, -Infinity, Infinity)];
      begin
         if Spread > 0.0
           and then (Is_Nan (Spread)
                     or else Is_Nan (H)
                     or else H = 0.0
                     or else H <= 2.0 * Spread)
         then
            return
              U.Unavailable_Output
                (H,
                 2,
                 "slope of `running` and `cross` depends on direction "
                 & "at the origin");
         end if;
         return
           U.Propagate
             (H,
              Ins,
              U.Usable_Gradient (Ins, [Running.Value / H, Cross.Value / H]),
              Correlation);
      end;
   end Resultant_Slope;
end Ricemath_Arch_Geom.Ramp;
