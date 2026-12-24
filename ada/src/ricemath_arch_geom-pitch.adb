package body Ricemath_Arch_Geom.Pitch
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   function Check_Finite (Name : String; V : Real) return Error;
   function Check_Positive (Name : String; V : Real) return Error;
   function Check_Nonnegative (Name : String; V : Real) return Error;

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

   function Check_Nonnegative (Name : String; V : Real) return Error is
      E : constant Error := Check_Finite (Name, V);
   begin
      if E.Kind /= Ok then
         return E;
      elsif V >= F.Zero then
         return No_Error;
      else
         return Invalid (Name, "must be finite and not negative");
      end if;
   end Check_Nonnegative;

   function Finite (V : Real) return T.Result;

   function Finite (V : Real) return T.Result is
   begin
      if F.Is_Finite (V) then
         return T.Success (V);
      end if;
      return T.Failed (Not_Finite_Error);
   end Finite;

   function Pitch_Angle (Rise, Run : Real) return T.Result is
      E : Error := Check_Nonnegative ("rise", Rise);
   begin
      if E.Kind = Ok then
         E := Check_Positive ("run", Run);
      end if;
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      return T.Success (F.Atan2 (Rise, Run));
   end Pitch_Angle;

   function Pitch_From_Angle (Angle : Real) return T.Result is
      E : constant Error := Check_Finite ("angle", Angle);
   begin
      if E.Kind /= Ok then
         return T.Failed (E);
      elsif Angle < F.Zero or else Angle >= F.Half_Pi then
         return T.Failed (Invalid ("angle", "must be in [0, pi/2)"));
      end if;
      return Finite (F.Tan (Angle));
   end Pitch_From_Angle;

   function Slope_Factor (Pitch : Real) return T.Result is
      E : constant Error := Check_Nonnegative ("pitch", Pitch);
   begin
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      return Finite (F.Hypot (F.One, Pitch));
   end Slope_Factor;

   function Rafter_Length (Run, Pitch : Real) return T.Result is
      E : Error := Check_Positive ("run", Run);
   begin
      if E.Kind = Ok then
         E := Check_Nonnegative ("pitch", Pitch);
      end if;
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      return Finite (Run * F.Hypot (F.One, Pitch));
   end Rafter_Length;

   function Lift (X : T.Result) return U.Output is
     (if X.Ok then (Ok => True, others => <>)
      else (Ok => False, Failure => X.Failure));

   function Pitch_Angle (Rise, Run : U.Measured) return U.Output is
     (Pitch_Angle (Rise, Run, U.Identity (2)));

   function Pitch_Angle
     (Rise, Run : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result := Pitch_Angle (Rise.Value, Run.Value);
      D : constant Real :=
        Rise.Value * Rise.Value + Run.Value * Run.Value;
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      return
        U.Propagate
          (X.Value,
           [U.Make_Input ("rise", Rise, 0.0, F.Infinity),
            U.Make_Input ("run", Run, 0.0, F.Infinity)],
           [Run.Value / D, -Rise.Value / D],
           Correlation);
   end Pitch_Angle;

   function Pitch_From_Angle (Angle : U.Measured) return U.Output is
      X : constant T.Result := Pitch_From_Angle (Angle.Value);
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      return
        U.Propagate
          (X.Value,
           [U.Make_Input ("angle", Angle, 0.0, F.Half_Pi)],
           [1.0 / (F.Cos (Angle.Value) * F.Cos (Angle.Value))],
           U.Identity (1));
   end Pitch_From_Angle;

   function Slope_Factor (Pitch : U.Measured) return U.Output is
      X : constant T.Result := Slope_Factor (Pitch.Value);
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      return
        U.Propagate
          (X.Value,
           [U.Make_Input ("pitch", Pitch, 0.0, F.Infinity)],
           [Pitch.Value / F.Hypot (F.One, Pitch.Value)],
           U.Identity (1));
   end Slope_Factor;

   function Rafter_Length (Run, Pitch : U.Measured) return U.Output is
     (Rafter_Length (Run, Pitch, U.Identity (2)));

   function Rafter_Length
     (Run, Pitch : U.Measured; Correlation : U.Matrix) return U.Output
   is
      X : constant T.Result := Rafter_Length (Run.Value, Pitch.Value);
      H : constant Real := F.Hypot (F.One, Pitch.Value);
   begin
      if not X.Ok then
         return Lift (X);
      end if;
      return
        U.Propagate
          (X.Value,
           [U.Make_Input ("run", Run, 0.0, F.Infinity),
            U.Make_Input ("pitch", Pitch, 0.0, F.Infinity)],
           [H, Run.Value * (Pitch.Value / H)],
           Correlation);
   end Rafter_Length;

end Ricemath_Arch_Geom.Pitch;
