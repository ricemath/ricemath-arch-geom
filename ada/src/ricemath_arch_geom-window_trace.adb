package body Ricemath_Arch_Geom.Window_Trace with SPARK_Mode => Off is
   package F is new Generic_Floats (Real);
   use F;

   Max_Picks : constant := 40;
   type Signature is array (0 .. Max_Picks - 1) of Boolean;

   --  The choices of the evaluation in progress. The state is package-level
   --  because an Ada function cannot change a parameter; one evaluation runs
   --  at a time and the evaluator resets it first.
   Forced   : Boolean := False;
   Force_At : Signature := [others => False];
   Got      : Signature := [others => False];
   Count    : Natural := 0;

   function Pick (Natural_Choice : Boolean) return Boolean;
   function Pick (Natural_Choice : Boolean) return Boolean is
      Chosen : constant Boolean :=
        (if Forced then Force_At (Count) else Natural_Choice);
   begin
      Got (Count) := Chosen;
      Count := Count + 1;
      return Chosen;
   end Pick;

   type Dual is record
      V : Real := 0.0;
      G : U.Real_Array (1 .. 9) := [others => 0.0];
   end record;

   function Const (X : Real) return Dual
   is (V => X, G => [others => 0.0]);

   function Var (X : Real; K : Positive) return Dual;
   function Var (X : Real; K : Positive) return Dual is
      D : Dual := (V => X, G => [others => 0.0]);
   begin
      D.G (K) := 1.0;
      return D;
   end Var;

   function "+" (A, B : Dual) return Dual;
   function "+" (A, B : Dual) return Dual is
      D : Dual;
   begin
      D.V := A.V + B.V;
      for I in D.G'Range loop
         D.G (I) := A.G (I) + B.G (I);
      end loop;
      return D;
   end "+";

   function "-" (A, B : Dual) return Dual;
   function "-" (A, B : Dual) return Dual is
      D : Dual;
   begin
      D.V := A.V - B.V;
      for I in D.G'Range loop
         D.G (I) := A.G (I) - B.G (I);
      end loop;
      return D;
   end "-";

   function "*" (A, B : Dual) return Dual;
   function "*" (A, B : Dual) return Dual is
      D : Dual;
   begin
      D.V := A.V * B.V;
      for I in D.G'Range loop
         D.G (I) := A.G (I) * B.V + A.V * B.G (I);
      end loop;
      return D;
   end "*";

   function "/" (A, B : Dual) return Dual;
   function "/" (A, B : Dual) return Dual is
      D : Dual;
   begin
      D.V := A.V / B.V;
      for I in D.G'Range loop
         D.G (I) := (A.G (I) - D.V * B.G (I)) / B.V;
      end loop;
      return D;
   end "/";

   function Dsin (A : Dual) return Dual;
   function Dsin (A : Dual) return Dual is
      D : Dual;
      C : constant Real := Cos (A.V);
   begin
      D.V := Sin (A.V);
      for I in D.G'Range loop
         D.G (I) := A.G (I) * C;
      end loop;
      return D;
   end Dsin;

   function Dcos (A : Dual) return Dual;
   function Dcos (A : Dual) return Dual is
      D : Dual;
      S : constant Real := Sin (A.V);
   begin
      D.V := Cos (A.V);
      for I in D.G'Range loop
         D.G (I) := -A.G (I) * S;
      end loop;
      return D;
   end Dcos;

   function Min_Of (A, B : Dual) return Dual
   is (if Pick (A.V <= B.V) then A else B);

   function Fraction_Of (X : Dual) return Dual;
   function Fraction_Of (X : Dual) return Dual is
      Low  : constant Boolean := Pick (X.V <= 0.0);
      High : constant Boolean := Pick (X.V >= 1.0);
   begin
      return (if Low then Const (0.0) elsif High then Const (1.0) else X);
   end Fraction_Of;

   function Clip (X, Limit : Dual) return Dual;
   function Clip (X, Limit : Dual) return Dual is
      Low  : constant Boolean := Pick (X.V < 0.0);
      M    : constant Dual := (if Low then Const (0.0) else X);
      High : constant Boolean := Pick (M.V > Limit.V);
   begin
      return (if High then Limit else M);
   end Clip;

   type Win is record
      P, Gap, Far, W, H, Vert, Horiz, Fin : Dual;
   end record;

   function Shaded
     (S : Win; V, T, Span, U_At : Dual) return Dual;
   function Shaded
     (S : Win; V, T, Span, U_At : Dual) return Dual
   is
      M      : constant Dual := Min_Of (S.P, (Span - U_At) / T);
   begin
      return Fraction_Of ((M * V - S.Gap) / S.H);
   end Shaded;

   function Fraction (S : Win) return Dual;
   function Fraction (S : Win) return Dual is
      Half     : constant Dual := Const (0.5);
      V        : constant Dual := Dsin (S.Vert) / Dcos (S.Vert);
      Sign     : constant Real := (if S.Horiz.V < 0.0 then -1.0 else 1.0);
      T        : constant Dual :=
        Dsin (S.Horiz) / Dcos (S.Horiz) * Const (Sign);
      Reach    : constant Dual := S.P * V;
      No_Shade : constant Boolean := Pick (Reach.V <= S.Gap.V);
      Plateau  : constant Dual := Fraction_Of ((Reach - S.Gap) / S.H);
      Flat     : constant Boolean := Pick (T.V = 0.0);
      Span     : constant Dual := S.W + S.Far;
      Bottom   : constant Dual := S.Gap + S.H;
      Low      : constant Dual := Min_Of (S.P, Bottom / V);
      Full     : constant Dual := Clip (Span - Low * T, S.W);
      Last     : constant Dual := Clip (Span - S.Gap / V * T, S.W);
      Start    : constant Dual := Clip (S.W - S.Fin * T, S.W);
      Strip    : constant Dual := S.W - Start;
      Left     : constant Boolean := Pick (Start.V <= Full.V);
      Up_End   : constant Boolean := Pick (Start.V < Last.V);
      Upper    : constant Dual := (if Up_End then Start else Last);
      S_Full   : constant Dual := Shaded (S, V, T, Span, Full);
      S_Upper  : constant Dual := Shaded (S, V, T, Span, Upper);
      Integral : constant Dual :=
        (if No_Shade
         then Const (0.0)
         elsif Flat or else Left
         then Plateau * Start
         else
           Plateau * Full + (Upper - Full) * (S_Full * Half + S_Upper * Half));
   begin
      return Fraction_Of ((Integral + Strip) / S.W);
   end Fraction;

   subtype Raw_Array is U.Real_Array (1 .. 9);

   function Evaluate
     (Raw : Raw_Array; With_Fin : Boolean) return Dual;
   function Evaluate
     (Raw : Raw_Array; With_Fin : Boolean) return Dual
   is
      N : constant Positive := (if With_Fin then 9 else 8);
      function X (K : Positive) return Dual is (Var (Raw (K), K));
      Right_Side : constant Boolean := Raw (N) > 0.0;
   begin
      if With_Fin then
         return
           Fraction
             ((P     => X (1),
               Gap   => X (2),
               Far   => (if Right_Side then X (4) else X (3)),
               W     => X (6),
               H     => X (7),
               Vert  => X (8),
               Horiz => X (9),
               Fin   => X (5)));
      end if;
      return
        Fraction
          ((P     => X (1),
            Gap   => X (2),
            Far   => (if Right_Side then X (4) else X (3)),
            W     => X (5),
            H     => X (6),
            Vert  => X (7),
            Horiz => X (8),
            Fin   => Const (0.0)));
   end Evaluate;

   procedure Run_Once
     (Raw       : Raw_Array;
      With_Fin  : Boolean;
      Force     : Boolean;
      Force_Sig : Signature;
      D         : out Dual;
      Sig       : out Signature);
   procedure Run_Once
     (Raw       : Raw_Array;
      With_Fin  : Boolean;
      Force     : Boolean;
      Force_Sig : Signature;
      D         : out Dual;
      Sig       : out Signature) is
   begin
      Forced := Force;
      Force_At := Force_Sig;
      Got := [others => False];
      Count := 0;
      D := Evaluate (Raw, With_Fin);
      Sig := Got;
      Forced := False;
   end Run_Once;

   function Usable (D : Dual) return Boolean;
   function Usable (D : Dual) return Boolean is
   begin
      if not Is_Finite (D.V) then
         return False;
      end if;
      for I in D.G'Range loop
         if not Is_Finite (D.G (I)) then
            return False;
         end if;
      end loop;
      return True;
   end Usable;

   function Propagate_Window
     (Nominal     : Real;
      Inputs      : U.Input_Array;
      With_Fin    : Boolean;
      Correlation : U.Matrix) return U.Output
   is
      N        : constant Positive := Inputs'Length;
      Hi       : constant Positive := N;
      Raw      : Raw_Array := [others => 0.0];
      Sd       : Raw_Array := [others => 0.0];
      Moving   : array (1 .. 9) of Positive := [others => 1];
      Moved    : Natural := 0;
      D0       : Dual;
      Sig0     : Signature;
      Gradient : U.Real_Array (1 .. 9);
      Best     : Real;
      Warn     : Natural := 0;
      None     : constant Signature := [others => False];

      function Sigma (G : U.Real_Array) return Real;
      function Sigma (G : U.Real_Array) return Real is
         V : Real := 0.0;
      begin
         for I in 1 .. N loop
            for J in 1 .. N loop
               V := V + G (I) * Sd (I) * Correlation (I, J) * Sd (J) * G (J);
            end loop;
         end loop;
         return Sqrt (Maximum (V, 0.0));
      end Sigma;

      procedure Try (X : Raw_Array; Who : Positive);
      procedure Try (X : Raw_Array; Who : Positive) is
         Dx, Side : Dual;
         Sx, Sg   : Signature;
      begin
         Run_Once (X, With_Fin, False, None, Dx, Sx);
         if not Usable (Dx) or else Sx = Sig0 then
            return;
         end if;
         Run_Once (Raw, With_Fin, True, Sx, Side, Sg);
         if not Usable (Side) then
            return;
         end if;
         if Warn = 0 then
            Warn := Who;
         end if;
         declare
            Spread : constant Real := Sigma (Side.G);
         begin
            if Spread > Best then
               Best := Spread;
               Gradient := Side.G;
            end if;
         end;
      end Try;

      function Slope (Shift : Real) return Real;
      function Slope (Shift : Real) return Real is
         X : Raw_Array := Raw;
         D : Dual;
         S : Signature;
      begin
         X (Hi) := Shift;
         Run_Once (X, With_Fin, False, None, D, S);
         return D.G (Hi);
      end Slope;
   begin
      for I in 1 .. N loop
         Raw (I) := Inputs (I).Datum.Value;
         Sd (I) := Inputs (I).Datum.Std_Dev;
         if Sd (I) > 0.0 then
            Moved := Moved + 1;
            Moving (Moved) := I;
         end if;
      end loop;
      Run_Once (Raw, With_Fin, False, None, D0, Sig0);
      Gradient := D0.G;
      Best := Sigma (Gradient);
      if Moved > 0 then
         if Moved <= 10 then
            for C in 0 .. 2 ** Moved - 1 loop
               declare
                  X : Raw_Array := Raw;
               begin
                  for K in 1 .. Moved loop
                     X (Moving (K)) :=
                       X (Moving (K))
                       + (if (C / 2 ** (K - 1)) mod 2 = 1
                          then 2.0 * Sd (Moving (K))
                          else -2.0 * Sd (Moving (K)));
                  end loop;
                  Try (X, Moving (1));
               end;
            end loop;
         end if;
         for K in 1 .. Moved loop
            for S in 0 .. 1 loop
               declare
                  X : Raw_Array := Raw;
               begin
                  X (Moving (K)) :=
                    X (Moving (K))
                    + (if S = 0 then -2.0 else 2.0) * Sd (Moving (K));
                  Try (X, Moving (K));
               end;
            end loop;
         end loop;
      end if;
      if Raw (Hi) = 0.0
        or else (Sd (Hi) > 0.0 and then Absolute (Raw (Hi)) <= 2.0 * Sd (Hi))
      then
         declare
            A : constant Real := Slope (1.0E-9);
            B : constant Real := Slope (-1.0E-9);
         begin
            if Absolute (A - B)
              > 1.0E-9 * (1.0 + Absolute (A) + Absolute (B))
            then
               Gradient (Hi) := F.Nan;
            end if;
         end;
      end if;
      declare
         R : constant U.Output :=
           U.Propagate
             (Nominal,
              Inputs,
              U.Usable_Gradient (Inputs, Gradient (1 .. N)),
              Correlation);
      begin
         if Warn > 0 and then R.Ok and then R.Available then
            return
              U.With_Near_Limit
                (R, Inputs (Warn).Name (1 .. Inputs (Warn).Last));
         end if;
         return R;
      end;
   end Propagate_Window;
end Ricemath_Arch_Geom.Window_Trace;
