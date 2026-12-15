with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;
with Interfaces;

--  The error type and the version of the crate. The port of src/error.rs.
--  An error is a value, not an exception.

package Ricemath_Arch_Geom
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   Max_Text : constant := 64;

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

   function Message (E : Error) return String;
   --  The Rust Display text of the error. It is empty for Ok.

   type Batch_Error is record
      Name_Last : Natural range 0 .. Max_Text := 0;
      Name_Text : String (1 .. Max_Text) := [others => ' '];
      Expected  : Natural := 0;
      Actual    : Natural := 0;
   end record;

   function Image (N : Natural) return String;

   function Batch_Message (E : Batch_Error) return String;
   --  The Rust Display text: "name: actual != expected".

   generic
      type Real is digits <>;
   package Generic_Floats with SPARK_Mode => Off is
      --  Float arithmetic and elementary functions need SPARK_Mode Off.
      Zero            : constant Real := 0.0;
      One             : constant Real := 1.0;
      Two             : constant Real := 2.0;
      Half            : constant Real := 0.5;
      Max_Value       : constant Real := Real'Last;
      Min_Positive    : constant Real := Real'Model_Small;
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
      Pi_64           : constant Long_Float := 3.141592653589793;
      Pi              : constant Real := Real (Pi_64);
      Half_Pi         : constant Real := Real (Pi_64 / 2.0);
      Tau             : constant Real := Real (2.0 * Pi_64);
      Epsilon         : constant Real := Real'Model_Epsilon;
      type Count_Result is record
         Valid : Boolean := False;
         Value : Natural := 0;
      end record;
      function From_F64 (X : Long_Float) return Real
      is (Real (X));
      function From_U32 (X : Interfaces.Unsigned_32) return Real
      is (Real (X));
      function To_F64 (X : Real) return Long_Float
      is (Long_Float (X));
      function Is_Nan (X : Real) return Boolean
      is (X /= X);
      function Is_Finite (X : Real) return Boolean
      is (X >= Real'First and then X <= Real'Last);
      function Check_Input
        (E           : Error;
         Name        : String;
         V           : Real;
         Nonnegative : Boolean := False;
         Finite_Only : Boolean := False) return Error
      is (if E.Kind /= Ok
          then E
          elsif not Is_Finite (V)
          then Invalid (Name, "must be finite")
          elsif not Finite_Only and then Nonnegative and then V < 0.0
          then Invalid (Name, "must be finite and not negative")
          elsif not Finite_Only and then not Nonnegative and then V <= 0.0
          then Invalid (Name, "must be finite and greater than 0")
          else No_Error);
      type Reals is array (Positive range <>) of Real;
      function All_Finite (Values : Reals) return Boolean
      is (for all X of Values => Is_Finite (X));
      function Minimum (X, Y : Real) return Real
      is (if X < Y then X else Y);
      function Maximum (X, Y : Real) return Real
      is (if X > Y then X else Y);
      function Absolute (X : Real) return Real
      is (abs X);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function Decode is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      function Nan return Real
      is (Real (Decode (16#7FF8_0000_0000_0000#)));
      function Infinity return Real
      is (Real (Decode (16#7FF0_0000_0000_0000#)));
      function Sqrt (X : Real) return Real
      is (if X < 0.0 then Nan else Math.Sqrt (X));
      function Sin (X : Real) return Real
      is (if Is_Finite (X) then Math.Sin (X) else Nan);
      function Cos (X : Real) return Real
      is (if Is_Finite (X) then Math.Cos (X) else Nan);
      function Tan (X : Real) return Real
      is (if Is_Finite (X) then Math.Tan (X) else Nan);
      function Atan (X : Real) return Real
      is (if Is_Nan (X) then Nan else Math.Arctan (X));
      function Atan2 (Y, X : Real) return Real
      is (if Is_Nan (X) or else Is_Nan (Y)
          then Nan
          elsif not Is_Finite (X) and then not Is_Finite (Y)
          then Math.Arctan (Real'Copy_Sign (1.0, Y), Real'Copy_Sign (1.0, X))
          elsif not Is_Finite (Y)
          then Real'Copy_Sign (Half_Pi, Y)
          elsif not Is_Finite (X)
          then Real'Copy_Sign ((if X < 0.0 then Pi else 0.0), Y)
          elsif Y = 0.0
          then
            (if X < 0.0 or else Real'Copy_Sign (1.0, X) < 0.0
             then Real'Copy_Sign (Pi, Y)
             else Y)
          else Math.Arctan (Y, X));
      function Hypot (X, Y : Real) return Real
      is (if abs X = Infinity or else abs Y = Infinity
          then Infinity
          elsif Is_Nan (X) or else Is_Nan (Y)
          then Nan
          elsif X = 0.0 and then Y = 0.0
          then 0.0
          else
            Maximum (abs X, abs Y)
            * Sqrt
                (1.0
                 + (Minimum (abs X, abs Y) / Maximum (abs X, abs Y))
                   * (Minimum (abs X, abs Y) / Maximum (abs X, abs Y))));
      function Floor (X : Real) return Real
      is (Real'Floor (X));
      function Ceil (X : Real) return Real
      is (Real'Ceiling (X));
      function To_Count (X : Real) return Count_Result
      is (if X >= 0.0 and then X <= 16_777_216.0 and then Floor (X) = X
          then (Valid => True, Value => Natural (X))
          else (Valid => False, Value => 0));
   end Generic_Floats;

   package Float_Helpers is new Generic_Floats (Float);
   package Long_Float_Helpers is new Generic_Floats (Long_Float);

   generic
      type Value_Type is private;
   package Generic_Result is
      type Result (Ok : Boolean := True) is record
         case Ok is
            when True =>
               Value : Value_Type;

            when False =>
               Failure : Error := Not_Finite_Error;
         end case;
      end record;
   end Generic_Result;

   generic
      type Real is digits <>;
   package Generic_Types with SPARK_Mode => Off is
      --  SPARK_Mode is Off: the units that use Real do float arithmetic.
      type Result (Ok : Boolean := True) is record
         case Ok is
            when True =>
               Value : Real := 0.0;

            when False =>
               Failure : Error := Not_Finite_Error;
         end case;
      end record;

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
