generic
   type Real is digits <>;
package Ramp_Tests with SPARK_Mode => Off is
   --  Test arithmetic and fixture containers need SPARK_Mode Off.
   procedure Run;
end Ramp_Tests;
