generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Ramp with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   type Layout is record
      Runs                                                    : Natural := 0;
      Run_Rise, Run_Length, Slope_Length, Total_Length, Angle : Real := 0.0;
   end record;
   subtype Check is T.Ramp_Check;
   subtype Curved_Slopes is T.Curved_Ramp_Slopes;
   package Layout_Result_Type is new Generic_Result (Layout);
   subtype Layout_Result is Layout_Result_Type.Result;
   package Check_Result_Type is new Generic_Result (Check);
   subtype Check_Result is Check_Result_Type.Result;
   package Curved_Result_Type is new Generic_Result (Curved_Slopes);
   subtype Curved_Result is Curved_Result_Type.Result;
   function Ramp_Layout
     (Total_Rise, Max_Slope, Max_Run_Rise, Landing : Real)
      return Layout_Result;
   --  n=max(ceil(total_rise/max_run_rise),1); r=total_rise/n; l=r/max_slope.
   --  Lengths: r,l,hypot(l,r),n*l+(n-1)*landing; angle=atan(max_slope), radians.
   --  Invalid_Input: inputs in order (>0, landing >=0), count >2^24; Not_Finite: overflow.
   function Ramp_Check
     (Rise, Run, Max_Slope, Max_Run_Rise : Real) return Check_Result;
   --  rise/run <= max_slope and rise <= max_run_rise; lengths in one unit.
   --  Invalid_Input: nonpositive or nonfinite inputs, checked in order.
   function All_Ok (V : Check) return Boolean;
   --  Formula: slope_ok and rise_ok. Units: none. Errors: none.
   function Curved_Ramp_Slopes
     (Rise, Turn, Centre_Radius, Width : Real) return Curved_Result;
   --  q=rise/turn; slopes=q/(radius +/- width/2),q/radius; length=hypot(radius*turn,rise).
   --  Lengths share units; turn is radians. Invalid_Input: inputs in order (>0),
   --  width >=2*centre_radius. Not_Finite: overflow.
   function Resultant_Slope (Running, Cross : Real) return T.Result;
   --  hypot(running,cross), unitless. Invalid_Input: nonfinite inputs in order;
   --  Not_Finite: overflow.
end Ricemath_Arch_Geom.Ramp;
