generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Shade with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   package Angles_Result_Type is new Generic_Result (T.Shadow_Angles);
   subtype Angles_Result is Angles_Result_Type.Result;
   --  Angles use radians; lengths share one unit; fractions are unitless.
   --  Invalid_Input names the first bad argument. Not_Finite means overflow,
   --  including checked intermediate values in the finite plate function.
   function Shadow_Angles
     (Altitude, Azimuth, Wall_Azimuth : Real) return Angles_Result;
   --  horizontal=wrap(azimuth-wall);
   --  vertical=atan2(sin(alt),cos(alt)*cos(horizontal)).
   --  Altitude in [-pi/2,pi/2]; azimuths in [-TAU,TAU].
   --  Facing needs alt>0 and cos(h)>0.
   function Overhang_Shade
     (Projection, Gap, Height, Vertical_Angle : Real) return T.Result;
   --  clamp((projection*tan(angle)-gap)/height,0,1). Projection,height>0;
   --  gap>=0; angle in [0,pi/2). Returns a shaded height fraction.
   function Overhang_Projection
     (Gap, Height, Vertical_Angle, Fraction : Real) return T.Result;
   --  (gap+fraction*height)/tan(angle), a length. Gap>=0; height>0;
   --  angle in (0,pi/2); fraction in [0,1].
   function Fin_Shade
     (Projection, Gap, Width, Horizontal_Angle : Real) return T.Result;
   --  clamp((projection*abs(tan(angle))-gap)/width,0,1), a width fraction.
   --  Projection,width>0; gap>=0; abs(angle)<pi/2. Fin is on the sun side.
   function Finite_Overhang_Shade
     (Overhang                                        : T.Finite_Overhang;
      Width, Height, Vertical_Angle, Horizontal_Angle : Real) return T.Result;
   --  Integrate clipped linear shadow height by trapezoids; divide by area.
   --  Plate depth,width,height>0; gap,left,right>=0; vertical in [0,pi/2),
   --  abs(horizontal)<pi/2. Error order: projection,width,height,gap,left,
   --  right,vertical_angle,horizontal_angle.
end Ricemath_Arch_Geom.Shade;
