package body Ricemath_Arch_Geom.Arc with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   function Check_Finite (Name : String; V : Real) return Error;
   function Check_Positive (Name : String; V : Real) return Error;
   function Complete
     (Radius, Angle, Chord, Rise : Real) return Segment_Result;

   function Check_Finite (Name : String; V : Real) return Error is
   begin
      if F.Is_Finite (V) then
         return No_Error;
      end if;
      return Invalid (Name, "must be finite");
   end Check_Finite;

   function Check_Positive (Name : String; V : Real) return Error is
      E : constant Error := Check_Finite (Name, V);
   begin
      if E.Kind /= Ok then
         return E;
      elsif V > F.Zero then
         return No_Error;
      else
         return Invalid (Name, "must be finite and greater than 0");
      end if;
   end Check_Positive;

   function Failed (E : Error) return Segment_Result
   is (Ok => False, Failure => E);

   function Segment_Series (A : Real) return Real is
      Q : constant Real := A * A;
      D : Real := A * Q / 6.0;
      S : Real := D;
   begin
      for K in 1 .. 12 loop
         D := (-D) * Q / Real ((2 * K + 2) * (2 * K + 3));
         S := S + D;
         exit when abs D <= F.Epsilon * abs S;
      end loop;
      return S;
   end Segment_Series;

   function Seg (A : Real) return Real
   is (if A < F.One then Segment_Series (A) else A - F.Sin (A));

   function Complete
     (Radius, Angle, Chord, Rise : Real) return Segment_Result
   is
      Arc_Length : constant Real := Radius * Angle;
      Area       : constant Real :=
        ((Radius * Seg (Angle)) * Radius) * F.Half;
      type Field_List is array (1 .. 6) of Real;
      Fields     : constant Field_List :=
        [Radius, Angle, Chord, Rise, Arc_Length, Area];
   begin
      for V of Fields loop
         if not F.Is_Finite (V) then
            return Failed (Not_Finite_Error);
         end if;
      end loop;
      return
        (Ok    => True,
         Value =>
           (Radius     => Radius,
            Angle      => Angle,
            Chord      => Chord,
            Rise       => Rise,
            Arc_Length => Arc_Length,
            Area       => Area));
   end Complete;

   function Arc_From_Chord_Rise (Chord, Rise : Real) return Segment_Result is
      E : Error := Check_Positive ("chord", Chord);
   begin
      if E.Kind = Ok then
         E := Check_Positive ("rise", Rise);
      end if;
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      declare
         H      : constant Real := Chord * F.Half;
         Radius : constant Real := (H * (H / Rise) + Rise) * F.Half;
         Angle  : constant Real := 4.0 * F.Atan (Rise / H);
      begin
         return Complete (Radius, Angle, Chord, Rise);
      end;
   end Arc_From_Chord_Rise;

   function Arc_From_Radius_Angle
     (Radius, Angle : Real) return Segment_Result
   is
      E : Error := Check_Positive ("radius", Radius);
   begin
      if E.Kind = Ok then
         E := Check_Finite ("angle", Angle);
      end if;
      if E.Kind = Ok and then (Angle <= F.Zero or else Angle >= F.Tau) then
         E := Invalid ("angle", "must be in (0, 2 pi)");
      end if;
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      declare
         S4    : constant Real := F.Sin (Angle * 0.25);
         Chord : constant Real := F.Two * Radius * F.Sin (Angle * F.Half);
         Rise  : constant Real := F.Two * Radius * S4 * S4;
      begin
         return Complete (Radius, Angle, Chord, Rise);
      end;
   end Arc_From_Radius_Angle;

end Ricemath_Arch_Geom.Arc;
