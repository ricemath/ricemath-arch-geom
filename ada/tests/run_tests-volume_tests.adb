separate (Run_Tests)
procedure Volume_Tests is
   --  Float arithmetic and fixture containers need SPARK_Mode Off.
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   package A is new Ricemath_Arch_Geom.Volume (Real);
   package R is new Fixture_Replay (Real);
   Single : constant Boolean := Real'Machine_Mantissa = 24;
   Eps    : constant Real := Real'Model_Epsilon;
   function Eval (C : R.Fixture_Case) return R.Evaluation is
      function Arg (I : Natural) return Real
      is (R.Arg (C, I));
      Name : constant String := To_String (C.Function_Name);
      V    : A.T.Result;
   begin
      if Name = "prismoidal_volume" then
         V := A.Prismoidal_Volume (Arg (0), Arg (1), Arg (2), Arg (3));
      elsif Name = "average_end_area_volume" then
         V := A.Average_End_Area_Volume (Arg (0), Arg (1), Arg (2));
      elsif Name = "frustum_volume" then
         V := A.Frustum_Volume (Arg (0), Arg (1), Arg (2));
      elsif Name = "cone_frustum_volume" then
         V := A.Cone_Frustum_Volume (Arg (0), Arg (1), Arg (2));
      elsif Name = "spherical_cap_volume" then
         V := A.Spherical_Cap_Volume (Arg (0), Arg (1));
      elsif Name = "grid_volume" then
         declare
            H : A.F.Reals (1 .. Natural (C.Args.Length) - 4);
         begin
            for I in H'Range loop
               H (I) := Arg (I + 3);
            end loop;
            V :=
              A.Grid_Volume (H, Natural (Arg (0)), Arg (1), Arg (2), Arg (3));
         end;
      else
         Assert (Name = "truncated_prism_volume", "known volume function");
         V :=
           A.Truncated_Prism_Volume
             ([(Arg (0), Arg (1)), (Arg (2), Arg (3)), (Arg (4), Arg (5))],
              [Arg (6), Arg (7), Arg (8)]);
      end if;
      if V.Ok then
         return (Output => [V.Value], others => <>);
      end if;
      return (Failure => V.Failure, others => <>);
   end Eval;
   procedure Rows (File, Name : String; Count, Errors : Natural) is
      Path : constant String :=
        (if File = "cases" then "tests/fixtures/" else "tests/data/")
        & File
        & (if Single then "_f32.tsv" else ".tsv");
      Rep  : constant R.Report := R.Replay (Path, Name, Eval'Access);
   begin
      Assert
        (Rep.Failures = 0 and Rep.Rows = Count and Rep.Error_Rows = Errors,
         Name & ": values, errors and row counts");
   end Rows;
   procedure Near (V : A.T.Result; Want : Real; Label : String) is
   begin
      Assert (V.Ok and then abs (V.Value - Want) <= 8.0 * Eps, Label);
   end Near;
   procedure Solid_Properties is
      type Pair is array (1 .. 2) of Real;
      type Pairs is array (Positive range <>) of Pair;
      Want : Real;
      H, S : A.T.Result;
   begin
      --  Given equal sections, when volumes are computed, then they are prisms.
      for P of
        Pairs'([[4.0, 3.0], [1.7, 2.3], [0.0, 5.0], [0.1, 0.2], [25.5, 100.0]])
      loop
         Want := P (1) * P (2);
         Near
           (A.Prismoidal_Volume (P (1), P (1), P (1), P (2)),
            Want,
            "prismoid");
         Near
           (A.Average_End_Area_Volume (P (1), P (1), P (2)), Want, "average");
         Near (A.Frustum_Volume (P (1), P (1), P (2)), Want, "frustum");
      end loop;
      for P of Pairs'([[2.0, 3.0], [0.3, 3.0], [1.0, 1.0], [0.0, 4.0]]) loop
         Want := A.F.Pi * P (1) * P (1) * P (2);
         Near (A.Cone_Frustum_Volume (P (1), P (1), P (2)), Want, "cylinder");
      end loop;
      for P of Pairs'([[9.0, 6.0], [1.7, 2.3], [0.0, 4.0], [2.0, 3.0]]) loop
         Near
           (A.Frustum_Volume (P (1), 0.0, P (2)),
            P (1) * P (2) / 3.0,
            "pyramid");
      end loop;
      --  Given sphere radii, when capped halfway, then the volume halves.
      for Radius of A.F.Reals'([1.0, 5.0, 0.5, 12.5, 7.0]) loop
         H := A.Spherical_Cap_Volume (Radius, Radius);
         S := A.Spherical_Cap_Volume (Radius, 2.0 * Radius);
         Assert (H.Ok and S.Ok, "cap success");
         Assert (abs (H.Value - S.Value * 0.5) <= 8.0 * Eps, "hemisphere");
      end loop;
      Near (A.Spherical_Cap_Volume (12.5, 0.0), 0.0, "zero cap");
   end Solid_Properties;
   procedure Grid_Properties is
      H                : A.F.Reals (1 .. 20);
      V, P, Q, Shifted : A.T.Result;
      Want             : Real;
   begin
      --  Given a constant grid, when integrated, then it is a slab.
      Near (A.Grid_Volume ([1 .. 12 => 5.0], 4, 2.0, 0.5, 2.0), 18.0, "slab");
      for I in 0 .. 3 loop
         for J in 0 .. 4 loop
            H (I * 5 + J + 1) := 1.0 + 0.5 * Real (J) * 0.5 + 0.25 * Real (I);
         end loop;
      end loop;
      Want :=
        (1.0 + 0.5 * 0.5 * 2.0 + 0.25 * 1.5) * (4.0 * 0.5) * (3.0 * 0.25);
      Near (A.Grid_Volume (H, 5, 0.5, 0.25, 0.0), Want, "plane exact");
      V := A.Grid_Volume ([1.0, 2.0, 4.0, 5.0], 2, 2.0, 3.0, 0.0);
      P :=
        A.Truncated_Prism_Volume
          ([(0.0, 0.0), (2.0, 0.0), (0.0, 3.0)], [1.0, 2.0, 4.0]);
      Q :=
        A.Truncated_Prism_Volume
          ([(2.0, 0.0), (2.0, 3.0), (0.0, 3.0)], [2.0, 5.0, 4.0]);
      Near (V, P.Value + Q.Value, "planar cell is two prisms");
      V := A.Grid_Volume ([1.0, 2.0, 3.5, 4.0, 2.5, 6.0], 3, 1.5, 2.0, 0.0);
      Shifted :=
        A.Grid_Volume ([1.0, 2.0, 3.5, 4.0, 2.5, 6.0], 3, 1.5, 2.0, 0.75);
      Near
        (A.T.Success (V.Value - Shifted.Value),
         0.75 * 2.0 * 1.5 * 2.0,
         "datum shift");
   end Grid_Properties;
   procedure Invalid_Result (V : A.T.Result; Name, Reason : String) is
   begin
      Assert
        (not V.Ok
         and then Message (V.Failure)
                  = "invalid input " & Name & ": " & Reason,
         "error text and order: " & Name);
   end Invalid_Result;
   procedure Input_Errors is
      N           : constant Real := A.F.Nan;
      Nonnegative : constant String := "must be finite and not negative";
      Positive    : constant String := "must be finite and greater than 0";
   begin
      Invalid_Result (A.Prismoidal_Volume (-1.0, N, N, N), "a1", Nonnegative);
      Invalid_Result
        (A.Prismoidal_Volume (1.0, -1.0, N, N), "am", Nonnegative);
      Invalid_Result
        (A.Prismoidal_Volume (1.0, 1.0, -1.0, N), "a2", Nonnegative);
      Invalid_Result
        (A.Prismoidal_Volume (1.0, 1.0, 1.0, 0.0), "length", Positive);
      Invalid_Result
        (A.Average_End_Area_Volume (-1.0, N, N), "a1", Nonnegative);
      Invalid_Result
        (A.Average_End_Area_Volume (1.0, 1.0, 0.0), "length", Positive);
      Invalid_Result (A.Frustum_Volume (-1.0, N, N), "a1", Nonnegative);
      Invalid_Result (A.Cone_Frustum_Volume (1.0, -1.0, N), "r2", Nonnegative);
      Invalid_Result (A.Spherical_Cap_Volume (0.0, N), "radius", Positive);
      Invalid_Result
        (A.Spherical_Cap_Volume (1.0, 2.5),
         "height",
         "must be in [0, 2 radius]");
      for Bad of A.F.Reals'([N, A.F.Infinity, -A.F.Infinity]) loop
         Invalid_Result
           (A.Prismoidal_Volume (Bad, N, N, N), "a1", "must be finite");
         Invalid_Result
           (A.Spherical_Cap_Volume (1.0, Bad), "height", "must be finite");
         Invalid_Result
           (A.Grid_Volume ([Bad], 0, N, N, N), "heights", "must be finite");
      end loop;
      Assert
        (A.Prismoidal_Volume (Real'Last, Real'Last, Real'Last, 1.0)
           .Failure
           .Kind
         = Not_Finite,
         "overflow is an error value");
   end Input_Errors;
   --  Measured overloads (volume and gable end area).

   package Ro is new Ricemath_Arch_Geom.Roof (Real);

   Tol : constant Real := (if Single then 1.0E-3 else 1.0E-9);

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

   procedure Split (Line : String; Parts : out A.U.Real_Array; N : out Natural) is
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
      use A.U;
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      --  Given the reference rows, when the measured forms run, then value,
      --  standard deviation and gradient agree with them.
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Name : constant String := Field (Line, 1);
            V, S, G : Real_Array (1 .. 8);
            NV, NS, NG : Natural;
            O : Output;
            function M (K : Positive) return Measured
            is ((Value => V (K), Std_Dev => S (K)));
         begin
            if Name in "average_end_area_volume" | "frustum_volume"
                     | "cone_frustum_volume" | "prismoidal_volume"
                     | "spherical_cap_volume"
            then
               Split (Field (Line, 2), V, NV);
               Split (Field (Line, 3), S, NS);
               Split (Field (Line, 6), G, NG);
               if Name = "average_end_area_volume" then
                  O := A.Average_End_Area_Volume (M (1), M (2), M (3));
               elsif Name = "frustum_volume" then
                  O := A.Frustum_Volume (M (1), M (2), M (3));
               elsif Name = "prismoidal_volume" then
                  O := A.Prismoidal_Volume (M (1), M (2), M (3), M (4));
               elsif Name = "spherical_cap_volume" then
                  O := A.Spherical_Cap_Volume (M (1), M (2));
               else
                  O := A.Cone_Frustum_Volume (M (1), M (2), M (3));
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
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 5, "five reference rows were read");
   end Reference_Rows;

   procedure Prism_Reference_Rows is
      use A.U;
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      --  Given the array reference rows, when the nine-input measured form
      --  runs, then value, standard deviation and gradient agree.
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference_arrays.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            V, S, G : Real_Array (1 .. 9);
            NV, NS, NG : Natural;
            function M (K : Positive) return Measured
            is ((Value => V (K), Std_Dev => S (K)));
         begin
            if Field (Line, 1) = "truncated_prism_volume" then
               Split (Field (Line, 2), V, NV);
               Split (Field (Line, 3), S, NS);
               Split (Field (Line, 6), G, NG);
               declare
                  O : constant Output :=
                    A.Truncated_Prism_Volume
                      (M (1), M (2), M (3), M (4), M (5), M (6), M (7), M (8),
                       M (9));
               begin
                  Assert (O.Ok, "prism: measured call failed");
                  Assert (Near (Value (O), Real'Value (Field (Line, 4))),
                          "prism: value");
                  Assert (Near (Std_Dev (O), Real'Value (Field (Line, 5))),
                          "prism: std_dev");
                  for K in 1 .. NG loop
                     Assert (Near (Gradient (O) (K), G (K)), "prism: gradient");
                  end loop;
                  Assert
                    (Value (O)
                     = A.Truncated_Prism_Volume
                         ([(V (1), V (2)), (V (3), V (4)), (V (5), V (6))],
                          [V (7), V (8), V (9)]).Value,
                     "prism bits");
               end;
               Seen := Seen + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 2, "two prism rows were read");
   end Prism_Reference_Rows;

   procedure Measured_Behaviour is
      use A.U;
      O : Output;
   begin
      --  Given the same values, when plain and measured calls run, then
      --  the values have the same bits.
      Assert
        (Value (A.Average_End_Area_Volume ((4.0, 0.1), (6.0, 0.2), (3.0, 0.05)))
         = A.Average_End_Area_Volume (4.0, 6.0, 3.0).Value, "average bits");
      Assert
        (Value (A.Frustum_Volume ((4.0, 0.1), (9.0, 0.2), (3.0, 0.05)))
         = A.Frustum_Volume (4.0, 9.0, 3.0).Value, "frustum bits");
      Assert
        (Value (A.Cone_Frustum_Volume ((1.0, 0.01), (2.0, 0.02), (3.0, 0.05)))
         = A.Cone_Frustum_Volume (1.0, 2.0, 3.0).Value, "cone bits");
      --  Given a full correlation, then the variance is the correlated sum.
      O := A.Average_End_Area_Volume
        ((4.0, 0.1), (6.0, 0.2), (3.0, 0.05),
         [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
      declare
         G   : constant Real_Array := Gradient (O);
         Sum : constant Real := G (1) * 0.1 + G (2) * 0.2;
         Var : constant Real := Sum * Sum + (G (3) * 0.05) ** 2;
      begin
         Assert (Near (Std_Dev (O), A.F.Sqrt (Var)), "correlated variance");
         Assert
           (not Near
                  (Std_Dev (O),
                   Std_Dev (A.Average_End_Area_Volume
                              ((4.0, 0.1), (6.0, 0.2), (3.0, 0.05)))),
            "correlation changes the deviation");
      end;
      --  Given a seam input (area 0 under a root), then a spread input is
      --  unavailable and an exact input has a zero slope.
      O := A.Frustum_Volume ((0.0, 0.1), (9.0, 0.2), (3.0, 0.05));
      Assert (O.Ok and then not Is_Available (O), "seam unavailable");
      Assert (Note_Of (O).Kind = Unavailable, "seam note");
      O := A.Frustum_Volume ((0.0, 0.0), (9.0, 0.2), (3.0, 0.05));
      Assert (O.Ok and then Is_Available (O) and then Gradient (O) (1) = 0.0,
              "exact seam input");
      --  Given an interval that reaches a limit, then the note names it.
      O := A.Average_End_Area_Volume ((1.0, 0.6), (6.0, 0.1), (3.0, 0.05));
      Assert (Image (Note_Of (O)) = "near_limit: a1", "near limit");
      --  Given an invalid nominal input, then the plain error is returned.
      O := A.Cone_Frustum_Volume ((-1.0, 0.1), (2.0, 0.1), (3.0, 0.1));
      Assert (not O.Ok and then Message (O.Failure)
              = Message (A.Cone_Frustum_Volume (-1.0, 2.0, 3.0).Failure),
              "plain error");
   end Measured_Behaviour;
   procedure Second_Half_Behaviour is
      use A.U;
      O : Output;
   begin
      --  Given the same values, then the plain and measured values share bits.
      Assert
        (Value (A.Prismoidal_Volume
                  ((4.0, 0.1), (5.0, 0.2), (6.0, 0.1), (3.0, 0.05)))
         = A.Prismoidal_Volume (4.0, 5.0, 6.0, 3.0).Value, "prismoidal bits");
      Assert
        (Value (A.Spherical_Cap_Volume ((2.0, 0.02), (1.5, 0.01)))
         = A.Spherical_Cap_Volume (2.0, 1.5).Value, "cap bits");
      --  Given a correlation that is not zero, then the deviation changes.
      O := A.Prismoidal_Volume
        ((4.0, 0.1), (5.0, 0.2), (6.0, 0.1), (3.0, 0.05),
         [[1.0, 0.5, 0.0, 0.0], [0.5, 1.0, 0.0, 0.0],
          [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
      Assert
        (O.Ok
         and then not Near
                        (Std_Dev (O),
                         Std_Dev (A.Prismoidal_Volume
                                    ((4.0, 0.1), (5.0, 0.2), (6.0, 0.1),
                                     (3.0, 0.05)))),
         "prismoidal correlation");
      --  Given an interval that reaches a limit, then the note names it.
      O := A.Prismoidal_Volume ((1.0, 0.6), (5.0, 0.1), (6.0, 0.1), (3.0, 0.05));
      Assert (Image (Note_Of (O)) = "near_limit: a1", "prismoidal near limit");
      O := A.Spherical_Cap_Volume ((2.0, 0.02), (3.9, 0.1));
      Assert (Image (Note_Of (O)) = "near_limit: height", "cap near limit");
      --  Given a seam (height 0), the exact radius keeps a finite slope.
      O := A.Spherical_Cap_Volume ((2.0, 0.0), (0.0, 0.0));
      Assert (O.Ok and then Is_Available (O), "cap exact seam");
      O := A.Spherical_Cap_Volume ((2.0, 0.1), (5.0, 0.1));
      Assert (not O.Ok, "cap plain error");
   end Second_Half_Behaviour;
   procedure Gable_Behaviour is
      use Ro.U;
      O : Output;
   begin
      Assert
        (Value (Ro.Gable_End_Area ((8.0, 0.1), (0.5, 0.01)))
         = Ro.Gable_End_Area (8.0, 0.5).Value, "gable bits");
      Assert
        (Value (Ro.Roof_Surface_Area ((50.0, 0.5), (0.5, 0.01)))
         = Ro.Roof_Surface_Area (50.0, 0.5).Value, "roof area bits");
      Assert
        (Near (Gradient (Ro.Roof_Surface_Area ((50.0, 0.5), (0.5, 0.01))) (1),
               Ro.F.Sqrt (1.25)),
         "roof area gradient");
      O := Ro.Gable_End_Area ((8.0, 0.1), (0.5, 0.01), [[1.0, 0.5], [0.5, 1.0]]);
      Assert
        (O.Ok
         and then not Near
                        (Std_Dev (O),
                         Std_Dev (Ro.Gable_End_Area ((8.0, 0.1), (0.5, 0.01)))),
         "gable correlation");
      Assert
        (not Ro.Gable_End_Area
               ((8.0, 0.1), (0.5, 0.01), [[1.0, 2.0], [2.0, 1.0]]).Ok,
         "bad correlation");
      Assert (Image (Note_Of (Ro.Gable_End_Area ((8.0, 0.1), (0.5, 0.3))))
              = "near_limit: pitch", "gable near limit");
      O := Ro.Gable_End_Area ((-8.0, 0.1), (0.5, 0.3));
      Assert (not O.Ok, "gable plain error");
   end Gable_Behaviour;
begin
   --  Given every volume row, when replayed in each type, then values and errors match.
   Rows ("cases", "prismoidal_volume", 10, (if Single then 5 else 4));
   Rows ("cases", "average_end_area_volume", 8, (if Single then 4 else 3));
   Rows ("cases", "frustum_volume", 9, (if Single then 4 else 3));
   Rows ("cases", "cone_frustum_volume", 9, (if Single then 4 else 3));
   Rows ("cases", "spherical_cap_volume", 11, (if Single then 5 else 4));
   declare
      G : constant R.Report :=
        R.Replay
          ("tests/data/grid_volume" & (if Single then "_f32.tsv" else ".tsv"),
           "grid_volume",
           Eval'Access);
      P : constant R.Report :=
        R.Replay
          ("tests/data/grid_volume" & (if Single then "_f32.tsv" else ".tsv"),
           "truncated_prism_volume",
           Eval'Access);
   begin
      Assert
        (G.Rows > 0
         and P.Rows > 0
         and G.Rows + P.Rows = 22
         and G.Error_Rows + P.Error_Rows = (if Single then 10 else 8)
         and G.Failures + P.Failures = 0,
         "all grid and prism rows");
   end;
   Solid_Properties;
   Grid_Properties;
   Input_Errors;
   Reference_Rows;
   Prism_Reference_Rows;
   Measured_Behaviour;
   Second_Half_Behaviour;
   Gable_Behaviour;
end Volume_Tests;
