with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Ricemath_Arch_Geom;

generic
   type Real is digits <>;
package Fixture_Replay with SPARK_Mode => Off is
   --  Test parsing, containers, and float arithmetic need SPARK_Mode Off.
   use Ada.Strings.Unbounded;
   use Ricemath_Arch_Geom;
   package Numbers is new Ada.Containers.Vectors (Natural, Long_Float);
   package Values is new Ada.Containers.Vectors (Natural, Real);
   type Fixture_Case is record
      Function_Name, Method, Label, Expected : Unbounded_String;
      Args                                   : Numbers.Vector;
      Index, Line                            : Natural := 0;
      Oracle, Scale, K, X                    : Long_Float := 0.0;
      Has_X                                  : Boolean := False;
   end record;
   package Cases is new Ada.Containers.Vectors (Natural, Fixture_Case);
   type Evaluation is record
      Output  : Values.Vector;
      Failure : Error := No_Error;
   end record;
   type Report is record
      Rows, Error_Rows, X_Rows, Failures : Natural := 0;
      Worst                              : Long_Float := 0.0;
   end record;
   function Arg (C : Fixture_Case; Index : Natural) return Real;
   function Parse_Row (Text : String; Line : Positive) return Fixture_Case;
   function Read (Path : String) return Cases.Vector;
   function Row_Count (Path : String) return Natural;
   procedure Compare (C : Fixture_Case; Got : Evaluation; R : in out Report);
   function Replay
     (Path, Function_Name : String;
      Compute             :
        not null access function (C : Fixture_Case) return Evaluation;
      Method              : String := "-") return Report;
   procedure Self_Test;
end Fixture_Replay;
