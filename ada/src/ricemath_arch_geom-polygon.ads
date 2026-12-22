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

   type Tool_Status is
     (Success, Geometry_Error, Buffer_Too_Small, Disconnected);
   type Tool_Result is record
      Status      : Tool_Status := Success;
      Count       : Natural := 0;
      Needed      : Natural := 0;
      Buffer_Name : String (1 .. 9) := [others => ' '];
      Failure     : Error := No_Error;
   end record;
   type Triangle is array (Positive range 1 .. 3) of Natural;
   type Triangles is array (Positive range <>) of Triangle;
   type Indices is array (Positive range <>) of Natural;

   procedure Polygon_Triangulate
     (Points  : Vertices;
      Output  : in out Triangles;
      Scratch : in out Indices;
      Result  : out Tool_Result);
   --  Strict simple rings in one length unit; n-2 triples and n scratch slots.
   --  Triangle indices are zero-based positions in Points, either orientation.
   procedure Polygon_Clip_Half_Plane
     (Points               : Vertices;
      Line_Start, Line_End : Vertex;
      Output               : in out Vertices;
      Result               : out Tool_Result);
   --  Retain the left closed half-plane. Empty contacts give Count = 0.
   procedure Polygon_Clip_Convex
     (Points, Clip                 : Vertices;
      Output, Scratch_A, Scratch_B : in out Vertices;
      Result                       : out Tool_Result);
   --  Clip must be strictly convex. Output changes only on success.
   --  Geometry_Error carries invalid inputs or overflow. Buffer_Too_Small
   --  names the short buffer and Needed elements; Disconnected rejects splits.
   --  All buffers must be distinct. Only the Count prefix is a result.

end Ricemath_Arch_Geom.Polygon;
