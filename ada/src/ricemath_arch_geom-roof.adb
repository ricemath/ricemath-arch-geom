package body Ricemath_Arch_Geom.Roof
  with SPARK_Mode => Off
is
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
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      return Finite (Plan_Area * Hypot (1.0, Pitch));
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
end Ricemath_Arch_Geom.Roof;
