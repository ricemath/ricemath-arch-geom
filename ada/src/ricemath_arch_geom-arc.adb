package body Ricemath_Arch_Geom.Arc
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   function Check_Finite (Name : String; V : Real) return Error;
   function Check_Positive (Name : String; V : Real) return Error;
   function Complete (Radius, Angle, Chord, Rise : Real) return Segment_Result;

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

   function Complete (Radius, Angle, Chord, Rise : Real) return Segment_Result
   is
      Arc_Length : constant Real := Radius * Angle;
      Area       : constant Real := ((Radius * Seg (Angle)) * Radius) * F.Half;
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

   function Arc_From_Radius_Angle (Radius, Angle : Real) return Segment_Result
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
         S4    : constant Real := F.Sin (Angle * F.From_F64 (0.25));
         Chord : constant Real := F.Two * Radius * F.Sin (Angle * F.Half);
         Rise  : constant Real := F.Two * Radius * S4 * S4;
      begin
         return Complete (Radius, Angle, Chord, Rise);
      end;
   end Arc_From_Radius_Angle;

   type Gradient_Table is array (1 .. 6) of U.Real_Array (1 .. 2);

   function Pack
     (X           : Segment;
      Ins         : U.Input_Array;
      G           : Gradient_Table;
      Correlation : U.Matrix) return Measured_Segment;

   function Pack
     (X           : Segment;
      Ins         : U.Input_Array;
      G           : Gradient_Table;
      Correlation : U.Matrix) return Measured_Segment
   is
      function One (V : Real; K : Positive) return U.Output
      is (U.Propagate (V, Ins, U.Usable_Gradient (Ins, G (K)), Correlation));
   begin
      return
        (Ok         => True,
         Radius     => One (X.Radius, 1),
         Angle      => One (X.Angle, 2),
         Chord      => One (X.Chord, 3),
         Rise       => One (X.Rise, 4),
         Arc_Length => One (X.Arc_Length, 5),
         Area       => One (X.Area, 6));
   end Pack;

   function Arc_From_Chord_Rise
     (Chord, Rise : U.Measured) return Measured_Segment
   is (Arc_From_Chord_Rise (Chord, Rise, U.Identity (2)));

   function Arc_From_Chord_Rise
     (Chord, Rise : U.Measured; Correlation : U.Matrix) return Measured_Segment
   is
      X : constant Segment_Result :=
        Arc_From_Chord_Rise (Chord.Value, Rise.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         C   : constant Real := Chord.Value;
         S   : constant Real := Rise.Value;
         R   : constant Real := X.Value.Radius;
         A   : constant Real := X.Value.Angle;
         Q   : constant Real := F.Two * S / C;
         K   : constant Real := 4.0 / (1.0 + Q * Q);
         DRC : constant Real := C / (4.0 * S);
         DRS : constant Real := (1.0 - C * C / (4.0 * S * S)) / 2.0;
         DAC : constant Real := K * (-F.Two * S / (C * C));
         DAS : constant Real := K * (F.Two / C);
         DS  : constant Real := R * (A - F.Sin (A));
         DA  : constant Real := R * R * (1.0 - F.Cos (A)) / 2.0;
         Ins : constant U.Input_Array :=
           [U.Make_Input ("chord", Chord, 0.0, F.Infinity),
            U.Make_Input ("rise", Rise, 0.0, F.Infinity)];
      begin
         return
           Pack
             (X.Value,
              Ins,
              [[DRC, DRS],
               [DAC, DAS],
               [1.0, 0.0],
               [0.0, 1.0],
               [A * DRC + R * DAC, A * DRS + R * DAS],
               [DS * DRC + DA * DAC, DS * DRS + DA * DAS]],
              Correlation);
      end;
   end Arc_From_Chord_Rise;

   function Arc_From_Radius_Angle
     (Radius, Angle : U.Measured) return Measured_Segment
   is (Arc_From_Radius_Angle (Radius, Angle, U.Identity (2)));

   function Arc_From_Radius_Angle
     (Radius, Angle : U.Measured; Correlation : U.Matrix)
      return Measured_Segment
   is
      X : constant Segment_Result :=
        Arc_From_Radius_Angle (Radius.Value, Angle.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         R   : constant Real := Radius.Value;
         A   : constant Real := Angle.Value;
         S2  : constant Real := F.Sin (A * F.Half);
         C2  : constant Real := F.Cos (A * F.Half);
         S4  : constant Real := F.Sin (A * 0.25);
         C4  : constant Real := F.Cos (A * 0.25);
         Ins : constant U.Input_Array :=
           [U.Make_Input ("radius", Radius, 0.0, F.Infinity),
            U.Make_Input ("angle", Angle, 0.0, F.Tau)];
      begin
         return
           Pack
             (X.Value,
              Ins,
              [[1.0, 0.0],
               [0.0, 1.0],
               [F.Two * S2, R * C2],
               [F.Two * S4 * S4, R * S4 * C4],
               [A, R],
               [R * (A - F.Sin (A)), R * R * (1.0 - F.Cos (A)) / 2.0]],
              Correlation);
      end;
   end Arc_From_Radius_Angle;

end Ricemath_Arch_Geom.Arc;
