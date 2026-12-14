--  The error type and the version of the crate. The port of src/error.rs.
--  An error is a value, not an exception.

package Ricemath_Arch_Geom
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   Max_Text : constant := 64;
   --  The longest name or reason text of an error.

   type Status_Kind is (Ok, Invalid_Input, Not_Finite);
   --  Ok means no error. The other kinds are the variants of the Rust Error.

   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok | Not_Finite =>
            null;
         when Invalid_Input =>
            Name_Last   : Natural range 0 .. Max_Text := 0;
            Reason_Last : Natural range 0 .. Max_Text := 0;
            Name_Text   : String (1 .. Max_Text) := [others => ' '];
            Reason_Text : String (1 .. Max_Text) := [others => ' '];
      end case;
   end record;

   No_Error         : constant Error := (Kind => Ok);
   Not_Finite_Error : constant Error := (Kind => Not_Finite);

   function Invalid (Name : String; Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;
   --  The error of an argument that is not valid.

   function Message (E : Error) return String;
   --  The Rust Display text of the error. It is empty for Ok.

   type Batch_Error is record
      Name_Last : Natural range 0 .. Max_Text := 0;
      Name_Text : String (1 .. Max_Text) := [others => ' '];
      Expected  : Natural := 0;
      Actual    : Natural := 0;
   end record;
   --  The Rust BatchError: a name and two lengths.

   function Image (N : Natural) return String;
   --  The decimal text of N, with no leading space.

   function Batch_Message (E : Batch_Error) return String;
   --  The Rust Display text: "name: actual != expected".

   generic
      type Real is digits <>;
   package Generic_Types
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

   end Generic_Types;

   package Float_Types is new Generic_Types (Float);
   package Long_Float_Types is new Generic_Types (Long_Float);

end Ricemath_Arch_Geom;
