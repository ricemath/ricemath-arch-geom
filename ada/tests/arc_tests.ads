generic
   type Real is digits <>;
package Arc_Tests with SPARK_Mode => Off is
   --  Test code uses float arithmetic and containers, so SPARK_Mode is Off.
   procedure Run;
   --  Replays the arc fixture rows and runs the ports of the Rust tests.
end Arc_Tests;
