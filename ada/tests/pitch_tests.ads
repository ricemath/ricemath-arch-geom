generic
   type Real is digits <>;
package Pitch_Tests with SPARK_Mode => Off is
   --  Test code uses float arithmetic and containers, so SPARK_Mode is Off.
   procedure Run;
   --  Replays the pitch fixture rows and runs the ports of the Rust tests.
end Pitch_Tests;
