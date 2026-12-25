with Ricemath_Arch_Geom.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Volume with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   package U is new Ricemath_Arch_Geom.Uncertain (Real);
   type Point is record
      X, Y : Real;
   end record;
   type Triangle is array (1 .. 3) of Point;
   type Vertex_Heights is array (1 .. 3) of Real;

   --  All results use cubic length units. Areas use squared length units.
   --  Invalid_Input names the first bad argument, in argument order.
   --  Not_Finite means that intermediate or final arithmetic is not finite.

   function Prismoidal_Volume (A1, Am, A2, Length : Real) return T.Result;
   --  (a1 + 4*am + a2) * (length/6).
   --  Errors: finite areas >=0, then finite length >0; Not_Finite.
   function Average_End_Area_Volume (A1, A2, Length : Real) return T.Result;
   --  (a1 + a2) * 0.5 * length.
   --  Errors: finite areas >=0, then finite length >0; Not_Finite.
   function Frustum_Volume (A1, A2, Height : Real) return T.Result;
   --  (a1 + a2 + sqrt(a1)*sqrt(a2)) * (height/3).
   --  Errors: finite areas >=0, then finite height >0; Not_Finite.
   function Cone_Frustum_Volume (R1, R2, Height : Real) return T.Result;
   --  (r1*r1 + r1*r2 + r2*r2) * (height/3) * pi.
   --  Radii and height use length units.
   --  Errors: finite radii >=0, then finite height >0; Not_Finite.
   function Spherical_Cap_Volume (Radius, Height : Real) return T.Result;
   --  pi * (height*height) * (radius - height/3), lengths in one unit.
   --  Errors: finite radius >0, then finite height in [0,2*radius];
   --  Not_Finite.
   function Grid_Volume
     (Heights : F.Reals; Columns : Natural; Dx, Dy, Datum : Real)
      return T.Result;
   --  Sum rows with column weights 1,2,...,2,1, then row weights 1,2,...,2,1;
   --  multiply by ((dx*dy)*0.25). Heights, spacings and datum use length
   --  units.
   --  Errors: finite heights, columns >=2, at least two complete rows,
   --  finite dx >0, dy >0, finite datum, in that order; Not_Finite.
   function Truncated_Prism_Volume
     (Vertices : Triangle; Heights : Vertex_Heights) return T.Result;
   --  area * (h1+h2+h3) / 3; area=abs(cross)*0.5.
   --  Coordinates and signed heights use length units.
   --  Errors: finite vertices, finite heights, nonzero plan area; Not_Finite.
   --  Measured overloads. The nominal value is the plain result, bit for
   --  bit. The optional Correlation is a matrix in argument order; the
   --  default is the identity. Limits: areas and radii >= 0, length and
   --  height > 0. A slope that is not finite with a std_dev > 0 gives the
   --  unavailable output.

   function Average_End_Area_Volume
     (A1, A2, Length : U.Measured) return U.Output;
   function Average_End_Area_Volume
     (A1, A2, Length : U.Measured; Correlation : U.Matrix) return U.Output;
   --  Gradient: (length/2, length/2, (a1 + a2)/2).

   function Frustum_Volume (A1, A2, Height : U.Measured) return U.Output;
   function Frustum_Volume
     (A1, A2, Height : U.Measured; Correlation : U.Matrix) return U.Output;
   --  Gradient: ((1 + sqrt a2 / (2 sqrt a1)) h/3, (1 + sqrt a1 /
   --  (2 sqrt a2)) h/3, (a1 + a2 + sqrt a1 sqrt a2)/3).

   function Cone_Frustum_Volume (R1, R2, Height : U.Measured) return U.Output;
   function Cone_Frustum_Volume
     (R1, R2, Height : U.Measured; Correlation : U.Matrix) return U.Output;
   --  Gradient: ((2 r1 + r2) h pi/3, (r1 + 2 r2) h pi/3,
   --  (r1^2 + r1 r2 + r2^2) pi/3).

   function Prismoidal_Volume
     (A1, Am, A2, Length : U.Measured) return U.Output;
   function Prismoidal_Volume
     (A1, Am, A2, Length : U.Measured; Correlation : U.Matrix) return U.Output;
   --  Gradient: (length/6, 4 length/6, length/6, (a1 + 4 am + a2)/6).

   function Spherical_Cap_Volume (Radius, Height : U.Measured) return U.Output;
   function Spherical_Cap_Volume
     (Radius, Height : U.Measured; Correlation : U.Matrix) return U.Output;
   --  Gradient: (pi h^2, pi h (2 r - h)). Near_Limit names height when
   --  height + 2 sigma reaches 2 radius (the rule of the Rust core).

   function Truncated_Prism_Volume
     (X1, Y1, X2, Y2, X3, Y3, H1, H2, H3 : U.Measured) return U.Output;
   function Truncated_Prism_Volume
     (X1, Y1, X2, Y2, X3, Y3, H1, H2, H3 : U.Measured;
      Correlation                          : U.Matrix) return U.Output;
   --  Nine inputs in this order. With d = (x2-x1)(y3-y1) - (x3-x1)(y2-y1)
   --  and k = sign (d) (h1+h2+h3)/6 the gradient is: k (y2-y3), k (x3-x2),
   --  k (y3-y1), k (x1-x3), k (y1-y2), k (x2-x1), |d|/6 for each height.

end Ricemath_Arch_Geom.Volume;
