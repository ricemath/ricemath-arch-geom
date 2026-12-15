with Ramp_Tests;
package body Roof_Tests is
   package Combined is new Ramp_Tests (Real);
   procedure Run is
   begin
      Combined.Run;
   end Run;
end Roof_Tests;
