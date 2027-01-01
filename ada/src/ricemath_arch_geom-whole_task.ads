with Ricemath_Arch_Geom.Stair;
with Ricemath_Arch_Geom.Expansion;
with Ricemath_Arch_Geom.Roof;

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Whole_Task with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package S is new Ricemath_Arch_Geom.Stair (Real);
   package E is new Ricemath_Arch_Geom.Expansion (Real);
   package R is new Ricemath_Arch_Geom.Roof (Real);
   type Design is record
      Layout                    : S.Layout;
      Check                     : S.Check;
      All_Ok, Has_Opening_Start : Boolean := False;
      Opening_Start             : Real := 0.0;
   end record;
   package Design_Results is new Generic_Result (Design);
   --  Caller length units, angles in radians. Layout and limits are checked
   --  before positive opening height and clearance. No tread means no opening.
   function Stair_Design
     (Total_Rise, Max_Riser, Tread : Real;
      Limits                       : S.Limits;
      Opening_Height, Min_Clear    : Real) return Design_Results.Result;
   type Roof_Kind is (Gable, Hip);
   type Areas is record
      Plan_Area,
      Roof_Area,
      Eave_Length,
      Ridge_Length,
      Rake_Length,
      Hip_Length,
      Gable_Wall_Area,
      Rise,
      Rafter_Length : Real := 0.0;
   end record;
   package Roof_Results is new Generic_Result (Areas);
   --  Areas in squared caller units, lengths in caller units. Positive length,
   --  width, pitch; overhang >= 0; hip length >= width.
   --  Nonfinite results fail.
   function Roof_Areas
     (Kind : Roof_Kind; Length, Width, Pitch, Overhang : Real)
      return Roof_Results.Result;
end Ricemath_Arch_Geom.Whole_Task;
