with Ricemath_Arch_Geom.Uncertain;

--  Roof pitch: the port of src/pitch.rs. A pitch is rise / run.
--  Angles are radians. Every function returns a Result value:
--  an error is a value, not an exception.

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Pitch with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   package U is new Ricemath_Arch_Geom.Uncertain (Real);

   function Pitch_Angle (Rise, Run : Real) return T.Result;
   --  Formula: atan2 (rise, run). Units: rise and run in one unit;
   --  result in radians in [0, pi/2).
   --  Errors: Invalid_Input "rise" when the rise is not finite and >= 0;
   --  "run" when the run is not finite and > 0.

   function Pitch_From_Angle (Angle : Real) return T.Result;
   --  Formula: tan (angle). Units: angle in radians in [0, pi/2);
   --  result unitless.
   --  Errors: Invalid_Input "angle" when the angle is not finite or not
   --  in [0, pi/2); Not_Finite when the pitch overflows the type.

   function Slope_Factor (Pitch : Real) return T.Result;
   --  Formula: hypot (1, pitch) = sqrt (1 + pitch^2).
   --  Units: pitch and result unitless.
   --  Errors: Invalid_Input "pitch" when the pitch is not finite and >= 0;
   --  Not_Finite when the result overflows the type.

   function Rafter_Length (Run, Pitch : Real) return T.Result;
   --  Formula: run * hypot (1, pitch). Units: result in the unit of run.
   --  Errors: Invalid_Input "run" when the run is not finite and > 0,
   --  checked first; then "pitch" when the pitch is not finite and >= 0;
   --  Not_Finite when the result overflows the type.

   --  Measured overloads. The nominal value is the plain result, bit for
   --  bit. Derivatives are written in Ada. The optional Correlation is a
   --  matrix in argument order; the default is the identity.

   function Pitch_Angle
     (Rise, Run : U.Measured) return U.Output;
   function Pitch_Angle
     (Rise, Run : U.Measured; Correlation : U.Matrix) return U.Output;
   --  Gradient: (run, -rise) / (rise^2 + run^2). Limits: rise >= 0, run > 0.

   function Pitch_From_Angle (Angle : U.Measured) return U.Output;
   --  Gradient: 1 / cos (angle)^2. Limits: 0 <= angle < pi/2.

   function Slope_Factor (Pitch : U.Measured) return U.Output;
   --  Gradient: pitch / hypot (1, pitch). Limit: pitch >= 0.

   function Rafter_Length (Run, Pitch : U.Measured) return U.Output;
   function Rafter_Length
     (Run, Pitch : U.Measured; Correlation : U.Matrix) return U.Output;
   --  Gradient: (hypot (1, pitch), run * pitch / hypot (1, pitch)).
   --  Limits: run > 0, pitch >= 0.

end Ricemath_Arch_Geom.Pitch;
