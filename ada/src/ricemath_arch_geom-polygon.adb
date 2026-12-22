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

   --  Determinants and ear removal follow the core in its evaluation order.
   Tool_Failure : exception;

   function Checked (X : Real) return Real;

   function Checked (X : Real) return Real is
   begin
      if not F.Is_Finite (X) then
         raise Tool_Failure;
      end if;
      return X;
   end Checked;

   function Cross (A, B, C : Vertex) return Real
   is (Checked
         (Checked ((B.X - A.X) * (C.Y - A.Y))
          - Checked ((B.Y - A.Y) * (C.X - A.X))));

   function Between (A, B, Q : Vertex) return Boolean
   is ((Q.X - A.X) * (Q.X - B.X) <= 0.0
       and then (Q.Y - A.Y) * (Q.Y - B.Y) <= 0.0);

   function Intersects (A, B, C, D : Vertex) return Boolean;

   function Intersects (A, B, C, D : Vertex) return Boolean is
      P : constant Real := Cross (A, B, C);
      Q : constant Real := Cross (A, B, D);
      R : constant Real := Cross (C, D, A);
      S : constant Real := Cross (C, D, B);
   begin
      return
        (P = 0.0 and then Between (A, B, C))
        or else (Q = 0.0 and then Between (A, B, D))
        or else (R = 0.0 and then Between (C, D, A))
        or else (S = 0.0 and then Between (C, D, B))
        or else ((P > 0.0) /= (Q > 0.0)
                 and then P /= 0.0
                 and then Q /= 0.0
                 and then (R > 0.0) /= (S > 0.0)
                 and then R /= 0.0
                 and then S /= 0.0);
   end Intersects;

   function Ring_Sign
     (Points : Vertices; Name : String; Failure : out Error) return Real;

   function Ring_Sign
     (Points : Vertices; Name : String; Failure : out Error) return Real
   is
      V    : constant Vertices (1 .. Points'Length) := Points;
      Area : Real := 0.0;
   begin
      Failure := No_Error;
      if V'Length < 3 then
         Failure := Invalid (Name, "needs at least three vertices");
         return 0.0;
      end if;
      for Q of V loop
         if not F.Is_Finite (Q.X) or else not F.Is_Finite (Q.Y) then
            Failure := Invalid (Name, "must be finite");
            return 0.0;
         end if;
      end loop;
      for I in V'Range loop
         declare
            B : constant Vertex := V (I mod V'Length + 1);
            C : constant Vertex := V ((I + 1) mod V'Length + 1);
         begin
            if Cross (V (I), B, C) = 0.0 then
               Failure := Invalid (Name, "repeated or collinear vertices");
               return 0.0;
            end if;
            Area := Checked (Area + Cross (V (1), V (I), B));
            for J in I + 1 .. V'Last loop
               if J /= I + 1
                 and then not (I = 1 and J = V'Last)
                 and then Intersects (V (I), B, V (J), V (J mod V'Length + 1))
               then
                  Failure := Invalid (Name, "edges cross or touch");
                  return 0.0;
               end if;
            end loop;
         end;
      end loop;
      if Area = 0.0 then
         Failure := Invalid (Name, "has zero area");
         return 0.0;
      end if;
      return (if Area > 0.0 then 1.0 else -1.0);
   end Ring_Sign;

   function Room
     (Name : String; Actual, Needed : Natural; Result : out Tool_Result)
      return Boolean;

   function Room
     (Name : String; Actual, Needed : Natural; Result : out Tool_Result)
      return Boolean is
   begin
      Result := (others => <>);
      if Actual < Needed then
         Result.Status := Buffer_Too_Small;
         Result.Needed := Needed;
         Result.Buffer_Name (1 .. Name'Length) := Name;
         return False;
      end if;
      return True;
   end Room;

   function Is_Ear
     (V : Vertices; Active : Indices; Tri : Triangle; Sign : Real)
      return Boolean;

   function Is_Ear
     (V : Vertices; Active : Indices; Tri : Triangle; Sign : Real)
      return Boolean
   is
      A : constant Vertex := V (Tri (1) + V'First);
      B : constant Vertex := V (Tri (2) + V'First);
      C : constant Vertex := V (Tri (3) + V'First);
   begin
      if Sign * Cross (A, B, C) <= 0.0 then
         return False;
      end if;
      for I of Active loop
         if I /= Tri (1)
           and then I /= Tri (2)
           and then I /= Tri (3)
           and then Sign * Cross (A, B, V (I + V'First)) >= 0.0
           and then Sign * Cross (B, C, V (I + V'First)) >= 0.0
           and then Sign * Cross (C, A, V (I + V'First)) >= 0.0
         then
            return False;
         end if;
      end loop;
      return True;
   end Is_Ear;

   procedure Polygon_Triangulate
     (Points  : Vertices;
      Output  : in out Triangles;
      Scratch : in out Indices;
      Result  : out Tool_Result)
   is
      Failure : Error;
      Sign    : Real;
      N       : Natural := Points'Length;
      Written : Natural := 0;
      Found   : Boolean;
   begin
      Result := (others => <>);
      Sign := Ring_Sign (Points, "vertices", Failure);
      if Failure.Kind /= Ok then
         Result :=
           (Status => Geometry_Error, Failure => Failure, others => <>);
         return;
      end if;
      if not Room ("output", Output'Length, N - 2, Result)
        or else not Room ("scratch", Scratch'Length, N, Result)
      then
         return;
      end if;
      for I in 0 .. N - 1 loop
         Scratch (Scratch'First + I) := I;
      end loop;
      while N > 3 loop
         Found := False;
         for I in 0 .. N - 1 loop
            declare
               Tri : constant Triangle :=
                 [Scratch (Scratch'First + (I + N - 1) mod N),
                  Scratch (Scratch'First + I),
                  Scratch (Scratch'First + (I + 1) mod N)];
            begin
               if Is_Ear
                    (Points,
                     Scratch (Scratch'First .. Scratch'First + N - 1),
                     Tri,
                     Sign)
               then
                  Output (Output'First + Written) := Tri;
                  Written := Written + 1;
                  for J in I .. N - 2 loop
                     Scratch (Scratch'First + J) :=
                       Scratch (Scratch'First + J + 1);
                  end loop;
                  N := N - 1;
                  Found := True;
                  exit;
               end if;
            end;
         end loop;
         if not Found then
            Result :=
              (Status  => Geometry_Error,
               Failure => Invalid ("vertices", "no ear in working precision"),
               others  => <>);
            return;
         end if;
      end loop;
      Output (Output'First + Written) :=
        [Scratch (Scratch'First),
         Scratch (Scratch'First + 1),
         Scratch (Scratch'First + 2)];
      Result.Count := Written + 1;
   exception
      when Tool_Failure | Constraint_Error =>
         Result :=
           (Status  => Geometry_Error,
            Failure => Not_Finite_Error,
            others  => <>);
   end Polygon_Triangulate;

   procedure Visit
     (V      : Vertices;
      A, B   : Vertex;
      Output : in out Vertices;
      Write  : Boolean;
      Count  : out Natural);

   procedure Visit
     (V      : Vertices;
      A, B   : Vertex;
      Output : in out Vertices;
      Write  : Boolean;
      Count  : out Natural)
   is
      procedure Emit (Q : Vertex);
      procedure Emit (Q : Vertex) is
      begin
         if Write then
            Output (Output'First + Count) := Q;
         end if;
         Count := Count + 1;
      end Emit;
   begin
      Count := 0;
      for I in V'Range loop
         declare
            P  : constant Vertex := V (I);
            Q  : constant Vertex :=
              V (V'First + (I - V'First + 1) mod V'Length);
            Dp : constant Real := Cross (A, B, P);
            Dq : constant Real := Cross (A, B, Q);
         begin
            if Dp >= 0.0 then
               Emit (P);
            end if;
            if (Dp < 0.0 and Dq > 0.0) or (Dp > 0.0 and Dq < 0.0) then
               declare
                  T : constant Real := Checked (Dp / Checked (Dp - Dq));
               begin
                  Emit
                    ((Checked (P.X + Checked (T * Checked (Q.X - P.X))),
                      Checked (P.Y + Checked (T * Checked (Q.Y - P.Y)))));
               end;
            end if;
         end;
      end loop;
   end Visit;

   procedure Cut
     (V      : Vertices;
      A, B   : Vertex;
      Output : in out Vertices;
      Name   : String;
      Result : out Tool_Result);

   procedure Cut
     (V      : Vertices;
      A, B   : Vertex;
      Output : in out Vertices;
      Name   : String;
      Result : out Tool_Result)
   is
      Count   : Natural;
      Failure : Error;
      Sign    : Real;
   begin
      Result := (others => <>);
      Visit (V, A, B, Output, False, Count);
      if Count < 3 then
         return;
      end if;
      if not Room (Name, Output'Length, Count, Result) then
         return;
      end if;
      Visit (V, A, B, Output, True, Count);
      Sign :=
        Ring_Sign
          (Output (Output'First .. Output'First + Count - 1),
           "output",
           Failure);
      if Failure.Kind /= Ok or else Sign = 0.0 then
         Result.Status := Disconnected;
      else
         Result.Count := Count;
      end if;
   end Cut;

   procedure Polygon_Clip_Half_Plane
     (Points               : Vertices;
      Line_Start, Line_End : Vertex;
      Output               : in out Vertices;
      Result               : out Tool_Result)
   is
      Failure : Error;
      Sign    : Real;
   begin
      Result := (others => <>);
      Sign := Ring_Sign (Points, "vertices", Failure);
      if Sign = 0.0 then
         Result :=
           (Status => Geometry_Error, Failure => Failure, others => <>);
         return;
      end if;
      Failure :=
        F.Check_Input
          (No_Error, "line_start", Line_Start.X, Finite_Only => True);
      Failure :=
        F.Check_Input
          (Failure, "line_start", Line_Start.Y, Finite_Only => True);
      Failure :=
        F.Check_Input (Failure, "line_end", Line_End.X, Finite_Only => True);
      Failure :=
        F.Check_Input (Failure, "line_end", Line_End.Y, Finite_Only => True);
      if Failure.Kind = Ok and then Line_Start = Line_End then
         Failure := Invalid ("line_end", "must differ from line_start");
      end if;
      if Failure.Kind /= Ok then
         Result :=
           (Status => Geometry_Error, Failure => Failure, others => <>);
         return;
      end if;
      Cut (Points, Line_Start, Line_End, Output, "output", Result);
   exception
      when Tool_Failure | Constraint_Error =>
         Result :=
           (Status  => Geometry_Error,
            Failure => Not_Finite_Error,
            others  => <>);
   end Polygon_Clip_Half_Plane;

   procedure Polygon_Clip_Convex
     (Points, Clip                 : Vertices;
      Output, Scratch_A, Scratch_B : in out Vertices;
      Result                       : out Tool_Result)
   is
      Failure : Error;
      Sign    : Real;
      Count   : Natural := Points'Length;
   begin
      Result := (others => <>);
      Sign := Ring_Sign (Points, "vertices", Failure);
      if Sign = 0.0 then
         Result :=
           (Status => Geometry_Error, Failure => Failure, others => <>);
         return;
      end if;
      Sign := Ring_Sign (Clip, "clip", Failure);
      if Sign = 0.0 then
         Result :=
           (Status => Geometry_Error, Failure => Failure, others => <>);
         return;
      end if;
      for I in Clip'Range loop
         if Sign
           * Cross
               (Clip (I),
                Clip (Clip'First + (I - Clip'First + 1) mod Clip'Length),
                Clip (Clip'First + (I - Clip'First + 2) mod Clip'Length))
           <= 0.0
         then
            Result :=
              (Status  => Geometry_Error,
               Failure => Invalid ("clip", "must be strictly convex"),
               others  => <>);
            return;
         end if;
      end loop;
      if not Room ("scratch_a", Scratch_A'Length, Count, Result) then
         return;
      end if;
      Scratch_A (Scratch_A'First .. Scratch_A'First + Count - 1) := Points;
      for I in Clip'Range loop
         if Count = 0 then
            return;
         end if;
         declare
            A : constant Vertex := Clip (I);
            B : constant Vertex :=
              Clip (Clip'First + (I - Clip'First + 1) mod Clip'Length);
         begin
            Cut
              (Scratch_A (Scratch_A'First .. Scratch_A'First + Count - 1),
               (if Sign > 0.0 then A else B),
               (if Sign > 0.0 then B else A),
               Scratch_B,
               "scratch_b",
               Result);
         end;
         if Result.Status /= Success then
            return;
         end if;
         Count := Result.Count;
         if not Room ("scratch_a", Scratch_A'Length, Count, Result) then
            return;
         end if;
         Scratch_A (Scratch_A'First .. Scratch_A'First + Count - 1) :=
           Scratch_B (Scratch_B'First .. Scratch_B'First + Count - 1);
      end loop;
      if not Room ("output", Output'Length, Count, Result) then
         return;
      end if;
      Output (Output'First .. Output'First + Count - 1) :=
        Scratch_A (Scratch_A'First .. Scratch_A'First + Count - 1);
      Result.Count := Count;
   exception
      when Tool_Failure | Constraint_Error =>
         Result :=
           (Status  => Geometry_Error,
            Failure => Not_Finite_Error,
            others  => <>);
   end Polygon_Clip_Convex;

end Ricemath_Arch_Geom.Polygon;
