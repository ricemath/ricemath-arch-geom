--  Measured numbers and their propagation: the Ada form of src/uncertain.rs.
--  A Measured value is a nominal value with a standard deviation. Plain
--  calls never use this package. An error is a value, not an exception;
--  only reading an unavailable output raises Unavailable_Error.

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Uncertain with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   package F is new Generic_Floats (Real);

   Max_Inputs : constant := 9;

   Unavailable_Error : exception;
   --  Raised when the value of an unavailable output is read.

   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   function Exact (Value : Real) return Measured
   is (Value => Value, Std_Dev => 0.0);

   type Real_Array is array (Positive range <>) of Real;
   type Matrix is array (Positive range <>, Positive range <>) of Real;

   function Identity (N : Positive) return Matrix;
   --  The default correlation: independent inputs.

   type Note_Kind is (No_Note, Near_Limit, Unavailable);

   type Note is record
      Kind : Note_Kind := No_Note;
      Text : String (1 .. Max_Text) := [others => ' '];
      Last : Natural range 0 .. Max_Text := 0;
   end record;
   --  Text is the input name for Near_Limit, the reason for Unavailable.

   function Image (N : Note) return String;
   --  "none", "near_limit: <input>" or "unavailable: <reason>".

   type Input is record
      Name  : String (1 .. Max_Text) := [others => ' '];
      Last  : Natural range 0 .. Max_Text := 0;
      Datum : Measured;
      Lower : Real := -F.Infinity;
      Upper : Real := F.Infinity;
   end record;
   type Input_Array is array (Positive range <>) of Input;

   function Make_Input
     (Name : String; Datum : Measured; Lower, Upper : Real) return Input
   with Pre => Name'Length <= Max_Text;

   type Output (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Count     : Natural range 0 .. Max_Inputs := 0;
            Available : Boolean := True;
            Nominal   : Real := 0.0;
            Deviation : Real := 0.0;
            Grad      : Real_Array (1 .. Max_Inputs) := [others => 0.0];
            Flag      : Note;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;

   function Value (O : Output) return Real
   with Pre => O.Ok;
   function Std_Dev (O : Output) return Real
   with Pre => O.Ok;
   function Gradient (O : Output) return Real_Array
   with Pre => O.Ok;
   --  Each raises Unavailable_Error when the output is unavailable.

   function Is_Available (O : Output) return Boolean
   with Pre => O.Ok;
   function Note_Of (O : Output) return Note
   with Pre => O.Ok;

   function Usable_Gradient
     (Inputs : Input_Array; Gradient : Real_Array) return Real_Array
   with Pre => Gradient'Length = Inputs'Length;
   --  A slope that is not finite becomes 0.0 for an input with a zero
   --  standard deviation; for any other input it stays, so that Propagate
   --  gives the unavailable output (the rule of the Rust core).

   function Unavailable_Output
     (Nominal : Real; Count : Natural; Reason : String) return Output
   with Pre => Count <= Max_Inputs;
   --  The unavailable output: the nominal value is kept, reading the
   --  standard deviation raises Unavailable_Error.

   function With_Near_Limit (O : Output; Name : String) return Output
   with Pre => O.Ok;
   --  Sets the near_limit note to Name when the output has no note yet.

   function Bad_Std_Dev (Name : String) return Error;
   --  The error for a negative, infinite or NaN standard deviation.

   function Propagate
     (Nominal     : Real;
      Inputs      : Input_Array;
      Gradient    : Real_Array;
      Correlation : Matrix) return Output
   with
     Pre =>
       Gradient'Length = Inputs'Length and then Inputs'Length <= Max_Inputs;
   --  Checks, in order: each standard deviation, the correlation matrix
   --  (square, symmetric, unit diagonal, entries in [-1, 1]; for two inputs
   --  this means positive semidefinite). Variance is the full sum
   --  g_i s_i r_ij g_j s_j. A two-standard-deviation interval that reaches
   --  a bound sets Near_Limit with the first input name.

end Ricemath_Arch_Geom.Uncertain;
