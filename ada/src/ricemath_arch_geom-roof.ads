generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Roof with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   type Hip is record
      Plan_Length, Length, Pitch, Plan_Angle, Dihedral : Real := 0.0;
   end record;
   type Hip_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Hip;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;

   function Hip_Valley (Rise, Pitch_A, Pitch_B : Real) return Hip_Result;
   --  Formula: ra=rise/pitch_a, rb=rise/pitch_b, plan=hypot(ra,rb),
   --  length=hypot(plan,rise), pitch=rise/plan, angle=atan2(pitch_b,pitch_a),
   --  dihedral=atan(hypot(hypot(pitch_a,pitch_b),pitch_a*pitch_b)).
   --  Units: lengths in one unit, pitches unitless, angles in radians.
   --  Errors: Invalid_Input for positive finite rise, pitch_a, pitch_b
   --  checked in order; Not_Finite for a nonfinite result field.

   function Hip_Valley_At_Corner
     (Rise, Pitch_A, Pitch_B, Corner : Real) return Hip_Result;
   --  Formula: ra=rise/pitch_a, rb=rise/pitch_b, s=sin(corner), c=cos(corner),
   --  x=(rb+ra*c)/s, plan=hypot(x,ra), length=hypot(plan,rise),
   --  pitch=rise/plan, angle=atan2(ra,x), p=pitch_a*pitch_b,
   --  cross=hypot(hypot(pitch_a+pitch_b*c,pitch_b*s),p*s), dot=1-p*c,
   --  dihedral=atan2(cross,dot). Units: lengths in one unit, radians.
   --  Errors: Invalid_Input for positive finite rise, pitch_a, pitch_b
   --  in order, then corner outside finite (0,pi); Not_Finite on overflow.

   function Roof_Surface_Area (Plan_Area, Pitch : Real) return T.Result;
   --  Formula: plan_area*hypot(1,pitch). Units: area in squared length units.
   --  Errors: Invalid_Input for positive finite plan_area, then nonnegative
   --  finite pitch; Not_Finite for a nonfinite result.

   function Gable_End_Area (Span, Pitch : Real) return T.Result;
   --  Formula: a=span*0.5, area=a*a*pitch. Units: squared length units.
   --  Errors: Invalid_Input for positive finite span, then nonnegative
   --  finite pitch; Not_Finite for a nonfinite result.
end Ricemath_Arch_Geom.Roof;
