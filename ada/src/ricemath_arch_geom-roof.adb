package body Ricemath_Arch_Geom.Roof
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   function Finite (V : Real) return T.Result
   is (if F.Is_Finite (V) then T.Success (V) else T.Failed (Not_Finite_Error));
   function Finish (V : Hip) return Hip_Result;
   function Finish (V : Hip) return Hip_Result is
   begin
      if not F.All_Finite ([V.Plan_Length, V.Length, V.Pitch, V.Plan_Angle, V.Dihedral]) then
         return (Ok => False, Failure => Not_Finite_Error);
      end if;
      return (Ok => True, Value => V);
   end Finish;
   function Hip_Valley (Rise, Pitch_A, Pitch_B : Real) return Hip_Result is
      E      : Error := No_Error;
      Ra, Rb : Real;
      V      : Hip;
   begin
      F.Check_Input (E, "rise", Rise);
      F.Check_Input (E, "pitch_a", Pitch_A);
      F.Check_Input (E, "pitch_b", Pitch_B);
      if E.Kind /= Ok then
         return (Ok => False, Failure => E);
      end if;
      Ra := Rise / Pitch_A;
      Rb := Rise / Pitch_B;
      V.Plan_Length := F.Hypot (Ra, Rb);
      V.Length := F.Hypot (V.Plan_Length, Rise);
      V.Pitch := Rise / V.Plan_Length;
      V.Plan_Angle := F.Atan2 (Pitch_B, Pitch_A);
      V.Dihedral :=
        F.Atan (F.Hypot (F.Hypot (Pitch_A, Pitch_B), Pitch_A * Pitch_B));
      return Finish (V);
   end Hip_Valley;
   function Hip_Valley_At_Corner
     (Rise, Pitch_A, Pitch_B, Corner : Real) return Hip_Result
   is
      E                                    : Error := No_Error;
      Ra, Rb, S, C, X, Product, Cross, Dot : Real;
      V                                    : Hip;
   begin
      F.Check_Input (E, "rise", Rise);
      F.Check_Input (E, "pitch_a", Pitch_A);
      F.Check_Input (E, "pitch_b", Pitch_B);
      if E.Kind /= Ok then
         return (Ok => False, Failure => E);
      end if;
      if not F.Is_Finite (Corner) or else Corner <= 0.0 or else Corner >= F.Pi
      then
         return
           (Ok      => False,
            Failure =>
              Invalid ("corner", "must be finite and between 0 and pi"));
      end if;
      Ra := Rise / Pitch_A;
      Rb := Rise / Pitch_B;
      S := F.Sin (Corner);
      C := F.Cos (Corner);
      X := (Rb + Ra * C) / S;
      V.Plan_Length := F.Hypot (X, Ra);
      Product := Pitch_A * Pitch_B;
      Cross := F.Hypot (Pitch_A + Pitch_B * C, Pitch_B * S);
      Cross := F.Hypot (Cross, Product * S);
      Dot := 1.0 - Product * C;
      if not F.All_Finite ([Ra, Rb, X, V.Plan_Length, Product, Cross, Dot]) then
         return (Ok => False, Failure => Not_Finite_Error);
      end if;
      V.Length := F.Hypot (V.Plan_Length, Rise);
      V.Pitch := Rise / V.Plan_Length;
      V.Plan_Angle := F.Atan2 (Ra, X);
      V.Dihedral := F.Atan2 (Cross, Dot);
      return Finish (V);
   end Hip_Valley_At_Corner;
   function Roof_Surface_Area (Plan_Area, Pitch : Real) return T.Result is
      E : Error := No_Error;
   begin
      F.Check_Input (E, "plan_area", Plan_Area);
      F.Check_Input (E, "pitch", Pitch, Nonnegative => True);
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      return Finite (Plan_Area * F.Hypot (1.0, Pitch));
   end Roof_Surface_Area;
   function Gable_End_Area (Span, Pitch : Real) return T.Result is
      E : Error := No_Error;
      A : Real;
   begin
      F.Check_Input (E, "span", Span);
      F.Check_Input (E, "pitch", Pitch, Nonnegative => True);
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      A := Span * 0.5;
      return Finite (A * A * Pitch);
   end Gable_End_Area;
end Ricemath_Arch_Geom.Roof;
