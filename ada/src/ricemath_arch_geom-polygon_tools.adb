package body Ricemath_Arch_Geom.Polygon_Tools
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   use type P.Vertex;

   subtype Vertex is P.Vertex;

   type Index_List is array (Positive range <>) of Positive;

   type Validation is record
      Failure : Error := No_Error;
      Sign    : Real := 0.0;
   end record;

   type Corner_Result is record
      Failure    : Error := No_Error;
      Has_Second : Boolean := False;
      First      : Vertex;
      Second     : Vertex;
   end record;

   function Validate (V : P.Vertices; Name : String) return Validation;
   function Intersects (A, B, C, D : Vertex) return Boolean;
   function Edges_Cross (V : P.Vertices; I : Positive) return Boolean;
   function Cut (V : P.Vertices; A, B : Vertex) return Ring_Result;
   function Convex_Failure (Clip : P.Vertices; Sign : Real) return Error;
   function Unit
     (A, B : Vertex; Sign : Real; Failed : out Boolean) return Vertex;
   function Inside (Ring : P.Vertices; Pt : Vertex) return Boolean;
   function All_Inside (Ring, Of_Points : P.Vertices) return Boolean;
   function Edge_Vanishes
     (V : P.Vertices; Sign, D, Limit : Real; I : Positive) return Boolean;
   function Offset_Ring_Check
     (Points, Ring : P.Vertices; Sign, Distance : Real) return Ring_Result;
   function Is_Ear
     (V      : P.Vertices;
      Active : Index_List;
      Ear    : Triangle;
      Sign   : Real;
      Failed : out Boolean) return Boolean;

   function Bad (V : Real) return Boolean
   is (not F.Is_Finite (V));

   function Geometry_Failure (E : Error) return Ring_Result
   is (Count => 0, Kind => Geometry, Failure => E, Ring => []);

   function Ring_Failure (K : Failure_Kind) return Ring_Result
   is (Count => 0, Kind => K, Failure => No_Error, Ring => []);

   function Cross (A, B, C : Vertex) return Real
   is ((B.X - A.X) * (C.Y - A.Y) - (B.Y - A.Y) * (C.X - A.X));

   function Next (I, N : Positive) return Positive
   is (if I = N then 1 else I + 1);

   function Between (A, B, C : Vertex) return Boolean
   is ((C.X - A.X) * (C.X - B.X) <= 0.0
       and then (C.Y - A.Y) * (C.Y - B.Y) <= 0.0);

   function Intersects (A, B, C, D : Vertex) return Boolean is
      Pa : constant Real := Cross (A, B, C);
      Qa : constant Real := Cross (A, B, D);
      Ra : constant Real := Cross (C, D, A);
      Sa : constant Real := Cross (C, D, B);
   begin
      return
        (Pa = 0.0 and then Between (A, B, C))
        or else (Qa = 0.0 and then Between (A, B, D))
        or else (Ra = 0.0 and then Between (C, D, A))
        or else (Sa = 0.0 and then Between (C, D, B))
        or else ((Pa > 0.0) /= (Qa > 0.0)
                 and then Pa /= 0.0
                 and then Qa /= 0.0
                 and then (Ra > 0.0) /= (Sa > 0.0)
                 and then Ra /= 0.0
                 and then Sa /= 0.0);
   end Intersects;

   function Edges_Cross (V : P.Vertices; I : Positive) return Boolean is
      N : constant Positive := V'Length;
      A : constant Vertex := V (V'First + I - 1);
      B : constant Vertex := V (V'First + Next (I, N) - 1);
   begin
      for J in I + 2 .. N loop
         if not (I = 1 and then J = N) then
            declare
               C : constant Vertex := V (V'First + J - 1);
               D : constant Vertex := V (V'First + Next (J, N) - 1);
            begin
               if Intersects (A, B, C, D) then
                  return True;
               end if;
            end;
         end if;
      end loop;
      return False;
   end Edges_Cross;

   function Validate (V : P.Vertices; Name : String) return Validation is
      N      : constant Natural := V'Length;
      Result : Validation;
      Area   : Real := 0.0;
   begin
      if N < 3 then
         Result.Failure := Invalid (Name, "needs at least three vertices");
         return Result;
      end if;
      for Q of V loop
         if Bad (Q.X) or else Bad (Q.Y) then
            Result.Failure := Invalid (Name, "must be finite");
            return Result;
         end if;
      end loop;
      for I in 1 .. N loop
         declare
            A : constant Vertex := V (V'First + I - 1);
            B : constant Vertex := V (V'First + Next (I, N) - 1);
            C : constant Vertex := V (V'First + Next (Next (I, N), N) - 1);
            X : constant Real := Cross (A, B, C);
            S : constant Real := Cross (V (V'First), A, B);
         begin
            Area := Area + S;
            if Bad (X) or else Bad (S) or else Bad (Area) then
               Result.Failure := Not_Finite_Error;
               return Result;
            elsif X = 0.0 then
               Result.Failure :=
                 Invalid (Name, "repeated or collinear vertices");
               return Result;
            elsif Edges_Cross (V, I) then
               Result.Failure := Invalid (Name, "edges cross or touch");
               return Result;
            end if;
         end;
      end loop;
      if Area = 0.0 then
         Result.Failure := Invalid (Name, "has zero area");
      else
         Result.Sign := (if Area > 0.0 then 1.0 else -1.0);
      end if;
      return Result;
   end Validate;

   --  Cut: the retained part of a validated ring left of the line a -> b.
   function Cut (V : P.Vertices; A, B : Vertex) return Ring_Result is
      N     : constant Natural := V'Length;
      Buf   : P.Vertices (1 .. 2 * N);
      Count : Natural := 0;

      procedure Emit (Q : Vertex);

      procedure Emit (Q : Vertex) is
      begin
         Count := Count + 1;
         Buf (Count) := Q;
      end Emit;
   begin
      for I in 1 .. N loop
         declare
            Pp : constant Vertex := V (V'First + I - 1);
            Qq : constant Vertex := V (V'First + Next (I, N) - 1);
            Dp : constant Real := Cross (A, B, Pp);
            Dq : constant Real := Cross (A, B, Qq);
         begin
            if Bad (Dp) or else Bad (Dq) then
               return Geometry_Failure (Not_Finite_Error);
            end if;
            if Dp >= 0.0 then
               Emit (Pp);
            end if;
            if (Dp < 0.0 and then Dq > 0.0)
              or else (Dp > 0.0 and then Dq < 0.0)
            then
               declare
                  T : constant Real := Dp / (Dp - Dq);
                  R : constant Vertex :=
                    (X => Pp.X + T * (Qq.X - Pp.X),
                     Y => Pp.Y + T * (Qq.Y - Pp.Y));
               begin
                  if Bad (T) or else Bad (R.X) or else Bad (R.Y) then
                     return Geometry_Failure (Not_Finite_Error);
                  end if;
                  Emit (R);
               end;
            end if;
         end;
      end loop;
      if Count < 3 then
         return (Count => 0, Kind => None, Failure => No_Error, Ring => []);
      end if;
      declare
         Check : constant Validation := Validate (Buf (1 .. Count), "output");
      begin
         if Check.Failure.Kind = Not_Finite then
            return Geometry_Failure (Not_Finite_Error);
         elsif Check.Failure.Kind /= Ok then
            return Ring_Failure (Disconnected);
         end if;
      end;
      return
        (Count   => Count,
         Kind    => None,
         Failure => No_Error,
         Ring    => Buf (1 .. Count));
   end Cut;

   function Polygon_Clip_Half_Plane
     (Points : P.Vertices; Line_Start, Line_End : P.Vertex) return Ring_Result
   is
      V : constant Validation := Validate (Points, "vertices");
   begin
      if V.Failure.Kind /= Ok then
         return Geometry_Failure (V.Failure);
      elsif Bad (Line_Start.X) or else Bad (Line_Start.Y) then
         return Geometry_Failure (Invalid ("line_start", "must be finite"));
      elsif Bad (Line_End.X) or else Bad (Line_End.Y) then
         return Geometry_Failure (Invalid ("line_end", "must be finite"));
      elsif Line_Start = Line_End then
         return
           Geometry_Failure
             (Invalid ("line_end", "must differ from line_start"));
      end if;
      return Cut (Points, Line_Start, Line_End);
   end Polygon_Clip_Half_Plane;

   function Convex_Failure (Clip : P.Vertices; Sign : Real) return Error is
      N : constant Natural := Clip'Length;
   begin
      for I in 1 .. N loop
         declare
            X : constant Real :=
              Cross
                (Clip (Clip'First + I - 1),
                 Clip (Clip'First + Next (I, N) - 1),
                 Clip (Clip'First + Next (Next (I, N), N) - 1));
         begin
            if Bad (X) then
               return Not_Finite_Error;
            elsif Sign * X <= 0.0 then
               return Invalid ("clip", "must be strictly convex");
            end if;
         end;
      end loop;
      return No_Error;
   end Convex_Failure;

   function Polygon_Clip_Convex (Points, Clip : P.Vertices) return Ring_Result
   is
      V : constant Validation := Validate (Points, "vertices");
      C : constant Validation := Validate (Clip, "clip");
   begin
      if V.Failure.Kind /= Ok then
         return Geometry_Failure (V.Failure);
      elsif C.Failure.Kind /= Ok then
         return Geometry_Failure (C.Failure);
      end if;
      declare
         Shape : constant Error := Convex_Failure (Clip, C.Sign);
         M     : constant Natural := Clip'Length;
         Work  : P.Vertices (1 .. Points'Length + M);
         Count : Natural := Points'Length;
      begin
         if Shape.Kind /= Ok then
            return Geometry_Failure (Shape);
         end if;
         Work (1 .. Count) := Points;
         for I in 1 .. M loop
            exit when Count = 0;
            declare
               A : constant Vertex := Clip (Clip'First + I - 1);
               B : constant Vertex := Clip (Clip'First + Next (I, M) - 1);
               R : constant Ring_Result :=
                 (if C.Sign > 0.0
                  then Cut (Work (1 .. Count), A, B)
                  else Cut (Work (1 .. Count), B, A));
            begin
               if R.Kind /= None or else R.Count > Work'Length then
                  return
                    (if R.Kind /= None
                     then R
                     else Ring_Failure (Disconnected));
               end if;
               Count := R.Count;
               Work (1 .. Count) := R.Ring;
            end;
         end loop;
         return
           (Count   => Count,
            Kind    => None,
            Failure => No_Error,
            Ring    => Work (1 .. Count));
      end;
   end Polygon_Clip_Convex;

   --  Offset ---------------------------------------------------------------

   function Unit
     (A, B : Vertex; Sign : Real; Failed : out Boolean) return Vertex
   is
      Dx  : constant Real := B.X - A.X;
      Dy  : constant Real := B.Y - A.Y;
      Len : constant Real := F.Hypot (Dx, Dy);
      R   : constant Vertex := (X => Sign * Dy / Len, Y => -Sign * Dx / Len);
   begin
      Failed :=
        Bad (Dx)
        or else Bad (Dy)
        or else Bad (Len)
        or else Bad (R.X)
        or else Bad (R.Y);
      return R;
   end Unit;

   function Corner
     (V : P.Vertices; I : Positive; Sign, D, Limit : Real)
      return Corner_Result;

   function Corner
     (V : P.Vertices; I : Positive; Sign, D, Limit : Real) return Corner_Result
   is
      N      : constant Positive := V'Length;
      Prev   : constant Positive := (if I = 1 then N else I - 1);
      A      : constant Vertex := V (V'First + Prev - 1);
      Pt     : constant Vertex := V (V'First + I - 1);
      B      : constant Vertex := V (V'First + Next (I, N) - 1);
      Fail1  : Boolean;
      Fail2  : Boolean;
      N1     : constant Vertex := Unit (A, Pt, Sign, Fail1);
      N2     : constant Vertex := Unit (Pt, B, Sign, Fail2);
      C      : constant Real := N1.X * N2.X + N1.Y * N2.Y;
      Turn   : constant Real := Cross (A, Pt, B);
      One_Pl : constant Real := 1.0 + C;
      Result : Corner_Result;
   begin
      if Fail1 or else Fail2 or else Bad (C) or else Bad (Turn) then
         Result.Failure := Not_Finite_Error;
      elsif D * Sign * Turn > 0.0 and then 2.0 > Limit * Limit * One_Pl then
         Result.Has_Second := True;
         Result.First := (X => Pt.X + D * N1.X, Y => Pt.Y + D * N1.Y);
         Result.Second := (X => Pt.X + D * N2.X, Y => Pt.Y + D * N2.Y);
         if Bad (Result.First.X)
           or else Bad (Result.First.Y)
           or else Bad (Result.Second.X)
           or else Bad (Result.Second.Y)
         then
            Result.Failure := Not_Finite_Error;
         end if;
      else
         declare
            K : constant Real := D / One_Pl;
         begin
            Result.First :=
              (X => Pt.X + K * (N1.X + N2.X), Y => Pt.Y + K * (N1.Y + N2.Y));
            if Bad (K)
              or else Bad (Result.First.X)
              or else Bad (Result.First.Y)
            then
               Result.Failure := Not_Finite_Error;
            end if;
         end;
      end if;
      return Result;
   end Corner;

   function Inside (Ring : P.Vertices; Pt : Vertex) return Boolean is
      N     : constant Natural := Ring'Length;
      Inner : Boolean := False;
   begin
      for I in 1 .. N loop
         declare
            A : constant Vertex := Ring (Ring'First + I - 1);
            B : constant Vertex := Ring (Ring'First + Next (I, N) - 1);
         begin
            if (A.Y > Pt.Y) /= (B.Y > Pt.Y)
              and then (Cross (A, B, Pt) > 0.0) = (B.Y > A.Y)
            then
               Inner := not Inner;
            end if;
         end;
      end loop;
      return Inner;
   end Inside;

   function All_Inside (Ring, Of_Points : P.Vertices) return Boolean is
   begin
      for Q of Of_Points loop
         if not Inside (Ring, Q) then
            return False;
         end if;
      end loop;
      return True;
   end All_Inside;

   function Edge_Vanishes
     (V : P.Vertices; Sign, D, Limit : Real; I : Positive) return Boolean
   is
      N     : constant Positive := V'Length;
      This  : constant Corner_Result := Corner (V, I, Sign, D, Limit);
      Start : constant Vertex :=
        (if This.Has_Second then This.Second else This.First);
      Nxt   : constant Corner_Result :=
        Corner (V, Next (I, N), Sign, D, Limit);
      A     : constant Vertex := V (V'First + I - 1);
      B     : constant Vertex := V (V'First + Next (I, N) - 1);
      Along : constant Real :=
        (Nxt.First.X - Start.X)
        * (B.X - A.X)
        + (Nxt.First.Y - Start.Y) * (B.Y - A.Y);
   begin
      return Along <= 0.0;
   end Edge_Vanishes;

   function Offset_Ring_Check
     (Points, Ring : P.Vertices; Sign, Distance : Real) return Ring_Result
   is
      Check : constant Validation := Validate (Ring, "output");
   begin
      if Check.Failure.Kind = Not_Finite then
         return Geometry_Failure (Not_Finite_Error);
      elsif Check.Failure.Kind /= Ok or else Check.Sign /= Sign then
         return Ring_Failure (Self_Intersecting);
      elsif (if Distance < 0.0
             then All_Inside (Points, Ring)
             else All_Inside (Ring, Points))
      then
         return
           (Count   => Ring'Length,
            Kind    => None,
            Failure => No_Error,
            Ring    => Ring);
      end if;
      return Ring_Failure (Self_Intersecting);
   end Offset_Ring_Check;

   function Polygon_Offset
     (Points : P.Vertices; Distance, Miter_Limit : Real) return Ring_Result
   is
      V     : constant Validation := Validate (Points, "vertices");
      N     : constant Natural := Points'Length;
      Count : Natural := 0;
      Buf   : P.Vertices (1 .. 2 * N);
   begin
      if V.Failure.Kind /= Ok then
         return Geometry_Failure (V.Failure);
      elsif Bad (Distance) then
         return Geometry_Failure (Invalid ("distance", "must be finite"));
      elsif Bad (Miter_Limit) then
         return Geometry_Failure (Invalid ("miter_limit", "must be finite"));
      elsif Miter_Limit < 1.0 then
         return
           Geometry_Failure (Invalid ("miter_limit", "must be at least 1"));
      end if;
      for I in 1 .. N loop
         declare
            Got : constant Corner_Result :=
              Corner (Points, I, V.Sign, Distance, Miter_Limit);
         begin
            if Got.Failure.Kind /= Ok then
               return Geometry_Failure (Got.Failure);
            end if;
            Count := Count + 1;
            Buf (Count) := Got.First;
            if Got.Has_Second then
               Count := Count + 1;
               Buf (Count) := Got.Second;
            end if;
         end;
      end loop;
      if Distance = 0.0 then
         return (Count, None, No_Error, Buf (1 .. Count));
      end if;
      for I in 1 .. N loop
         if Edge_Vanishes (Points, V.Sign, Distance, Miter_Limit, I) then
            return Ring_Failure (Vanished);
         end if;
      end loop;
      return Offset_Ring_Check (Points, Buf (1 .. Count), V.Sign, Distance);
   end Polygon_Offset;

   --  Triangulation --------------------------------------------------------

   function Is_Ear
     (V      : P.Vertices;
      Active : Index_List;
      Ear    : Triangle;
      Sign   : Real;
      Failed : out Boolean) return Boolean
   is
      Pa : constant Vertex := V (V'First + Ear (1) - 1);
      Pb : constant Vertex := V (V'First + Ear (2) - 1);
      Pc : constant Vertex := V (V'First + Ear (3) - 1);
      X  : constant Real := Cross (Pa, Pb, Pc);
   begin
      Failed := Bad (X);
      if Failed or else Sign * X <= 0.0 then
         return False;
      end if;
      for Idx of Active loop
         if Idx /= Ear (1) and then Idx /= Ear (2) and then Idx /= Ear (3) then
            declare
               Q  : constant Vertex := V (V'First + Idx - 1);
               D1 : constant Real := Cross (Pa, Pb, Q);
               D2 : constant Real := Cross (Pb, Pc, Q);
               D3 : constant Real := Cross (Pc, Pa, Q);
            begin
               if Bad (D1) or else Bad (D2) or else Bad (D3) then
                  Failed := True;
                  return False;
               end if;
               if Sign * D1 >= 0.0
                 and then Sign * D2 >= 0.0
                 and then Sign * D3 >= 0.0
               then
                  return False;
               end if;
            end;
         end if;
      end loop;
      return True;
   end Is_Ear;

   function Triangle_Failure
     (K : Failure_Kind; E : Error) return Triangle_Result
   is (Count => 0, Kind => K, Failure => E, Items => []);

   function Polygon_Triangulate (Points : P.Vertices) return Triangle_Result is
      V      : constant Validation := Validate (Points, "vertices");
      N      : constant Natural := Points'Length;
      Active : Index_List (1 .. N);
      Out_T  : Triangle_List (1 .. (if N >= 3 then N - 2 else 1));
      Count  : Natural := N;
      Done   : Natural := 0;
   begin
      if V.Failure.Kind /= Ok then
         return Triangle_Failure (Geometry, V.Failure);
      end if;
      for I in 1 .. N loop
         Active (I) := I;
      end loop;
      while Count > 3 loop
         declare
            Found : Boolean := False;
         begin
            for I in 1 .. Count loop
               declare
                  Ear    : constant Triangle :=
                    [Active (if I = 1 then Count else I - 1),
                     Active (I),
                     Active (if I = Count then 1 else I + 1)];
                  Failed : Boolean;
               begin
                  if Is_Ear (Points, Active (1 .. Count), Ear, V.Sign, Failed)
                  then
                     Done := Done + 1;
                     Out_T (Done) := Ear;
                     Active (I .. Count - 1) := Active (I + 1 .. Count);
                     Count := Count - 1;
                     Found := True;
                     exit;
                  elsif Failed then
                     return Triangle_Failure (Geometry, Not_Finite_Error);
                  end if;
               end;
            end loop;
            if not Found then
               return
                 Triangle_Failure
                   (Geometry,
                    Invalid ("vertices", "no ear in working precision"));
            end if;
         end;
      end loop;
      Done := Done + 1;
      Out_T (Done) := [Active (1), Active (2), Active (3)];
      return (Done, None, No_Error, Out_T (1 .. Done));
   end Polygon_Triangulate;

end Ricemath_Arch_Geom.Polygon_Tools;
