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
            Line       : constant String := Ada.Text_IO.Get_Line (File);
            Name       : constant String := Field (Line, 1);
            V, S, G    : Plain_Array (1 .. 8);
            NV, NS, NG : Natural;
         begin
            Split (Field (Line, 2), V, NV);
            Split (Field (Line, 3), S, NS);
            Split (Field (Line, 6), G, NG);
            declare
               R : constant Ex.Measured_Landings :=
                 Ex.Stair_Landings
                   (M (V (1), S (1)), M (V (2), S (2)), M (V (3), S (3)),
                    M (V (4), S (4)), M (V (5), S (5)));
               O : constant Output :=
                 (if not R.Ok
                  then (Ok => False, Failure => R.Failure)
                  elsif Name = "stair_landings_riser"
                  then R.Riser
                  elsif Name = "stair_landings_landing_height"
                  then R.Landing_Height
                  else R.Total_Run);
            begin
               Assert (R.Ok and then O.Ok, Name & ": measured call failed");
               Assert (Is_Available (O), Name & ": available");
               Assert (Near (Value (O), Real'Value (Field (Line, 4))),
                       Name & ": value");
               Assert (Near (Std_Dev (O), Real'Value (Field (Line, 5))),
                       Name & ": std_dev");
               for K in 1 .. NG loop
                  Assert (Near (Gradient (O) (K), G (K)), Name & ": gradient");
               end loop;
            end;
            Seen := Seen + 1;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 3, "three reference rows were read");
   end Reference_Rows;

   procedure Landings_Behaviour is
      use Ex.U;
      Plain : constant Ex.Landing_Results.Result :=
        Ex.Stair_Landings (3.0, 0.18, 1.4, 0.28, 1.0);
      R     : constant Ex.Measured_Landings :=
        Ex.Stair_Landings
          (M (3.0, 0.001), M (0.18, 0.0005), M (1.4, 0.001),
           M (0.28, 0.002), M (1.0, 0.003));
   begin
      --  Given the same values, then plain and measured results share bits
      --  and counts.
      Assert (R.Ok and then Plain.Ok, "landings call");
      Assert (R.Risers = Plain.Value.Risers and then R.Flights = Plain.Value.Flights,
              "landing counts");
      Assert (Value (R.Riser) = Plain.Value.Riser, "riser bits");
      Assert (Value (R.Landing_Height) = Plain.Value.Landing_Height,
              "landing height bits");
      Assert (Value (R.Total_Run) = Plain.Value.Total_Run, "run bits");

      --  Given a correlation that is not zero, then the deviation changes.
      declare
         C : constant Ex.Measured_Landings :=
           Ex.Stair_Landings
             (M (3.0, 0.001), M (0.18, 0.0005), M (1.4, 0.001),
              M (0.28, 0.002), M (1.0, 0.003),
              [[1.0, 0.0, 0.0, 0.9, 0.0],
               [0.0, 1.0, 0.0, 0.0, 0.0],
               [0.0, 0.0, 1.0, 0.0, 0.0],
               [0.9, 0.0, 0.0, 1.0, 0.0],
               [0.0, 0.0, 0.0, 0.0, 1.0]]);
      begin
         Assert (C.Ok, "correlated call");
         Assert (not Near (Std_Dev (C.Total_Run), Std_Dev (R.Total_Run)),
                 "landings correlation");
      end;

      --  Given an input at a riser count seam, then a length with a step is
      --  unavailable; an exact input is not.
      declare
         Seam : constant Ex.Measured_Landings :=
           Ex.Stair_Landings
             (M (3.24, 0.01), M (0.18, 0.0), M (1.4, 0.0), M (0.28, 0.0),
              M (1.0, 0.0));
         Seam2 : constant Ex.Measured_Landings :=
           Ex.Stair_Landings
             (M (3.24, 0.0), M (0.18, 0.0), M (1.4, 0.0), M (0.28, 0.0),
              M (1.0, 0.0));
      begin
         Assert (Seam.Ok, "seam call");
         Assert (not Is_Available (Seam.Total_Run)
                 or else Note_Of (Seam.Total_Run).Kind = Near_Limit,
                 "seam total run");
         Assert (Seam2.Ok and then Is_Available (Seam2.Total_Run)
                 and then Note_Of (Seam2.Total_Run).Kind = No_Note,
                 "exact seam is not a warning");
      end;

      --  Given an invalid nominal input, then the plain error is returned.
      Assert (not Ex.Stair_Landings
                    (M (-3.0), M (0.18), M (1.4), M (0.28), M (1.0)).Ok,
              "plain error");
   end Landings_Behaviour;

   type Nine is array (1 .. 9) of Real;

   --  The plain call on the nine inputs of the fins form (fin 0 for a plate).
   function Plain_Fins (X : Nine) return Real is
      R : constant Ex.T.Result :=
        Ex.Overhang_Fins_Shade
          (Ex.T.Finite_Overhang'(X (1), X (2), X (3), X (4)), X (5), X (6),
           X (7), X (8), X (9));
   begin
      return R.Value;
   end Plain_Fins;

   function Sigma_Of
     (G : Ex.U.Real_Array; Std : Nine) return Real is
      V : Real := 0.0;
   begin
      for I in 1 .. 9 loop
         V := V + (G (I) * Std (I)) ** 2;
      end loop;
      return Ex.F.Sqrt (Real'Max (V, 0.0));
   end Sigma_Of;

   procedure Window_Behaviour is
      use Ex.U;
      Vals : constant Nine := [1.0, 0.1, 0.2, 0.2, 0.3, 1.0, 1.0, 0.8, 0.3];
      Sds  : constant Nine := [others => 0.01];
      function Plate (Sd : Real) return Ex.Measured_Overhang
      is ((M (Vals (1), Sd), M (Vals (2), Sd), M (Vals (3), Sd),
           M (Vals (4), Sd)));
      O : constant Output :=
        Ex.Overhang_Fins_Shade
          (Plate (0.01), M (Vals (5)), M (Vals (6)), M (Vals (7)),
           M (Vals (8)), M (Vals (9)));
   begin
      --  Given the same values, then the plain and measured values share bits.
      Assert (O.Ok, "fins call");
      Assert (Value (O) = Plain_Fins (Vals), "fins bits");
      --  Given a smooth point, then the gradient agrees with the central
      --  difference of the plain call (double precision only).
      if not Single and then Note_Of (O).Kind = No_Note then
         for I in 1 .. 9 loop
            declare
               Up   : Nine := Vals;
               Down : Nine := Vals;
               H    : constant Real := 1.0E-6;
            begin
               Up (I) := Up (I) + H;
               Down (I) := Down (I) - H;
               Assert
                 (abs ((Plain_Fins (Up) - Plain_Fins (Down)) / (2.0 * H)
                       - Gradient (O) (I)) <= 1.0E-5,
                  "fins gradient");
            end;
         end loop;
         Assert (abs (Std_Dev (O) - Sigma_Of (Gradient (O), Sds)) <= 1.0E-9,
                 "fins std_dev");
      end if;

      --  Given a correlation that is not zero, then the deviation changes.
      declare
         C : Matrix (1 .. 9, 1 .. 9) := Identity (9);
         X : Output;
      begin
         C (1, 2) := 0.8;
         C (2, 1) := 0.8;
         X :=
           Ex.Overhang_Fins_Shade
             (Plate (0.01), M (Vals (5)), M (Vals (6)), M (Vals (7)),
              M (Vals (8)), M (Vals (9)), C);
         Assert (X.Ok and then not Near (Std_Dev (X), Std_Dev (O)),
                 "fins correlation");
      end;

      --  Given a clamp or a branch within two deviations, then the note
      --  names an input.
      declare
         X : constant Output :=
           Ex.Overhang_Fins_Shade
             (Plate (0.01), M (Vals (5)), M (Vals (6)), M (Vals (7)),
              M (0.8, 0.3), M (Vals (9)));
      begin
         Assert (X.Ok and then Note_Of (X).Kind = Near_Limit,
                 "fins near limit");
      end;

      --  Given an invalid nominal input, then the plain error is returned.
      Assert (not Ex.Overhang_Fins_Shade
                    ((M (-1.0), M (0.1), M (0.2), M (0.2)), M (0.3), M (1.0),
                     M (1.0), M (0.8), M (0.3)).Ok,
              "plain error");
   end Window_Behaviour;

   procedure Finite_Behaviour is
      use Sh.U;
      Plain : constant Sh.T.Result :=
        Sh.Finite_Overhang_Shade
          (Sh.T.Finite_Overhang'(1.0, 0.1, 0.2, 0.2), 1.0, 1.0, 0.8, 0.3);
      O     : constant Output :=
        Sh.Finite_Overhang_Shade
          ((Ms (1.0), Ms (0.1), Ms (0.2), Ms (0.2)), Ms (1.0), Ms (1.0),
           Ms (0.8), Ms (0.3));
      Fins  : constant Ex.U.Output :=
        Ex.Overhang_Fins_Shade
          ((M (1.0), M (0.1), M (0.2), M (0.2)), M (0.0, 0.0), M (1.0),
           M (1.0), M (0.8), M (0.3));
   begin
      --  Given the same values, then the plain and measured values share bits.
      Assert (O.Ok and then Plain.Ok, "finite call");
      Assert (Value (O) = Plain.Value, "finite bits");
      --  Given a fin of zero length, then the fins form gives the same value.
      Assert (Fins.Ok and then Near (Ex.U.Value (Fins), Value (O)),
              "fins with zero fin equal the plate");
      if not Single and then Note_Of (O).Kind = Sh.U.No_Note then
         for I in 1 .. 8 loop
            declare
               V    : constant Plain_Array (1 .. 8) :=
                 [1.0, 0.1, 0.2, 0.2, 1.0, 1.0, 0.8, 0.3];
               H    : constant Real := 1.0E-6;
               function At_Shift (S : Real) return Real is
                  X : Plain_Array (1 .. 8) := V;
               begin
                  X (I) := X (I) + S;
                  return Sh.Finite_Overhang_Shade
                    (Sh.T.Finite_Overhang'(X (1), X (2), X (3), X (4)), X (5),
                     X (6), X (7), X (8)).Value;
               end At_Shift;
            begin
               Assert
                 (abs ((At_Shift (H) - At_Shift (-H)) / (2.0 * H)
                       - Gradient (O) (I)) <= 1.0E-5,
                  "finite gradient");
            end;
         end loop;
      end if;
      --  Given a wide deviation of the vertical angle, then the note names
      --  an input.
      declare
         X : constant Output :=
           Sh.Finite_Overhang_Shade
             ((Ms (1.0), Ms (0.1), Ms (0.2), Ms (0.2)), Ms (1.0), Ms (1.0),
              Ms (0.8, 0.3), Ms (0.3));
      begin
         Assert (X.Ok and then Note_Of (X).Kind = Near_Limit,
                 "finite near limit");
      end;
      --  Given an invalid nominal input, then the plain error is returned.
      Assert (not Sh.Finite_Overhang_Shade
                    ((Ms (-1.0), Ms (0.1), Ms (0.2), Ms (0.2)), Ms (1.0),
                     Ms (1.0), Ms (0.8), Ms (0.3)).Ok,
              "plain error");
   end Finite_Behaviour;
begin
   Reference_Rows;
   Landings_Behaviour;
   Window_Behaviour;
   Finite_Behaviour;
end Uncertain_Third_Tests;
