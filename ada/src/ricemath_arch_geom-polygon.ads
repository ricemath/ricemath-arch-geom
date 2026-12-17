--  Polygon area, perimeter, centroid and volume under a plane: the port of
--  src/polygon.rs. An error is a value, not an exception.

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Polygon with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);

   type Vertex is record
      X : Real := 0.0;
      Y : Real := 0.0;
   end record;

   type Vertices is array (Positive range <>) of Vertex;
   type Ring_Access is access constant Vertices;
   type Ring_List is array (Positive range <>) of Ring_Access;

   type Props_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : T.Polygon_Props;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;

   function Polygon_Props (Points : Vertices) return Props_Result;
   --  Formula: shoelace sums about the first vertex o, per edge (p, q):
   --  c = ax * by - bx * ay; s2 += c; sx += (ax + bx) * c;
   --  sy += (ay + by) * c; perimeter += hypot (q - p). Then
   --  signed area = s2 / 2, area = abs of it, cx = o.x + sx / (3 * s2),
   --  cy = o.y + sy / (3 * s2). Units: caller's length unit and its square.
   --  Errors: Invalid_Input "vertices" for fewer than 3 vertices, a
   --  coordinate not finite, or zero area; Not_Finite for a result field.

   function Polygon_Volume_Under_Plane
     (Points : Vertices; Z0, Gx, Gy : Real) return T.Result;
   --  Formula: abs area * ((z0 + gx * o.x) + gy * o.y
   --  + (gx * (sx / t) + gy * (sy / t))), with t = 3 * s2.
   --  Units: z0 is a length; gx and gy are slopes. Volume uses cubic units.
   --  Errors: Invalid_Input "vertices" for short, nonfinite or zero-area
   --  outlines first; then Invalid_Input "z0",
   --  "gx", "gy" when not finite; Not_Finite when the volume is not finite.

   function Polygon_With_Holes_Props
     (Outer : Vertices; Holes : Ring_List) return Props_Result;
   --  Formula: A = outer area, M = A * d_outer; for each hole in order,
   --  A -= a_i, M -= a_i * d_i, perimeter += ring perimeter; the centroid
   --  is o + M / A. Units: as Polygon_Props.
   --  Errors: Invalid_Input "outer" or "holes" for a bad ring; "holes"
   --  when the net area is not > 0; Not_Finite for overflow.

end Ricemath_Arch_Geom.Polygon;
