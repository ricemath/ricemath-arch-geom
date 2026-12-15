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
   type Layout_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Layout;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   type Check_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Check;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   type Curved_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Curved_Slopes;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;

   function Ramp_Layout
     (Total_Rise, Max_Slope, Max_Run_Rise, Landing : Real)
      return Layout_Result;
   --  Formula: n=max(ceil(total_rise/max_run_rise),1), r=total_rise/n,
   --  l=r/max_slope, slope=hypot(l,r), total=n*l+(n-1)*landing,
   --  angle=atan(max_slope). Units: lengths in one unit, angle in radians.
   --  Errors: Invalid_Input for positive finite total_rise, max_slope,
   --  max_run_rise, then nonnegative finite landing, checked in that order;
   --  max_run_rise for count > 2^24; Not_Finite for a nonfinite result.

   function Ramp_Check
     (Rise, Run, Max_Slope, Max_Run_Rise : Real) return Check_Result;
   --  Formula: rise/run <= max_slope, rise <= max_run_rise.
   --  Units: lengths in one unit; slopes and flags are unitless.
   --  Errors: Invalid_Input for nonpositive or nonfinite rise, run,
   --  max_slope, max_run_rise, checked in that order.

   function All_Ok (V : Check) return Boolean;
   --  Formula: slope_ok and rise_ok. Units: none. Errors: none.

   function Curved_Ramp_Slopes
     (Rise, Turn, Centre_Radius, Width : Real) return Curved_Result;
   --  Formula: q=rise/turn; slopes=q/(radius-width/2), q/radius,
   --  q/(radius+width/2); length=hypot(radius*turn,rise).
   --  Units: lengths in one unit, turn in radians, slopes unitless.
   --  Errors: Invalid_Input for positive finite rise, turn, centre_radius,
   --  width in order, then width >= 2*centre_radius; Not_Finite on overflow.

   function Resultant_Slope (Running, Cross : Real) return T.Result;
   --  Formula: hypot(running,cross). Units: slopes are unitless.
   --  Errors: Invalid_Input for nonfinite running, then cross;
   --  Not_Finite for a nonfinite result.
end Ricemath_Arch_Geom.Ramp;
