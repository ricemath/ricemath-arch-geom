with Ricemath_Arch_Geom.Uncertain;
with Ricemath_Arch_Geom.Window_Trace;

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Shade with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   package U is new Ricemath_Arch_Geom.Uncertain (Real);
   package W is new Ricemath_Arch_Geom.Window_Trace (Real, U);
   package Angles_Result_Type is new Generic_Result (T.Shadow_Angles);
   subtype Angles_Result is Angles_Result_Type.Result;
   --  Angles use radians; lengths share one unit; fractions are unitless.
   --  Invalid_Input names the first bad argument. Not_Finite means overflow,
   --  including checked intermediate values in the finite plate function.
   function Shadow_Angles
     (Altitude, Azimuth, Wall_Azimuth : Real) return Angles_Result;
   --  h=wrap(azimuth-wall); v=atan2(sin(alt),cos(alt)*cos(h)).
   --  Alt in [-pi/2,pi/2]; azimuths in [-TAU,TAU]; facing: alt>0,cos(h)>0.
   function Overhang_Shade
     (Projection, Gap, Height, Vertical_Angle : Real) return T.Result;
   --  Height fraction clamp((p*tan(v)-gap)/height,0,1); p,height>0;
   --  gap>=0; v in [0,pi/2). Here p is projection; v is vertical_angle.
   function Overhang_Projection
     (Gap, Height, Vertical_Angle, Fraction : Real) return T.Result;
   --  Length (gap+fraction*height)/tan(angle); gap>=0; height>0;
   --  vertical_angle in (0,pi/2); fraction in [0,1].
   function Fin_Shade
     (Projection, Gap, Width, Horizontal_Angle : Real) return T.Result;
   --  clamp((projection*abs(tan(angle))-gap)/width,0,1), a width fraction.
   --  Projection,width>0; gap>=0; abs(angle)<pi/2. Fin is on the sun side.
   function Finite_Overhang_Shade
     (Overhang                                        : T.Finite_Overhang;
      Width, Height, Vertical_Angle, Horizontal_Angle : Real) return T.Result;
   --  Integrate clipped linear shadow height by trapezoids; divide by area.
   --  Plate depth,width,height>0; gap,left,right>=0; vertical in [0,pi/2),
   --  abs(horizontal)<pi/2. Check lengths in record then argument order,
   --  except width,height precede gap; then check vertical and horizontal.
   --  Measured overloads. The nominal value is the plain result, bit for
   --  bit. The optional Correlation is a matrix in argument order; the
   --  default is the identity. A fraction that clamps at 0 or 1 has a zero
   --  slope; within two standard deviations of a clamp the slope stays and
   --  the near_limit note names projection.
   function Overhang_Shade
     (Projection, Gap, Height, Vertical_Angle : U.Measured) return U.Output;
   function Overhang_Shade
     (Projection, Gap, Height, Vertical_Angle : U.Measured;
      Correlation                             : U.Matrix) return U.Output;
   function Overhang_Projection
     (Gap, Height, Vertical_Angle, Fraction : U.Measured) return U.Output;
   function Overhang_Projection
     (Gap, Height, Vertical_Angle, Fraction : U.Measured;
      Correlation                           : U.Matrix) return U.Output;
   function Fin_Shade
     (Projection, Gap, Width, Horizontal_Angle : U.Measured) return U.Output;
   function Fin_Shade
     (Projection, Gap, Width, Horizontal_Angle : U.Measured;
      Correlation                              : U.Matrix) return U.Output;
   --  Fin_Shade is unavailable in the slope of horizontal_angle near 0
   --  where the output is not flat (the rule of the Rust core).
   type Measured_Angles (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Horizontal, Vertical : U.Output;
            Facing               : Boolean := False;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   function Shadow_Angles
     (Altitude, Azimuth, Wall_Azimuth : U.Measured) return Measured_Angles;
   function Shadow_Angles
     (Altitude, Azimuth, Wall_Azimuth : U.Measured; Correlation : U.Matrix)
      return Measured_Angles;
   --  Measured form. The horizontal output is unavailable when the azimuth
   --  difference wraps within two standard deviations; the vertical output
   --  is unavailable where altitude and the horizontal cosine are both near
   --  0. Facing is the plain flag. When both outputs are unavailable, both
   --  carry the unavailable note.
   type Measured_Overhang is record
      Projection, Gap, Left, Right : U.Measured;
   end record;
   function Finite_Overhang_Shade
     (Overhang                                        : Measured_Overhang;
      Width, Height, Vertical_Angle, Horizontal_Angle : U.Measured)
      return U.Output;
   function Finite_Overhang_Shade
     (Overhang                                        : Measured_Overhang;
      Width, Height, Vertical_Angle, Horizontal_Angle : U.Measured;
      Correlation                                     : U.Matrix)
      return U.Output;
   --  Measured form. Inputs in order: projection, gap, left, right, width,
   --  height, vertical_angle, horizontal_angle. Each branch of the plain
   --  call gives the full gradient; the side with the largest standard
   --  deviation is used and the near_limit note names the first input that
   --  reaches a branch change within two standard deviations.
end Ricemath_Arch_Geom.Shade;
