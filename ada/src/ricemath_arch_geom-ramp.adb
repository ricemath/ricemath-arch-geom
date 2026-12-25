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
   function Sigma
     (Gradient : U.Real_Array; Std : U.Real_Array; C : U.Matrix) return Real;

   function Sigma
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
      return Sqrt (Maximum (V, 0.0));
   end Sigma;

   function Ramp_Layout
     (Total_Rise, Max_Slope, Max_Run_Rise, Landing : U.Measured)
      return Measured_Layout
   is (Ramp_Layout
         (Total_Rise, Max_Slope, Max_Run_Rise, Landing, U.Identity (4)));

   function Ramp_Layout
     (Total_Rise, Max_Slope, Max_Run_Rise, Landing : U.Measured;
      Correlation                                  : U.Matrix)
      return Measured_Layout
   is
      X : constant Layout_Result :=
        Ramp_Layout
          (Total_Rise.Value,
           Max_Slope.Value,
           Max_Run_Rise.Value,
           Landing.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         V      : constant Layout := X.Value;
         Rise   : constant Real := Total_Rise.Value;
         Lim    : constant Real := Max_Run_Rise.Value;
         Sl     : constant Real := Max_Slope.Value;
         N      : constant Real := Real (V.Runs);
         Ins    : constant U.Input_Array :=
           [U.Make_Input ("total_rise", Total_Rise, 0.0, Infinity),
            U.Make_Input ("max_slope", Max_Slope, 0.0, Infinity),
            U.Make_Input ("max_run_rise", Max_Run_Rise, 0.0, Infinity),
            U.Make_Input ("landing", Landing, 0.0, Infinity)];
         Std    : constant U.Real_Array :=
           [Total_Rise.Std_Dev,
            Max_Slope.Std_Dev,
            Max_Run_Rise.Std_Dev,
            Landing.Std_Dev];
         Q      : constant Real := Rise / Lim;
         Spread : constant Real :=
           2.0
           * Sigma
               ([1.0 / Lim, 0.0, -Rise / (Lim * Lim), 0.0], Std, Correlation);
         Seam   : constant Boolean :=
           Maximum (Ceil (Q - Spread), 1.0)
           /= Maximum (Ceil (Q + Spread), 1.0);
         DRR    : constant U.Real_Array := [1.0 / N, 0.0, 0.0, 0.0];
         DRL    : constant U.Real_Array :=
           [1.0 / (N * Sl), -V.Run_Length / Sl, 0.0, 0.0];
         H      : constant Real := V.Slope_Length;
         DSL    : constant U.Real_Array :=
           [(V.Run_Length * DRL (1) + V.Run_Rise * DRR (1)) / H,
            (V.Run_Length * DRL (2)) / H,
            0.0,
            0.0];
         DTL    : constant U.Real_Array :=
           [N * DRL (1), N * DRL (2), 0.0, N - 1.0];
         DAN    : constant U.Real_Array :=
           [0.0, 1.0 / (1.0 + Sl * Sl), 0.0, 0.0];
         Gone   : constant String :=
           "run count changes within two standard deviations of "
           & "total_rise / max_run_rise";
         function Pick (Value : Real; G : U.Real_Array) return U.Output
         is (if Seam
             then U.Unavailable_Output (Value, 4, Gone)
             else
               U.Propagate
                 (Value, Ins, U.Usable_Gradient (Ins, G), Correlation));
      begin
         return
           (Ok           => True,
            Runs         => V.Runs,
            Run_Rise     => Pick (V.Run_Rise, DRR),
            Run_Length   => Pick (V.Run_Length, DRL),
            Slope_Length => Pick (V.Slope_Length, DSL),
            Total_Length => Pick (V.Total_Length, DTL),
            Angle        =>
              U.Propagate
                (V.Angle, Ins, U.Usable_Gradient (Ins, DAN), Correlation));
      end;
   end Ramp_Layout;

   function Curved_Ramp_Slopes
     (Rise, Turn, Centre_Radius, Width : U.Measured) return Measured_Curved
   is (Curved_Ramp_Slopes (Rise, Turn, Centre_Radius, Width, U.Identity (4)));

   function Curved_Ramp_Slopes
     (Rise, Turn, Centre_Radius, Width : U.Measured; Correlation : U.Matrix)
      return Measured_Curved
   is
      X : constant Curved_Result :=
        Curved_Ramp_Slopes
          (Rise.Value, Turn.Value, Centre_Radius.Value, Width.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         V    : constant T.Curved_Ramp_Slopes := X.Value;
         Rs   : constant Real := Rise.Value;
         Tn   : constant Real := Turn.Value;
         R    : constant Real := Centre_Radius.Value;
         W    : constant Real := Width.Value;
         Q    : constant Real := Rs / Tn;
         RI   : constant Real := R - W * 0.5;
         RO   : constant Real := R + W * 0.5;
         Ins  : constant U.Input_Array :=
           [U.Make_Input ("rise", Rise, 0.0, Infinity),
            U.Make_Input ("turn", Turn, 0.0, Infinity),
            U.Make_Input ("centre_radius", Centre_Radius, 0.0, Infinity),
            U.Make_Input ("width", Width, 0.0, Infinity)];
         Std  : constant U.Real_Array :=
           [Rise.Std_Dev, Turn.Std_Dev, Centre_Radius.Std_Dev, Width.Std_Dev];
         Near : constant Boolean :=
           RI <= 2.0 * Sigma ([0.0, 0.0, 1.0, -0.5], Std, Correlation);
         L    : constant Real := Hypot (R * Tn, Rs);
         function One (Value : Real; G : U.Real_Array) return U.Output;

         function One (Value : Real; G : U.Real_Array) return U.Output is
            O : constant U.Output :=
              U.Propagate
                (Value, Ins, U.Usable_Gradient (Ins, G), Correlation);
         begin
            return
              (if Near and then O.Ok
               then U.With_Near_Limit (O, "width")
               else O);
         end One;
      begin
         return
           (Ok            => True,
            Inner         =>
              One
                (V.Inner,
                 [1.0 / (Tn * RI),
                  -Q / (Tn * RI),
                  -Q / (RI * RI),
                  Q / (2.0 * RI * RI)]),
            Centre        =>
              One
                (V.Centre, [1.0 / (Tn * R), -Q / (Tn * R), -Q / (R * R), 0.0]),
            Outer         =>
              One
                (V.Outer,
                 [1.0 / (Tn * RO),
                  -Q / (Tn * RO),
                  -Q / (RO * RO),
                  -Q / (2.0 * RO * RO)]),
            Centre_Length =>
              One
                (V.Centre_Length,
                 [Rs / L, R * R * Tn / L, R * Tn * Tn / L, 0.0]));
      end;
   end Curved_Ramp_Slopes;
end Ricemath_Arch_Geom.Ramp;
