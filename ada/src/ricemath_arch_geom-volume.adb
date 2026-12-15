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
end Ricemath_Arch_Geom.Volume;
