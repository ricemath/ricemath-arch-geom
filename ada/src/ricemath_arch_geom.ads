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

end Ricemath_Arch_Geom;
