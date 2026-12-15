package body Ricemath_Arch_Geom.Polygon
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   type Sums is record
      Failure   : Error := No_Error;
      Cross     : Real := 0.0;
      Moment_X  : Real := 0.0;
      Moment_Y  : Real := 0.0;
      Perimeter : Real := 0.0;
      Origin    : Vertex;
   end record;

   function Shoelace (Points : Vertices; Name : String) return Sums;

   function Failed (E : Error) return Props_Result
   is (Ok => False, Failure => E);

   function Bad (V : Real) return Boolean
   is (not F.Is_Finite (V));

   function Shoelace (Points : Vertices; Name : String) return Sums is
      Result : Sums;
   begin
      if Points'Length < 3 then
         Result.Failure := Invalid (Name, "needs at least 3 vertices");
         return Result;
      end if;
      for P of Points loop
         if Bad (P.X) or else Bad (P.Y) then
            Result.Failure := Invalid (Name, "must be finite");
            return Result;
         end if;
      end loop;
      Result.Origin := Points (Points'First);
      for I in Points'Range loop
         declare
            P  : constant Vertex := Points (I);
            Q  : constant Vertex :=
              (if I = Points'Last
               then Points (Points'First)
               else Points (I + 1));
            Ax : constant Real := P.X - Result.Origin.X;
            Ay : constant Real := P.Y - Result.Origin.Y;
            Bx : constant Real := Q.X - Result.Origin.X;
            By : constant Real := Q.Y - Result.Origin.Y;
            C  : constant Real := Ax * By - Bx * Ay;
         begin
            Result.Cross := Result.Cross + C;
            Result.Moment_X := Result.Moment_X + (Ax + Bx) * C;
            Result.Moment_Y := Result.Moment_Y + (Ay + By) * C;
            Result.Perimeter :=
              Result.Perimeter + F.Hypot (Q.X - P.X, Q.Y - P.Y);
         end;
      end loop;
      if Result.Cross = 0.0 then
         Result.Failure := Invalid (Name, "has zero area");
      end if;
      return Result;
   end Shoelace;

   function Polygon_Props (Points : Vertices) return Props_Result is
      S : constant Sums := Shoelace (Points, "vertices");
   begin
      if S.Failure.Kind /= Ok then
         return Failed (S.Failure);
      end if;
      declare
         Signed  : constant Real := S.Cross * F.Half;
         Divisor : constant Real := 3.0 * S.Cross;
         Cx      : constant Real := S.Origin.X + S.Moment_X / Divisor;
         Cy      : constant Real := S.Origin.Y + S.Moment_Y / Divisor;
      begin
         if Bad (abs Signed)
           or else Bad (Signed)
           or else Bad (S.Perimeter)
           or else Bad (Cx)
           or else Bad (Cy)
         then
            return Failed (Not_Finite_Error);
         end if;
         return
           (Ok    => True,
            Value =>
              (Area        => abs Signed,
               Signed_Area => Signed,
               Perimeter   => S.Perimeter,
               Cx          => Cx,
               Cy          => Cy));
      end;
   end Polygon_Props;

   function Polygon_Volume_Under_Plane
     (Points : Vertices; Z0, Gx, Gy : Real) return T.Result
   is
      S : constant Sums := Shoelace (Points, "vertices");
   begin
      if S.Failure.Kind /= Ok then
         return T.Failed (S.Failure);
      elsif Bad (Z0) then
         return T.Failed (Invalid ("z0", "must be finite"));
      elsif Bad (Gx) then
         return T.Failed (Invalid ("gx", "must be finite"));
      elsif Bad (Gy) then
         return T.Failed (Invalid ("gy", "must be finite"));
      end if;
      declare
         Area    : constant Real := abs (S.Cross * F.Half);
         Divisor : constant Real := 3.0 * S.Cross;
         Zc      : constant Real :=
           ((Z0 + Gx * S.Origin.X) + Gy * S.Origin.Y)
           + (Gx * (S.Moment_X / Divisor) + Gy * (S.Moment_Y / Divisor));
         V       : constant Real := Area * Zc;
      begin
         if Bad (V) then
            return T.Failed (Not_Finite_Error);
         end if;
         return T.Success (V);
      end;
   end Polygon_Volume_Under_Plane;

   --  The running totals of the outer ring less its holes.
   type Totals is record
      Area      : Real := 0.0;
      Mx        : Real := 0.0;
      My        : Real := 0.0;
      Perimeter : Real := 0.0;
   end record;

   function Subtract_Hole
     (Ring : Vertices; Origin : Vertex; Total : in out Totals) return Error;

   function Subtract_Hole
     (Ring : Vertices; Origin : Vertex; Total : in out Totals) return Error
   is
      R : constant Sums := Shoelace (Ring, "holes");
   begin
      if R.Failure.Kind /= Ok then
         return R.Failure;
      end if;
      declare
         A  : constant Real := abs (R.Cross * F.Half);
         Tt : constant Real := 3.0 * R.Cross;
         Dx : constant Real := (R.Origin.X - Origin.X) + R.Moment_X / Tt;
         Dy : constant Real := (R.Origin.Y - Origin.Y) + R.Moment_Y / Tt;
         Na : constant Real := Total.Area - A;
         Nx : constant Real := Total.Mx - A * Dx;
         Ny : constant Real := Total.My - A * Dy;
         Np : constant Real := Total.Perimeter + R.Perimeter;
      begin
         if Bad (A)
           or else Bad (Tt)
           or else Bad (R.Moment_X)
           or else Bad (R.Moment_Y)
           or else Bad (Dx)
           or else Bad (Dy)
           or else Bad (Na)
           or else Bad (A * Dx)
           or else Bad (Nx)
           or else Bad (A * Dy)
           or else Bad (Ny)
           or else Bad (R.Perimeter)
           or else Bad (Np)
         then
            return Not_Finite_Error;
         end if;
         Total := (Area => Na, Mx => Nx, My => Ny, Perimeter => Np);
         return No_Error;
      end;
   end Subtract_Hole;

   function Polygon_With_Holes_Props
     (Outer : Vertices; Holes : Ring_List) return Props_Result
   is
      S : constant Sums := Shoelace (Outer, "outer");
   begin
      if S.Failure.Kind /= Ok then
         return Failed (S.Failure);
      end if;
      declare
         Area    : constant Real := abs (S.Cross * F.Half);
         Divisor : constant Real := 3.0 * S.Cross;
         Total   : Totals :=
           (Area      => Area,
            Mx        => Area * (S.Moment_X / Divisor),
            My        => Area * (S.Moment_Y / Divisor),
            Perimeter => S.Perimeter);
         E       : Error := No_Error;
      begin
         if Bad (Area)
           or else Bad (Divisor)
           or else Bad (S.Moment_X)
           or else Bad (S.Moment_Y)
           or else Bad (Total.Mx)
           or else Bad (Total.My)
           or else Bad (Total.Perimeter)
         then
            return Failed (Not_Finite_Error);
         end if;
         for H of Holes loop
            E := Subtract_Hole (H.all, S.Origin, Total);
            exit when E.Kind /= Ok;
         end loop;
         if E.Kind /= Ok then
            return Failed (E);
         elsif Total.Area <= 0.0 then
            return
              Failed (Invalid ("holes", "net area must be greater than 0"));
         end if;
         declare
            Cx : constant Real := S.Origin.X + Total.Mx / Total.Area;
            Cy : constant Real := S.Origin.Y + Total.My / Total.Area;
         begin
            if Bad (Cx) or else Bad (Cy) then
               return Failed (Not_Finite_Error);
            end if;
            return
              (Ok    => True,
               Value =>
                 (Area        => Total.Area,
                  Signed_Area =>
                    (if S.Cross < 0.0 then -Total.Area else Total.Area),
                  Perimeter   => Total.Perimeter,
                  Cx          => Cx,
                  Cy          => Cy));
         end;
      end;
   end Polygon_With_Holes_Props;

end Ricemath_Arch_Geom.Polygon;
