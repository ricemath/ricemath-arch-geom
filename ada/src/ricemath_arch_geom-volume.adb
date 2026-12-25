package body Ricemath_Arch_Geom.Volume is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   use F;
   function Finite (V : Real) return T.Result
   is (if Is_Finite (V) then T.Success (V) else T.Failed (Not_Finite_Error));

   function Prismoidal_Volume (A1, Am, A2, Length : Real) return T.Result is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "a1", A1, Nonnegative => True);
      E := Check_Input (E, "am", Am, Nonnegative => True);
      E := Check_Input (E, "a2", A2, Nonnegative => True);
      E := Check_Input (E, "length", Length);
      return
        (if E.Kind /= Ok
         then T.Failed (E)
         else Finite ((A1 + 4.0 * Am + A2) * (Length / 6.0)));
   end Prismoidal_Volume;

   function Average_End_Area_Volume (A1, A2, Length : Real) return T.Result is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "a1", A1, Nonnegative => True);
      E := Check_Input (E, "a2", A2, Nonnegative => True);
      E := Check_Input (E, "length", Length);
      return
        (if E.Kind /= Ok
         then T.Failed (E)
         else Finite ((A1 + A2) * 0.5 * Length));
   end Average_End_Area_Volume;

   function Frustum_Volume (A1, A2, Height : Real) return T.Result is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "a1", A1, Nonnegative => True);
      E := Check_Input (E, "a2", A2, Nonnegative => True);
      E := Check_Input (E, "height", Height);
      return
        (if E.Kind /= Ok
         then T.Failed (E)
         else Finite ((A1 + A2 + Sqrt (A1) * Sqrt (A2)) * (Height / 3.0)));
   end Frustum_Volume;

   function Cone_Frustum_Volume (R1, R2, Height : Real) return T.Result is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "r1", R1, Nonnegative => True);
      E := Check_Input (E, "r2", R2, Nonnegative => True);
      E := Check_Input (E, "height", Height);
      return
        (if E.Kind /= Ok
         then T.Failed (E)
         else Finite ((R1 * R1 + R1 * R2 + R2 * R2) * (Height / 3.0) * Pi));
   end Cone_Frustum_Volume;

   function Spherical_Cap_Volume (Radius, Height : Real) return T.Result is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "radius", Radius);
      E := Check_Input (E, "height", Height, Finite_Only => True);
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      if Height < 0.0 or else Height > 2.0 * Radius then
         return T.Failed (Invalid ("height", "must be in [0, 2 radius]"));
      end if;
      return Finite (Pi * (Height * Height) * (Radius - Height / 3.0));
   end Spherical_Cap_Volume;

   function Grid_Volume
     (Heights : F.Reals; Columns : Natural; Dx, Dy, Datum : Real)
      return T.Result
   is
      E             : Error := No_Error;
      Total, Sum, W : Real;
   begin
      if not All_Finite (Heights) then
         return T.Failed (Invalid ("heights", "must be finite"));
      end if;
      if Columns < 2 then
         return T.Failed (Invalid ("columns", "must be at least 2"));
      end if;
      if Heights'Length mod Columns /= 0 or else Heights'Length / Columns < 2
      then
         return
           T.Failed
             (Invalid
                ("heights", "must be at least 2 rows of `columns` values"));
      end if;
      E := Check_Input (E, "dx", Dx);
      E := Check_Input (E, "dy", Dy);
      E := Check_Input (E, "datum", Datum, Finite_Only => True);
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      Total := 0.0;
      for I in 0 .. Heights'Length / Columns - 1 loop
         Sum := 0.0;
         for J in 0 .. Columns - 1 loop
            W := (if J = 0 or else J + 1 = Columns then 1.0 else 2.0);
            Sum :=
              Sum + W * (Heights (Heights'First + I * Columns + J) - Datum);
         end loop;
         W :=
           (if I = 0 or else I = Heights'Length / Columns - 1
            then 1.0
            else 2.0);
         Total := Total + W * Sum;
      end loop;
      return Finite (Total * ((Dx * Dy) * 0.25));
   end Grid_Volume;

   function Truncated_Prism_Volume
     (Vertices : Triangle; Heights : Vertex_Heights) return T.Result
   is
      Area : Real;
   begin
      for V of Vertices loop
         if not All_Finite ([V.X, V.Y]) then
            return T.Failed (Invalid ("vertices", "must be finite"));
         end if;
      end loop;
      for H of Heights loop
         if not Is_Finite (H) then
            return T.Failed (Invalid ("heights", "must be finite"));
         end if;
      end loop;
      Area :=
        abs ((Vertices (2).X - Vertices (1).X)
             * (Vertices (3).Y - Vertices (1).Y)
             - (Vertices (3).X - Vertices (1).X)
               * (Vertices (2).Y - Vertices (1).Y))
        * 0.5;
      if Is_Nan (Area) or else Area <= 0.0 then
         return T.Failed (Invalid ("vertices", "must not have zero area"));
      end if;
      return Finite (Area * (Heights (1) + Heights (2) + Heights (3)) / 3.0);
   end Truncated_Prism_Volume;
   function Lift (X : T.Result) return U.Output
   is (if X.Ok
       then (Ok => True, others => <>)
       else (Ok => False, Failure => X.Failure));

   function Average_End_Area_Volume
     (A1, A2, Length : U.Measured) return U.Output
   is (Average_End_Area_Volume (A1, A2, Length, U.Identity (3)));

   function Average_End_Area_Volume
     (A1, A2, Length : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Average_End_Area_Volume (A1.Value, A2.Value, Length.Value);
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      declare
         Ins : constant U.Input_Array :=
           [U.Make_Input ("a1", A1, 0.0, F.Infinity),
            U.Make_Input ("a2", A2, 0.0, F.Infinity),
            U.Make_Input ("length", Length, 0.0, F.Infinity)];
      begin
         return
           U.Propagate
             (X.Value,
              Ins,
              U.Usable_Gradient
                (Ins,
                 [Length.Value / 2.0,
                  Length.Value / 2.0,
                  (A1.Value + A2.Value) / 2.0]),
              Correlation);
      end;
   end Average_End_Area_Volume;

   function Frustum_Volume (A1, A2, Height : U.Measured) return U.Output
   is (Frustum_Volume (A1, A2, Height, U.Identity (3)));

   function Frustum_Volume
     (A1, A2, Height : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Frustum_Volume (A1.Value, A2.Value, Height.Value);
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      declare
         S1  : constant Real := F.Sqrt (A1.Value);
         S2  : constant Real := F.Sqrt (A2.Value);
         Ins : constant U.Input_Array :=
           [U.Make_Input ("a1", A1, 0.0, F.Infinity),
            U.Make_Input ("a2", A2, 0.0, F.Infinity),
            U.Make_Input ("height", Height, 0.0, F.Infinity)];
      begin
         return
           U.Propagate
             (X.Value,
              Ins,
              U.Usable_Gradient
                (Ins,
                 [(1.0 + S2 / (2.0 * S1)) * Height.Value / 3.0,
                  (1.0 + S1 / (2.0 * S2)) * Height.Value / 3.0,
                  (A1.Value + A2.Value + S1 * S2) / 3.0]),
              Correlation);
      end;
   end Frustum_Volume;

   function Cone_Frustum_Volume (R1, R2, Height : U.Measured) return U.Output
   is (Cone_Frustum_Volume (R1, R2, Height, U.Identity (3)));

   function Cone_Frustum_Volume
     (R1, R2, Height : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Cone_Frustum_Volume (R1.Value, R2.Value, Height.Value);
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      declare
         Ins : constant U.Input_Array :=
           [U.Make_Input ("r1", R1, 0.0, F.Infinity),
            U.Make_Input ("r2", R2, 0.0, F.Infinity),
            U.Make_Input ("height", Height, 0.0, F.Infinity)];
         A   : constant Real := R1.Value;
         B   : constant Real := R2.Value;
         H   : constant Real := Height.Value;
      begin
         return
           U.Propagate
             (X.Value,
              Ins,
              U.Usable_Gradient
                (Ins,
                 [(2.0 * A + B) * H / 3.0 * F.Pi,
                  (A + 2.0 * B) * H / 3.0 * F.Pi,
                  (A * A + A * B + B * B) / 3.0 * F.Pi]),
              Correlation);
      end;
   end Cone_Frustum_Volume;

   function Prismoidal_Volume (A1, Am, A2, Length : U.Measured) return U.Output
   is (Prismoidal_Volume (A1, Am, A2, Length, U.Identity (4)));

   function Prismoidal_Volume
     (A1, Am, A2, Length : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Prismoidal_Volume (A1.Value, Am.Value, A2.Value, Length.Value);
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      declare
         Ins : constant U.Input_Array :=
           [U.Make_Input ("a1", A1, 0.0, F.Infinity),
            U.Make_Input ("am", Am, 0.0, F.Infinity),
            U.Make_Input ("a2", A2, 0.0, F.Infinity),
            U.Make_Input ("length", Length, 0.0, F.Infinity)];
      begin
         return
           U.Propagate
             (X.Value,
              Ins,
              U.Usable_Gradient
                (Ins,
                 [Length.Value / 6.0,
                  4.0 * Length.Value / 6.0,
                  Length.Value / 6.0,
                  (A1.Value + 4.0 * Am.Value + A2.Value) / 6.0]),
              Correlation);
      end;
   end Prismoidal_Volume;

   function Spherical_Cap_Volume (Radius, Height : U.Measured) return U.Output
   is (Spherical_Cap_Volume (Radius, Height, U.Identity (2)));

   function Spherical_Cap_Volume
     (Radius, Height : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Spherical_Cap_Volume (Radius.Value, Height.Value);
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      declare
         R      : constant Real := Radius.Value;
         H      : constant Real := Height.Value;
         Ins    : constant U.Input_Array :=
           [U.Make_Input ("radius", Radius, 0.0, F.Infinity),
            U.Make_Input ("height", Height, 0.0, F.Infinity)];
         Spread : constant Real :=
           2.0 * F.Hypot (Radius.Std_Dev * (-2.0), Height.Std_Dev);
         O      : U.Output :=
           U.Propagate
             (X.Value,
              Ins,
              U.Usable_Gradient (Ins, [Pi * H * H, Pi * H * (2.0 * R - H)]),
              Correlation);
      begin
         if O.Ok
           and then U."=" (O.Flag.Kind, U.No_Note)
           and then Spread > 0.0
           and then H + Spread >= 2.0 * R
         then
            O.Flag.Kind := U.Near_Limit;
            O.Flag.Text (1 .. 6) := "height";
            O.Flag.Last := 6;
         end if;
         return O;
      end;
   end Spherical_Cap_Volume;

   function Truncated_Prism_Volume
     (X1, Y1, X2, Y2, X3, Y3, H1, H2, H3 : U.Measured) return U.Output
   is (Truncated_Prism_Volume
         (X1, Y1, X2, Y2, X3, Y3, H1, H2, H3, U.Identity (9)));

   function Truncated_Prism_Volume
     (X1, Y1, X2, Y2, X3, Y3, H1, H2, H3 : U.Measured;
      Correlation                          : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Truncated_Prism_Volume
          ([(X1.Value, Y1.Value), (X2.Value, Y2.Value), (X3.Value, Y3.Value)],
           [H1.Value, H2.Value, H3.Value]);
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      declare
         D   : constant Real :=
           (X2.Value - X1.Value) * (Y3.Value - Y1.Value)
           - (X3.Value - X1.Value) * (Y2.Value - Y1.Value);
         Sum : constant Real := H1.Value + H2.Value + H3.Value;
         K   : constant Real := (if D < 0.0 then -Sum else Sum) / 6.0;
         WH  : constant Real := abs D / 6.0;
         Ins : constant U.Input_Array :=
           [U.Make_Input ("x1", X1, -F.Infinity, F.Infinity),
            U.Make_Input ("y1", Y1, -F.Infinity, F.Infinity),
            U.Make_Input ("x2", X2, -F.Infinity, F.Infinity),
            U.Make_Input ("y2", Y2, -F.Infinity, F.Infinity),
            U.Make_Input ("x3", X3, -F.Infinity, F.Infinity),
            U.Make_Input ("y3", Y3, -F.Infinity, F.Infinity),
            U.Make_Input ("h1", H1, -F.Infinity, F.Infinity),
            U.Make_Input ("h2", H2, -F.Infinity, F.Infinity),
            U.Make_Input ("h3", H3, -F.Infinity, F.Infinity)];
      begin
         return
           U.Propagate
             (X.Value,
              Ins,
              U.Usable_Gradient
                (Ins,
                 [K * (Y2.Value - Y3.Value),
                  K * (X3.Value - X2.Value),
                  K * (Y3.Value - Y1.Value),
                  K * (X1.Value - X3.Value),
                  K * (Y1.Value - Y2.Value),
                  K * (X2.Value - X1.Value),
                  WH,
                  WH,
                  WH]),
              Correlation);
      end;
   end Truncated_Prism_Volume;

end Ricemath_Arch_Geom.Volume;
