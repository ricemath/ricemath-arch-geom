generic
   type Real is digits <>;
package Polygon_Tools_Tests with SPARK_Mode => Off is
   --  Test code uses float arithmetic and file input, so SPARK_Mode is Off.
   procedure Run;
   --  Replays the polygon tool fixture files and checks the error values.
end Polygon_Tools_Tests;
