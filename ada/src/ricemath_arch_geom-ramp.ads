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
   --  Inputs must be finite. Invalid_Input names the first bad argument.
   --  Not_Finite means result overflow. Lengths share caller units.
   function Ramp_Layout
     (Total_Rise, Max_Slope, Max_Run_Rise, Landing : Real)
      return Layout_Result;
   --  n=max(ceil(total_rise/max_run_rise),1), r=total_rise/n, l=r/max_slope;
   --  hypot(l,r), n*l+(n-1)*landing, atan(max_slope) in radians.
   --  Errors: inputs >0 except landing >=0; n>2^24 names max_run_rise.
   function Ramp_Check
     (Rise, Run, Max_Slope, Max_Run_Rise : Real) return Check_Result;
   --  Unitless flags: rise/run<=max_slope, rise<=max_run_rise.
   --  Errors: inputs must be >0.
   function All_Ok (V : Check) return Boolean
   is (V.Slope_Ok and then V.Rise_Ok);
   --  Unitless conjunction; no errors.
   function Curved_Ramp_Slopes
     (Rise, Turn, Centre_Radius, Width : Real) return Curved_Result;
   --  q=rise/turn; slopes=q/(radius +/- width/2), q/radius;
   --  length=hypot(radius*turn,rise). Turn is radians; slopes unitless.
   --  Errors: inputs >0, then width <2*centre_radius.
   function Resultant_Slope (Running, Cross : Real) return T.Result;
   --  hypot(running,cross), unitless. Errors: nonfinite inputs or overflow.
end Ricemath_Arch_Geom.Ramp;
