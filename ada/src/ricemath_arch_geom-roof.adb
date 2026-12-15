package body Ricemath_Arch_Geom.Roof
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   type Reals is array (Positive range <>) of Real;
   procedure Check_Input
     (E           : in out Error;
      Name        : String;
      V           : Real;
      Nonnegative : Boolean := False;
      Finite_Only : Boolean := False);
   procedure Check_Input
     (E           : in out Error;
      Name        : String;
      V           : Real;
      Nonnegative : Boolean := False;
      Finite_Only : Boolean := False) is
   begin
      if E.Kind /= Ok then
         return;
      elsif not F.Is_Finite (V) then
         E := Invalid (Name, "must be finite");
      elsif not Finite_Only then
         if Nonnegative and then V < 0.0 then
            E := Invalid (Name, "must be finite and not negative");
         elsif not Nonnegative and then V <= 0.0 then
            E := Invalid (Name, "must be finite and greater than 0");
         end if;
      end if;
   end Check_Input;
   function Finite (V : Real) return T.Result
   is (if F.Is_Finite (V) then T.Success (V) else T.Failed (Not_Finite_Error));
   function Finish (V : Hip) return Hip_Result;
   function Finish (V : Hip) return Hip_Result is
   begin
      for X of
        Reals'([V.Plan_Length, V.Length, V.Pitch, V.Plan_Angle, V.Dihedral])
      loop
         if not F.Is_Finite (X) then
            return (Ok => False, Failure => Not_Finite_Error);
         end if;
      end loop;
      return (Ok => True, Value => V);
   end Finish;
   function Hip_Valley (Rise, Pitch_A, Pitch_B : Real) return Hip_Result is
      E      : Error := No_Error;
      Ra, Rb : Real;
      V      : Hip;
   begin
      Check_Input (E, "rise", Rise);
      Check_Input (E, "pitch_a", Pitch_A);
      Check_Input (E, "pitch_b", Pitch_B);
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
      Check_Input (E, "rise", Rise);
      Check_Input (E, "pitch_a", Pitch_A);
      Check_Input (E, "pitch_b", Pitch_B);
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
      for Y of Reals'([Ra, Rb, X, V.Plan_Length, Product, Cross, Dot]) loop
         if not F.Is_Finite (Y) then
            return (Ok => False, Failure => Not_Finite_Error);
         end if;
      end loop;
      V.Length := F.Hypot (V.Plan_Length, Rise);
      V.Pitch := Rise / V.Plan_Length;
      V.Plan_Angle := F.Atan2 (Ra, X);
      V.Dihedral := F.Atan2 (Cross, Dot);
      return Finish (V);
   end Hip_Valley_At_Corner;
   function Roof_Surface_Area (Plan_Area, Pitch : Real) return T.Result is
      E : Error := No_Error;
   begin
      Check_Input (E, "plan_area", Plan_Area);
      Check_Input (E, "pitch", Pitch, Nonnegative => True);
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      return Finite (Plan_Area * F.Hypot (1.0, Pitch));
   end Roof_Surface_Area;
   function Gable_End_Area (Span, Pitch : Real) return T.Result is
      E : Error := No_Error;
      A : Real;
   begin
      Check_Input (E, "span", Span);
      Check_Input (E, "pitch", Pitch, Nonnegative => True);
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      A := Span * 0.5;
      return Finite (A * A * Pitch);
   end Gable_End_Area;
end Ricemath_Arch_Geom.Roof;
