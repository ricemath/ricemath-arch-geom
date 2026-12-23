--  Polygon clipping, offset and triangulation: the port of
--  src/polygon_clip.rs, src/polygon_offset.rs and src/polygon_triangulate.rs.
--  An error is a value, not an exception. The functions size their result,
--  so no caller buffer can be too small.

with Ricemath_Arch_Geom.Polygon;

generic
   type Real is digits <>;
   with package P is new Ricemath_Arch_Geom.Polygon (Real);
package Ricemath_Arch_Geom.Polygon_Tools with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   package F is new Generic_Floats (Real);

   type Failure_Kind is
     (None, Geometry, Disconnected, Vanished, Self_Intersecting);
   --  None: success. Geometry: Failure holds the core error (invalid input
   --  or Not_Finite). Disconnected: a clip cut has several components.
   --  Vanished and Self_Intersecting: the offset failures of the Rust enum.

   type Ring_Result (Count : Natural := 0) is record
      Kind    : Failure_Kind := None;
      Failure : Error := No_Error;
      Ring    : P.Vertices (1 .. Count);
   end record;
   --  Count is the vertex count of Ring. It is 0 on failure and for an
   --  empty clip result (Kind is None then).

   type Triangle is array (1 .. 3) of Positive;
   type Triangle_List is array (Positive range <>) of Triangle;

   type Triangle_Result (Count : Natural := 0) is record
      Kind    : Failure_Kind := None;
      Failure : Error := No_Error;
      Items   : Triangle_List (1 .. Count);
   end record;
   --  Each triangle holds three positions of the input ring, counted from 1.

   function Polygon_Clip_Half_Plane
     (Points : P.Vertices; Line_Start, Line_End : P.Vertex)
      return Ring_Result;
   --  Keeps the part left of the directed line (cross >= 0). Along an edge
   --  p + t (q - p), t = d(p) / (d(p) - d(q)); retained vertices and strict
   --  sign changes are emitted in boundary order. Units: caller's length.
   --  Errors: Invalid_Input "vertices" for a bad ring, "line_start" or
   --  "line_end" when not finite or equal; Not_Finite; Disconnected.

   function Polygon_Clip_Convex
     (Points, Clip : P.Vertices) return Ring_Result;
   --  Repeated half-plane cuts against a strictly convex ring (either
   --  orientation). Errors: as above, Invalid_Input "clip" when the clip
   --  ring is not strictly convex.

   function Polygon_Offset
     (Points : P.Vertices; Distance, Miter_Limit : Real) return Ring_Result;
   --  Mitred offset: positive grows, negative shrinks. A diverging corner
   --  whose mitre ratio exceeds Miter_Limit is cut by a bevel (two points).
   --  Errors: Invalid_Input "vertices", "distance", "miter_limit" (below 1),
   --  Not_Finite, Vanished, Self_Intersecting.

   function Polygon_Triangulate (Points : P.Vertices) return Triangle_Result;
   --  Ear clipping; n - 2 triangles of input positions, O(n^3).
   --  Errors: Invalid_Input "vertices", Not_Finite.

end Ricemath_Arch_Geom.Polygon_Tools;
