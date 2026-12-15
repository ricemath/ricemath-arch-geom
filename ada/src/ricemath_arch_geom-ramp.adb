package body Ricemath_Arch_Geom.Ramp
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   type Reals is array (Positive range <>) of Real;
   procedure Check_Input
     (E           : in out Error;
      Name        : String;
      V           : Real;
      Nonnegative : Boolean := False;
      Finite_Only : Boolean := False);
   procedure Check_Input
     (E           : in out Error;
      Name        : String;
      V           : Real;
      Nonnegative : Boolean := False;
      Finite_Only : Boolean := False) is
   begin
      if E.Kind /= Ok then
         return;
      elsif not F.Is_Finite (V) then
         E := Invalid (Name, "must be finite");
      elsif not Finite_Only then
         if Nonnegative and then V < 0.0 then
            E := Invalid (Name, "must be finite and not negative");
         elsif not Nonnegative and then V <= 0.0 then
            E := Invalid (Name, "must be finite and greater than 0");
         end if;
      end if;
   end Check_Input;
   function Finite (V : Real) return T.Result
   is (if F.Is_Finite (V) then T.Success (V) else T.Failed (Not_Finite_Error));
   function Ramp_Layout
     (Total_Rise, Max_Slope, Max_Run_Rise, Landing : Real) return Layout_Result
   is
      E     : Error := No_Error;
      N     : Real;
      Count : F.Count_Result;
      V     : Layout;
   begin
      Check_Input (E, "total_rise", Total_Rise);
      Check_Input (E, "max_slope", Max_Slope);
      Check_Input (E, "max_run_rise", Max_Run_Rise);
      Check_Input (E, "landing", Landing, Nonnegative => True);
      if E.Kind /= Ok then
         return (Ok => False, Failure => E);
      end if;
      N := F.Maximum (F.Ceil (Total_Rise / Max_Run_Rise), 1.0);
      Count := F.To_Count (N);
      if not Count.Valid then
         return
           (Ok      => False,
            Failure =>
              Invalid ("max_run_rise", "gives more than 16 777 216 runs"));
      end if;
      V.Runs := Count.Value;
      V.Run_Rise := Total_Rise / N;
      V.Run_Length := V.Run_Rise / Max_Slope;
      V.Slope_Length := F.Hypot (V.Run_Length, V.Run_Rise);
      V.Total_Length := N * V.Run_Length + (N - 1.0) * Landing;
      V.Angle := F.Atan (Max_Slope);
      for X of
        Reals'
          ([V.Run_Rise, V.Run_Length, V.Slope_Length, V.Total_Length, V.Angle])
      loop
         if not F.Is_Finite (X) then
            return (Ok => False, Failure => Not_Finite_Error);
         end if;
      end loop;
      return (Ok => True, Value => V);
   end Ramp_Layout;
   function Ramp_Check
     (Rise, Run, Max_Slope, Max_Run_Rise : Real) return Check_Result
   is
      E : Error := No_Error;
   begin
      Check_Input (E, "rise", Rise);
      Check_Input (E, "run", Run);
      Check_Input (E, "max_slope", Max_Slope);
      Check_Input (E, "max_run_rise", Max_Run_Rise);
      if E.Kind /= Ok then
         return (Ok => False, Failure => E);
      end if;
      return
        (Ok => True, Value => (Rise / Run <= Max_Slope, Rise <= Max_Run_Rise));
   end Ramp_Check;
   function All_Ok (V : Check) return Boolean
   is (V.Slope_Ok and then V.Rise_Ok);
   function Curved_Ramp_Slopes
     (Rise, Turn, Centre_Radius, Width : Real) return Curved_Result
   is
      E                             : Error := No_Error;
      Inner_Radius, Outer_Radius, Q : Real;
      V                             : Curved_Slopes;
   begin
      Check_Input (E, "rise", Rise);
      Check_Input (E, "turn", Turn);
      Check_Input (E, "centre_radius", Centre_Radius);
      Check_Input (E, "width", Width);
      if E.Kind /= Ok then
         return (Ok => False, Failure => E);
      end if;
      if Width >= 2.0 * Centre_Radius then
         return
           (Ok      => False,
            Failure =>
              Invalid ("width", "must be less than twice centre_radius"));
      end if;
      Inner_Radius := Centre_Radius - Width * 0.5;
      Outer_Radius := Centre_Radius + Width * 0.5;
      Q := Rise / Turn;
      V :=
        (Q / Inner_Radius,
         Q / Centre_Radius,
         Q / Outer_Radius,
         F.Hypot (Centre_Radius * Turn, Rise));
      for X of Reals'([V.Inner, V.Centre, V.Outer, V.Centre_Length]) loop
         if not F.Is_Finite (X) then
            return (Ok => False, Failure => Not_Finite_Error);
         end if;
      end loop;
      return (Ok => True, Value => V);
   end Curved_Ramp_Slopes;
   function Resultant_Slope (Running, Cross : Real) return T.Result is
      E : Error := No_Error;
   begin
      Check_Input (E, "running", Running, Finite_Only => True);
      Check_Input (E, "cross", Cross, Finite_Only => True);
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      return Finite (F.Hypot (Running, Cross));
   end Resultant_Slope;
end Ricemath_Arch_Geom.Ramp;
