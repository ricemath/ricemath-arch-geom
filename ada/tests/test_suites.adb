with Error_Tests;

package body Test_Suites is

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Error_Tests.Error_Test_Case);
      return Result;
   end Suite;

end Test_Suites;
