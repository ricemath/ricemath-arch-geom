with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Arch_Geom.Ramp;
with Ricemath_Arch_Geom.Shade;
procedure Uncertain_Second_Tests is
   --  Float arithmetic and file reading need SPARK_Mode Off.
   package Ra is new Ricemath_Arch_Geom.Ramp (Real);
   package Sh is new Ricemath_Arch_Geom.Shade (Real);
   use Sh.U;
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

   procedure Split (Line : String; Parts : out Real_Array; N : out Natural) is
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

   procedure Reference_Rows is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      --  Given the reference rows, when the Ada form runs on the inputs of
      --  each row, then value, std_dev and gradient agree with them.
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference_ada2.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line       : constant String := Ada.Text_IO.Get_Line (File);
            Name       : constant String := Field (Line, 1);
            V, S, G    : Real_Array (1 .. 8);
            NV, NS, NG : Natural;
            O          : Output;
            function M (K : Positive) return Measured
            is ((Value => V (K), Std_Dev => S (K)));
         begin
            Split (Field (Line, 2), V, NV);
            Split (Field (Line, 3), S, NS);
            Split (Field (Line, 6), G, NG);
            if Name = "resultant_slope" then
               O := Ra.Resultant_Slope (M (1), M (2));
            elsif Name = "overhang_shade" then
               O := Sh.Overhang_Shade (M (1), M (2), M (3), M (4));
            elsif Name = "overhang_projection" then
               O := Sh.Overhang_Projection (M (1), M (2), M (3), M (4));
            else
               Assert (Name = "fin_shade", "known function");
               O := Sh.Fin_Shade (M (1), M (2), M (3), M (4));
            end if;
            Assert (O.Ok, Name & ": measured call failed");
            Assert (Near (Value (O), Real'Value (Field (Line, 4))),
                    Name & ": value");
            Assert (Near (Std_Dev (O), Real'Value (Field (Line, 5))),
                    Name & ": std_dev");
            for K in 1 .. NG loop
               Assert (Near (Gradient (O) (K), G (K)), Name & ": gradient");
            end loop;
            Seen := Seen + 1;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 6, "six reference rows were read");
   end Reference_Rows;

   procedure Behaviour is
      O : Output;
   begin
      --  Given the same values, then the plain and measured values share bits.
      Assert
        (Value (Ra.Resultant_Slope ((0.03, 0.001), (0.04, 0.002)))
         = Ra.Resultant_Slope (0.03, 0.04).Value, "resultant bits");
      Assert
        (Value (Sh.Overhang_Shade
                  ((0.5, 0.01), (0.1, 0.01), (1.0, 0.02), (0.8, 0.01)))
         = Sh.Overhang_Shade (0.5, 0.1, 1.0, 0.8).Value, "overhang bits");
      Assert
        (Value (Sh.Overhang_Projection
                  ((0.1, 0.01), (1.0, 0.02), (0.8, 0.01), (0.5, 0.05)))
         = Sh.Overhang_Projection (0.1, 1.0, 0.8, 0.5).Value,
         "projection bits");
      Assert
        (Value (Sh.Fin_Shade
                  ((0.5, 0.01), (0.1, 0.01), (1.0, 0.02), (-0.8, 0.01)))
         = Sh.Fin_Shade (0.5, 0.1, 1.0, -0.8).Value, "fin bits");

      --  Given a correlation that is not zero, then the deviation changes.
      O :=
        Sh.Overhang_Shade
          ((0.5, 0.01), (0.1, 0.01), (1.0, 0.02), (0.8, 0.01),
           [[1.0, 0.5, 0.0, 0.0], [0.5, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
      Assert
        (O.Ok
         and then not Near
                        (Std_Dev (O),
                         Std_Dev (Sh.Overhang_Shade
                                    ((0.5, 0.01), (0.1, 0.01), (1.0, 0.02),
                                     (0.8, 0.01)))),
         "overhang correlation");
      O :=
        Ra.Resultant_Slope
          ((0.03, 0.001), (0.04, 0.002), [[1.0, 1.0], [1.0, 1.0]]);
      declare
         Sum : constant Real := 0.6 * 0.001 + 0.8 * 0.002;
      begin
         Assert (Near (Std_Dev (O), abs Sum), "resultant full correlation");
      end;
      Assert
        (not Ra.Resultant_Slope
               ((0.03, 0.001), (0.04, 0.002), [[1.0, 2.0], [2.0, 1.0]]).Ok,
         "bad correlation");

      --  Given a seam input, then the output is unavailable; exact is not.
      O := Ra.Resultant_Slope ((0.0, 0.01), (0.0, 0.01));
      Assert (O.Ok and then not Is_Available (O), "origin unavailable");
      Assert (Note_Of (O).Kind = Unavailable, "origin note");
      O := Ra.Resultant_Slope ((0.0, 0.0), (0.0, 0.0));
      Assert (O.Ok and then Is_Available (O) and then Value (O) = 0.0,
              "exact origin");
      O := Ra.Resultant_Slope ((0.01, 0.01), (0.0, 0.01));
      Assert (O.Ok and then not Is_Available (O), "within two spreads");
      O := Sh.Fin_Shade ((0.5, 0.01), (0.0, 0.0), (1.0, 0.0), (0.005, 0.01));
      Assert (O.Ok and then not Is_Available (O), "fin kink unavailable");
      O := Sh.Fin_Shade ((0.5, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 0.0));
      Assert (O.Ok and then Is_Available (O), "fin exact kink");
      O := Sh.Fin_Shade ((0.5, 0.01), (0.1, 0.0), (1.0, 0.0), (0.8, 0.01));
      Assert (O.Ok and then Is_Available (O), "fin away from kink");

      --  Given an interval that reaches a clamp or a limit, then the note
      --  names the input.
      O :=
        Sh.Overhang_Shade
          ((0.5, 0.01), (0.1, 0.01), (1.0, 0.02), (0.8, 0.3));
      Assert (Image (Note_Of (O)) = "near_limit: projection",
              "overhang near clamp");
      O :=
        Sh.Overhang_Projection
          ((0.1, 0.01), (1.0, 0.02), (0.8, 0.01), (0.5, 0.3));
      Assert (Image (Note_Of (O)) = "near_limit: fraction",
              "projection near limit");
      O :=
        Sh.Fin_Shade ((0.5, 0.01), (0.1, 0.01), (1.0, 0.02), (0.8, 0.3));
      Assert (Image (Note_Of (O)) = "near_limit: projection",
              "fin near clamp");

      --  Given an invalid nominal input, then the plain error is returned.
      O := Sh.Overhang_Shade ((-0.5, 0.01), (0.1, 0.01), (1.0, 0.02), (0.8, 0.01));
      Assert (not O.Ok, "plain error");
      Assert (not Ra.Resultant_Slope ((Real'Last, 0.0), (Real'Last, 0.0)).Ok,
              "overflow is an error value");
   end Behaviour;
begin
   Reference_Rows;
   Behaviour;
end Uncertain_Second_Tests;
