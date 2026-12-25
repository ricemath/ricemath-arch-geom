package body Ricemath_Arch_Geom.Roof is
   use F;
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   function Finite (V : Real) return T.Result
   is (if Is_Finite (V) then T.Success (V) else T.Failed (Not_Finite_Error));
   function Finish (V : Hip) return Hip_Result
   is (if All_Finite
            ([V.Plan_Length, V.Length, V.Pitch, V.Plan_Angle, V.Dihedral])
       then (True, V)
       else (False, Not_Finite_Error));
   function Hip_Valley (Rise, Pitch_A, Pitch_B : Real) return Hip_Result is
      E      : Error := No_Error;
      Ra, Rb : Real;
      V      : Hip;
   begin
      E := Check_Input (E, "rise", Rise);
      E := Check_Input (E, "pitch_a", Pitch_A);
      E := Check_Input (E, "pitch_b", Pitch_B);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      Ra := Rise / Pitch_A;
      Rb := Rise / Pitch_B;
      V.Plan_Length := Hypot (Ra, Rb);
      V.Length := Hypot (V.Plan_Length, Rise);
      V.Pitch := Rise / V.Plan_Length;
      V.Plan_Angle := Atan2 (Pitch_B, Pitch_A);
      V.Dihedral := Atan (Hypot (Hypot (Pitch_A, Pitch_B), Pitch_A * Pitch_B));
      return Finish (V);
   end Hip_Valley;
   function Hip_Valley_At_Corner
     (Rise, Pitch_A, Pitch_B, Corner : Real) return Hip_Result
   is
      E                                    : Error := No_Error;
      Ra, Rb, S, C, X, Product, Cross, Dot : Real;
      V                                    : Hip;
   begin
      E := Check_Input (E, "rise", Rise);
      E := Check_Input (E, "pitch_a", Pitch_A);
      E := Check_Input (E, "pitch_b", Pitch_B);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      if not Is_Finite (Corner) or else Corner <= 0.0 or else Corner >= Pi then
         return
           (False, Invalid ("corner", "must be finite and between 0 and pi"));
      end if;
      Ra := Rise / Pitch_A;
      Rb := Rise / Pitch_B;
      S := Sin (Corner);
      C := Cos (Corner);
      X := (Rb + Ra * C) / S;
      V.Plan_Length := Hypot (X, Ra);
      Product := Pitch_A * Pitch_B;
      Cross := Hypot (Pitch_A + Pitch_B * C, Pitch_B * S);
      Cross := Hypot (Cross, Product * S);
      Dot := 1.0 - Product * C;
      if not All_Finite ([Ra, Rb, X, V.Plan_Length, Product, Cross, Dot]) then
         return (False, Not_Finite_Error);
      end if;
      V.Length := Hypot (V.Plan_Length, Rise);
      V.Pitch := Rise / V.Plan_Length;
      V.Plan_Angle := Atan2 (Ra, X);
      V.Dihedral := Atan2 (Cross, Dot);
      return Finish (V);
   end Hip_Valley_At_Corner;
   function Roof_Surface_Area (Plan_Area, Pitch : Real) return T.Result is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "plan_area", Plan_Area);
      E := Check_Input (E, "pitch", Pitch, Nonnegative => True);
      return
        (if E.Kind /= Ok
         then T.Failed (E)
         else Finite (Plan_Area * Hypot (1.0, Pitch)));
   end Roof_Surface_Area;
   function Gable_End_Area (Span, Pitch : Real) return T.Result is
      E : Error := No_Error;
      A : Real;
   begin
      E := Check_Input (E, "span", Span);
      E := Check_Input (E, "pitch", Pitch, Nonnegative => True);
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      A := Span * 0.5;
      return Finite (A * A * Pitch);
   end Gable_End_Area;
   function Roof_Surface_Area (Plan_Area, Pitch : U.Measured) return U.Output
   is (Roof_Surface_Area (Plan_Area, Pitch, U.Identity (2)));

   function Roof_Surface_Area
     (Plan_Area, Pitch : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Roof_Surface_Area (Plan_Area.Value, Pitch.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         H   : constant Real := F.Hypot (1.0, Pitch.Value);
         Ins : constant U.Input_Array :=
           [U.Make_Input ("plan_area", Plan_Area, 0.0, F.Infinity),
            U.Make_Input ("pitch", Pitch, 0.0, F.Infinity)];
      begin
         return
           U.Propagate
             (X.Value,
              Ins,
              U.Usable_Gradient (Ins, [H, Plan_Area.Value * Pitch.Value / H]),
              Correlation);
      end;
   end Roof_Surface_Area;

   function Gable_End_Area (Span, Pitch : U.Measured) return U.Output
   is (Gable_End_Area (Span, Pitch, U.Identity (2)));

   function Gable_End_Area
     (Span, Pitch : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result := Gable_End_Area (Span.Value, Pitch.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      return
        U.Propagate
          (X.Value,
           [U.Make_Input ("span", Span, 0.0, F.Infinity),
            U.Make_Input ("pitch", Pitch, 0.0, F.Infinity)],
           [Span.Value * Pitch.Value / 2.0, Span.Value * Span.Value / 4.0],
           Correlation);
   end Gable_End_Area;

   --  Forward-mode derivatives over up to four inputs, for the gradients.
   type Dual is record
      V : Real;
      G : U.Real_Array (1 .. 4);
   end record;

   function Var (X : Real; K : Positive) return Dual
   is (V => X, G => [for I in 1 .. 4 => (if I = K then 1.0 else 0.0)]);
   function Lit (X : Real) return Dual
   is (V => X, G => [others => 0.0]);
   function "+" (A, B : Dual) return Dual
   is (V => A.V + B.V, G => [for I in 1 .. 4 => A.G (I) + B.G (I)]);
   function "-" (A, B : Dual) return Dual
   is (V => A.V - B.V, G => [for I in 1 .. 4 => A.G (I) - B.G (I)]);
   function "*" (A, B : Dual) return Dual
   is (V => A.V * B.V,
       G => [for I in 1 .. 4 => A.G (I) * B.V + A.V * B.G (I)]);
   function "/" (A, B : Dual) return Dual
   is (V => A.V / B.V,
       G =>
         [for I in 1 .. 4 =>
            (A.G (I) * B.V - A.V * B.G (I)) / (B.V * B.V)]);
   function Dual_Hypot (A, B : Dual) return Dual
   is (V => Hypot (A.V, B.V),
       G =>
         [for I in 1 .. 4 =>
            (A.V * A.G (I) + B.V * B.G (I)) / Hypot (A.V, B.V)]);
   function Dual_Atan2 (Y, X : Dual) return Dual
   is (V => Atan2 (Y.V, X.V),
       G =>
         [for I in 1 .. 4 =>
            (X.V * Y.G (I) - Y.V * X.G (I)) / (X.V * X.V + Y.V * Y.V)]);
   function Dual_Atan (A : Dual) return Dual
   is (V => Atan (A.V),
       G => [for I in 1 .. 4 => A.G (I) / (1.0 + A.V * A.V)]);
   function Dual_Sin (A : Dual) return Dual
   is (V => Sin (A.V), G => [for I in 1 .. 4 => Cos (A.V) * A.G (I)]);
   function Dual_Cos (A : Dual) return Dual
   is (V => Cos (A.V), G => [for I in 1 .. 4 => -Sin (A.V) * A.G (I)]);

   function Hip_Valley
     (Rise, Pitch_A, Pitch_B : U.Measured) return Measured_Hip
   is (Hip_Valley (Rise, Pitch_A, Pitch_B, U.Identity (3)));

   function Hip_Valley
     (Rise, Pitch_A, Pitch_B : U.Measured; Correlation : U.Matrix)
      return Measured_Hip
   is
      X : constant Hip_Result :=
        Hip_Valley (Rise.Value, Pitch_A.Value, Pitch_B.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         R    : constant Dual := Var (Rise.Value, 1);
         A    : constant Dual := Var (Pitch_A.Value, 2);
         B    : constant Dual := Var (Pitch_B.Value, 3);
         Plan : constant Dual := Dual_Hypot (R / A, R / B);
         AB   : constant Dual := A * B;
         Ins  : constant U.Input_Array :=
           [U.Make_Input ("rise", Rise, 0.0, Infinity),
            U.Make_Input ("pitch_a", Pitch_A, 0.0, Infinity),
            U.Make_Input ("pitch_b", Pitch_B, 0.0, Infinity)];
         function One (Value : Real; D : Dual) return U.Output
         is (U.Propagate
               (Value,
                Ins,
                U.Usable_Gradient (Ins, D.G (1 .. 3)),
                Correlation));
      begin
         return
           (Ok          => True,
            Plan_Length => One (X.Value.Plan_Length, Plan),
            Length      => One (X.Value.Length, Dual_Hypot (Plan, R)),
            Pitch       => One (X.Value.Pitch, R / Plan),
            Plan_Angle  => One (X.Value.Plan_Angle, Dual_Atan2 (B, A)),
            Dihedral    =>
              One
                (X.Value.Dihedral,
                 Dual_Atan (Dual_Hypot (Dual_Hypot (A, B), AB))));
      end;
   end Hip_Valley;

   function Hip_Valley_At_Corner
     (Rise, Pitch_A, Pitch_B, Corner : U.Measured) return Measured_Hip
   is (Hip_Valley_At_Corner
         (Rise, Pitch_A, Pitch_B, Corner, U.Identity (4)));

   function Hip_Valley_At_Corner
     (Rise, Pitch_A, Pitch_B, Corner : U.Measured; Correlation : U.Matrix)
      return Measured_Hip
   is
      X : constant Hip_Result :=
        Hip_Valley_At_Corner
          (Rise.Value, Pitch_A.Value, Pitch_B.Value, Corner.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         R    : constant Dual := Var (Rise.Value, 1);
         A    : constant Dual := Var (Pitch_A.Value, 2);
         B    : constant Dual := Var (Pitch_B.Value, 3);
         Co   : constant Dual := Var (Corner.Value, 4);
         S    : constant Dual := Dual_Sin (Co);
         C    : constant Dual := Dual_Cos (Co);
         RA   : constant Dual := R / A;
         RB   : constant Dual := R / B;
         PX   : constant Dual := (RB + RA * C) / S;
         Plan : constant Dual := Dual_Hypot (PX, RA);
         AB   : constant Dual := A * B;
         Cross : constant Dual :=
           Dual_Hypot
             (Dual_Hypot (A + B * C, B * S), AB * S);
         Ins  : constant U.Input_Array :=
           [U.Make_Input ("rise", Rise, 0.0, Infinity),
            U.Make_Input ("pitch_a", Pitch_A, 0.0, Infinity),
            U.Make_Input ("pitch_b", Pitch_B, 0.0, Infinity),
            U.Make_Input ("corner", Corner, 0.0, Pi)];
         function One (Value : Real; D : Dual) return U.Output
         is (U.Propagate
               (Value, Ins, U.Usable_Gradient (Ins, D.G), Correlation));
      begin
         return
           (Ok          => True,
            Plan_Length => One (X.Value.Plan_Length, Plan),
            Length      => One (X.Value.Length, Dual_Hypot (Plan, R)),
            Pitch       => One (X.Value.Pitch, R / Plan),
            Plan_Angle  => One (X.Value.Plan_Angle, Dual_Atan2 (RA, PX)),
            Dihedral    =>
              One
                (X.Value.Dihedral,
                 Dual_Atan2 (Cross, Lit (1.0) - AB * C)));
      end;
   end Hip_Valley_At_Corner;
end Ricemath_Arch_Geom.Roof;
