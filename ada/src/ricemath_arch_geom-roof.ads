with Ricemath_Arch_Geom.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Roof with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   package U is new Ricemath_Arch_Geom.Uncertain (Real);
   type Hip is record
      Plan_Length, Length, Pitch, Plan_Angle, Dihedral : Real := 0.0;
   end record;
   package Hip_Result_Type is new Generic_Result (Hip);
   subtype Hip_Result is Hip_Result_Type.Result;
   --  Lengths share units; pitches are unitless; angles are radians.
   --  Invalid_Input names the first bad input; Not_Finite means overflow.
   function Hip_Valley (Rise, Pitch_A, Pitch_B : Real) return Hip_Result;
   --  ra=rise/a; rb=rise/b; p=hypot(ra,rb); length=hypot(p,rise);
   --  pitch=rise/p; angle=atan2(b,a); dihedral=atan(hypot(hypot(a,b),a*b)).
   --  Errors: rise, a, b must be >0.
   function Hip_Valley_At_Corner
     (Rise, Pitch_A, Pitch_B, Corner : Real) return Hip_Result;
   --  ra=rise/a; x=(rise/b+ra*cos(corner))/sin(corner); plan=hypot(x,ra).
   --  Length=hypot(plan,rise); pitch=rise/plan; angle=atan2(ra,x);
   --  dihedral=atan2(hypot(hypot(a+b*c,b*s),a*b*s),1-a*b*c), c=cos, s=sin.
   --  Errors: rise, a, b >0, then corner in (0,pi); intermediate overflow.
   function Roof_Surface_Area (Plan_Area, Pitch : Real) return T.Result;
   --  plan_area*hypot(1,pitch), area units. Errors: plan_area >0, pitch >=0.
   function Gable_End_Area (Span, Pitch : Real) return T.Result;
   --  a=span*0.5; a*a*pitch, squared units. Errors: span >0, pitch >=0.
   --  Measured overloads. The nominal value is the plain result, bit for
   --  bit. The optional Correlation is in argument order; the default is
   --  the identity.

   function Roof_Surface_Area (Plan_Area, Pitch : U.Measured) return U.Output;
   function Roof_Surface_Area
     (Plan_Area, Pitch : U.Measured; Correlation : U.Matrix) return U.Output;
   --  Gradient: (hypot(1, pitch), plan_area * pitch / hypot(1, pitch)).

   function Gable_End_Area (Span, Pitch : U.Measured) return U.Output;
   function Gable_End_Area
     (Span, Pitch : U.Measured; Correlation : U.Matrix) return U.Output;
   --  Gradient: (span * pitch / 2, span^2 / 4). Limits: span >= 0,
   --  pitch >= 0.

   type Measured_Hip (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Plan_Length : U.Output;
            Length      : U.Output;
            Pitch       : U.Output;
            Plan_Angle  : U.Output;
            Dihedral    : U.Output;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   function Hip_Valley
     (Rise, Pitch_A, Pitch_B : U.Measured) return Measured_Hip;
   function Hip_Valley
     (Rise, Pitch_A, Pitch_B : U.Measured; Correlation : U.Matrix)
      return Measured_Hip;
   function Hip_Valley_At_Corner
     (Rise, Pitch_A, Pitch_B, Corner : U.Measured) return Measured_Hip;
   function Hip_Valley_At_Corner
     (Rise, Pitch_A, Pitch_B, Corner : U.Measured; Correlation : U.Matrix)
      return Measured_Hip;
   --  Each field has the plain nominal value, bit for bit, and the full
   --  gradient in argument order. Corner is limited to (0, pi); the other
   --  inputs are bounded below by 0.
end Ricemath_Arch_Geom.Roof;
