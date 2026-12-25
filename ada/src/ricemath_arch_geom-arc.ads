--  Circular arcs: the port of src/arc.rs. Lengths use one unit, areas its
--  square, angles are radians. An error is a value, not an exception.

with Ricemath_Arch_Geom.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Arc with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   package U is new Ricemath_Arch_Geom.Uncertain (Real);

   type Segment is record
      Radius     : Real := 0.0;
      Angle      : Real := 0.0;
      Chord      : Real := 0.0;
      Rise       : Real := 0.0;
      Arc_Length : Real := 0.0;
      Area       : Real := 0.0;
   end record;

   type Segment_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Segment;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;

   function Segment_Series (A : Real) return Real;
   --  Formula: the power series of a - sin (a), at most twelve
   --  correction terms. Units: a in radians. Errors: none.

   function Arc_From_Chord_Rise (Chord, Rise : Real) return Segment_Result;
   --  Formula: h = chord / 2; radius = (h * (h / rise) + rise) / 2;
   --  angle = 4 * atan (rise / h); arc length = radius * angle;
   --  area = radius^2 * (angle - sin (angle)) / 2. Units: lengths in one
   --  unit, angle in radians, area in the unit squared.
   --  Errors: Invalid_Input "chord", then "rise", when not finite and > 0;
   --  Not_Finite when a result field is not finite.

   function Arc_From_Radius_Angle (Radius, Angle : Real) return Segment_Result;
   --  Formula: chord = 2 * radius * sin (angle / 2);
   --  rise = 2 * radius * sin (angle / 4)^2; arc length and area as above.
   --  Units: radius in a length unit, angle in radians in (0, 2 pi).
   --  Errors: Invalid_Input "radius" when not finite and > 0; "angle" when
   --  not finite or outside (0, 2 pi), checked in that order;
   --  Not_Finite when a result field is not finite.

   type Measured_Segment (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Radius     : U.Output;
            Angle      : U.Output;
            Chord      : U.Output;
            Rise       : U.Output;
            Arc_Length : U.Output;
            Area       : U.Output;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;

   --  Measured overloads. Each field has the nominal value of the plain
   --  result, bit for bit, and the full gradient over the two inputs.
   --  The default correlation is the identity.
   function Arc_From_Chord_Rise
     (Chord, Rise : U.Measured) return Measured_Segment;
   function Arc_From_Chord_Rise
     (Chord, Rise : U.Measured; Correlation : U.Matrix)
      return Measured_Segment;
   function Arc_From_Radius_Angle
     (Radius, Angle : U.Measured) return Measured_Segment;
   function Arc_From_Radius_Angle
     (Radius, Angle : U.Measured; Correlation : U.Matrix)
      return Measured_Segment;
   --  Inputs in plain order: (chord, rise) and (radius, angle). Radius and
   --  chord and rise are bounded below by 0, angle by 0 and 2 pi.

end Ricemath_Arch_Geom.Arc;
