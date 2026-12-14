--  The public structs of src/ for one float type.

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Generic_Types
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the units that use Real do float arithmetic.

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;
         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   --  A value or an error. Ok = True means Value is valid.

   type Shadow_Angles is record
      Horizontal : Real := 0.0;
      Vertical   : Real := 0.0;
      Facing     : Boolean := False;
   end record;

   type Finite_Overhang is record
      Projection : Real := 0.0;
      Gap        : Real := 0.0;
      Left       : Real := 0.0;
      Right      : Real := 0.0;
   end record;

   type Polygon_Props is record
      Area        : Real := 0.0;
      Signed_Area : Real := 0.0;
      Perimeter   : Real := 0.0;
      Cx          : Real := 0.0;
      Cy          : Real := 0.0;
   end record;

   type Arc_Segment is record
      Radius : Real := 0.0;
      Angle  : Real := 0.0;
      Chord  : Real := 0.0;
      Rise   : Real := 0.0;
   end record;

   type Stair_Layout is record
      Risers    : Natural := 0;
      Riser     : Real := 0.0;
      Treads    : Natural := 0;
      Total_Run : Real := 0.0;
   end record;

   type Stair_Limits is record
      Riser_Min : Real := 0.0;
      Riser_Max : Real := 0.0;
      Tread_Min : Real := 0.0;
      Tread_Max : Real := 0.0;
   end record;

   type Stair_Check is record
      Riser_Ok    : Boolean := False;
      Tread_Ok    : Boolean := False;
      Step_Sum_Ok : Boolean := False;
   end record;

   type Spiral_Stair_Layout is record
      Risers      : Natural := 0;
      Riser       : Real := 0.0;
      Treads      : Natural := 0;
      Tread_Angle : Real := 0.0;
   end record;

   type Hip_Valley is record
      Plan_Length : Real := 0.0;
      Length      : Real := 0.0;
      Pitch       : Real := 0.0;
      Plan_Angle  : Real := 0.0;
   end record;

   type Ramp_Layout is record
      Runs         : Natural := 0;
      Run_Rise     : Real := 0.0;
      Run_Length   : Real := 0.0;
      Slope_Length : Real := 0.0;
   end record;

   type Ramp_Check is record
      Slope_Ok : Boolean := False;
      Rise_Ok  : Boolean := False;
   end record;

   type Curved_Ramp_Slopes is record
      Inner         : Real := 0.0;
      Centre        : Real := 0.0;
      Outer         : Real := 0.0;
      Centre_Length : Real := 0.0;
   end record;

   function Success (V : Real) return Result
   is (Ok => True, Value => V);

   function Failed (E : Error) return Result
   is (Ok => False, Failure => E);

end Ricemath_Arch_Geom.Generic_Types;
