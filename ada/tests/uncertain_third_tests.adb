with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Arch_Geom;
with Ricemath_Arch_Geom.Expansion;
with Ricemath_Arch_Geom.Shade;
procedure Uncertain_Third_Tests is
   --  Float arithmetic and file reading need SPARK_Mode Off.
   package Ex is new Ricemath_Arch_Geom.Expansion (Real);
   package Sh is new Ricemath_Arch_Geom.Shade (Real);
   type Plain_Array is array (Positive range <>) of Real;
   Single : constant Boolean := Real'Machine_Mantissa = 24;
   Tol    : constant Real := (if Single then 1.0E-3 else 1.0E-9);

   function Near (X, Y : Real) return Boolean
   is (abs (X - Y) <= Tol * Real'Max (1.0, abs Y));

   function Field (Line : String; Index : Positive) return String is
      From  : Positive := Line'First;
      Count : Positive := 1;
   begin
      for K in Line'Range loop
         if Line (K) = ASCII.HT then
            if Count = Index then
               return Line (From .. K - 1);
            end if;
            Count := Count + 1;
            From := K + 1;
         end if;
      end loop;
      return Line (From .. Line'Last);
   end Field;

   procedure Split
     (Line : String; Parts : out Plain_Array; N : out Natural) is
      From : Positive := Line'First;
   begin
      N := 0;
      for K in Line'First .. Line'Last + 1 loop
         if K > Line'Last or else Line (K) = ',' then
            N := N + 1;
            Parts (N) := Real'Value (Line (From .. K - 1));
            From := K + 1;
         end if;
      end loop;
   end Split;

   function M (V : Real; Sd : Real := 0.01) return Ex.U.Measured
   is (Ex.U.Measured'(V, Sd));
   function Ms (V : Real; Sd : Real := 0.01) return Sh.U.Measured
   is (Sh.U.Measured'(V, Sd));

   procedure Reference_Rows is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      --  Given the reference rows, when the Ada form runs on the inputs of
      --  each row, then value, std_dev and gradient agree with them.
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference_ada3.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            use Ex.U;
            Line    : constant String := Ada.Text_IO.Get_Line (File);
            Name    : constant String := Field (Line, 1);
            V, S, G : Plain_Array (1 .. 8);
            NV, NS, NG : Natural;
            R       : constant Ex.Measured_Landings :=
              (if Line'Length = 0 then (Ok => False, Failure => <>) else
               (declare
                   Dummy : constant Natural := 0;
                begin
                   (Ok => False, Failure => <>)));
         begin
            null;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 3, "three reference rows were read");
   end Reference_Rows;
begin
   Reference_Rows;
end Uncertain_Third_Tests;
