generic
   type Real is digits <>;
package Polygon_Tests with SPARK_Mode => Off is
   --  Test code uses float arithmetic and containers, so SPARK_Mode is Off.
   procedure Run;
   --  Replays the polygon fixture rows and runs the ports of the Rust tests.
end Polygon_Tests;
