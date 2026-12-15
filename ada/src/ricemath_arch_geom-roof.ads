generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Roof with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   type Hip is record
      Plan_Length, Length, Pitch, Plan_Angle, Dihedral : Real := 0.0;
   end record;
   package Hip_Result_Type is new Generic_Result (Hip);
   subtype Hip_Result is Hip_Result_Type.Result;
   function Hip_Valley (Rise, Pitch_A, Pitch_B : Real) return Hip_Result;
   --  ra=rise/pitch_a; rb=rise/pitch_b; plan=hypot(ra,rb); length=hypot(plan,rise);
   --  pitch=rise/plan; angle=atan2(pitch_b,pitch_a); dihedral=atan(hypot(hypot(a,b),a*b)).
   --  Lengths share units; angles are radians; pitches are unitless.
   --  Invalid_Input: positive finite inputs in order. Not_Finite: overflow.
   function Hip_Valley_At_Corner
     (Rise, Pitch_A, Pitch_B, Corner : Real) return Hip_Result;
   --  ra=rise/a; rb=rise/b; s=sin(corner); c=cos(corner); x=(rb+ra*c)/s;
   --  plan=hypot(x,ra); length=hypot(plan,rise); pitch=rise/plan; angle=atan2(ra,x);
   --  dihedral=atan2(hypot(hypot(a+b*c,b*s),a*b*s),1-a*b*c).
   --  Lengths share units; angles are radians; pitches are unitless.
   --  Invalid_Input: positive finite rise, a, b in order, then corner outside
   --  finite (0,pi). Not_Finite: intermediate or result overflow.
   function Roof_Surface_Area (Plan_Area, Pitch : Real) return T.Result;
   --  Formula: plan_area*hypot(1,pitch). Units: area in squared length units.
   --  Errors: Invalid_Input for positive finite plan_area, then nonnegative
   --  finite pitch; Not_Finite for a nonfinite result.
   function Gable_End_Area (Span, Pitch : Real) return T.Result;
   --  Formula: a=span*0.5, area=a*a*pitch. Units: squared length units.
   --  Errors: Invalid_Input for positive finite span, then nonnegative
   --  finite pitch; Not_Finite for a nonfinite result.
end Ricemath_Arch_Geom.Roof;
