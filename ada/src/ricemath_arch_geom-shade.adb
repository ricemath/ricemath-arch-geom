package body Ricemath_Arch_Geom.Shade is
   use F;
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   function Finite (V : Real) return T.Result
   is (if Is_Finite (V) then T.Success (V) else T.Failed (Not_Finite_Error));
   function Clamp (V : Real) return Real is
      X : constant Real := (if V > 0.0 then V else 0.0);
   begin
      return (if X < 1.0 then X else 1.0);
   end Clamp;
   function Angle_Check
     (E         : Error;
      Name      : String;
      V, Lo, Hi : Real;
      Reason    : String;
      Open_Lo   : Boolean := False;
      Open_Hi   : Boolean := False) return Error
   is
      Checked : constant Error :=
        Check_Input (E, Name, V, Finite_Only => True);
   begin
      if Checked.Kind /= Ok then
         return Checked;
      end if;
      return
        (if V < Lo
           or else V > Hi
           or else (Open_Lo and V = Lo)
           or else (Open_Hi and V = Hi)
         then Invalid (Name, Reason)
         else No_Error);
   end Angle_Check;
   function Vertical
     (E : Error; V : Real; Strict : Boolean := False) return Error
   is (Angle_Check
         (E,
          "vertical_angle",
          V,
          0.0,
          Half_Pi,
          (if Strict then "must be in (0, pi/2)" else "must be in [0, pi/2)"),
          Strict,
          True));
   function Horizontal (E : Error; V : Real) return Error
   is (Angle_Check
         (E,
          "horizontal_angle",
          V,
          -Half_Pi,
          Half_Pi,
          "must have absolute value less than pi/2",
          True,
          True));
   function Shadow_Angles
     (Altitude, Azimuth, Wall_Azimuth : Real) return Angles_Result
   is
      E        : Error := No_Error;
      D, Cd, V : Real;
   begin
      E :=
        Angle_Check
          (E,
           "altitude",
           Altitude,
           -Half_Pi,
           Half_Pi,
           "must be in [-pi/2, pi/2]");
      E :=
        Angle_Check
          (E, "azimuth", Azimuth, -Tau, Tau, "must be in [-TAU, TAU]");
      E :=
        Angle_Check
          (E,
           "wall_azimuth",
           Wall_Azimuth,
           -Tau,
           Tau,
           "must be in [-TAU, TAU]");
      if E.Kind /= Ok then
         return (False, E);
      end if;
      D := Azimuth - Wall_Azimuth;
      for I in 1 .. 2 loop
         if D > Pi then
            D := D - Tau;
         end if;
      end loop;
      for I in 1 .. 2 loop
         if D <= -Pi then
            D := D + Tau;
         end if;
      end loop;
      Cd := Cos (D);
      V := Atan2 (Sin (Altitude), Cos (Altitude) * Cd);
      return
        (if All_Finite ([D, V])
         then (True, (D, V, Altitude > 0.0 and Cd > 0.0))
         else (False, Not_Finite_Error));
   end Shadow_Angles;
   function Overhang_Shade
     (Projection, Gap, Height, Vertical_Angle : Real) return T.Result
   is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "projection", Projection);
      E := Check_Input (E, "gap", Gap, Nonnegative => True);
      E := Check_Input (E, "height", Height);
      E := Vertical (E, Vertical_Angle);
      return
        (if E.Kind /= Ok
         then T.Failed (E)
         else
           Finite
             (Clamp ((Projection * Tan (Vertical_Angle) - Gap) / Height)));
   end Overhang_Shade;
   function Overhang_Projection
     (Gap, Height, Vertical_Angle, Fraction : Real) return T.Result
   is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "gap", Gap, Nonnegative => True);
      E := Check_Input (E, "height", Height);
      E := Vertical (E, Vertical_Angle, True);
      E :=
        Angle_Check (E, "fraction", Fraction, 0.0, 1.0, "must be in [0, 1]");
      return
        (if E.Kind /= Ok
         then T.Failed (E)
         else Finite ((Gap + Fraction * Height) / Tan (Vertical_Angle)));
   end Overhang_Projection;
   function Fin_Shade
     (Projection, Gap, Width, Horizontal_Angle : Real) return T.Result
   is
      E : Error := No_Error;
   begin
      E := Check_Input (E, "projection", Projection);
      E := Check_Input (E, "gap", Gap, Nonnegative => True);
      E := Check_Input (E, "width", Width);
      E := Horizontal (E, Horizontal_Angle);
      return
        (if E.Kind /= Ok
         then T.Failed (E)
         else
           Finite
             (Clamp
                ((Projection * abs Tan (Horizontal_Angle) - Gap) / Width)));
   end Fin_Shade;
   function Finite_Overhang_Shade
     (Overhang                                        : T.Finite_Overhang;
      Width, Height, Vertical_Angle, Horizontal_Angle : Real) return T.Result
   is
      E       : Error := No_Error;
      V,
      Reach,
      Tangent,
      Extension,
      Span,
      Bottom,
      Plateau,
      Full,
      Last,
      Product : Real;
      function Clip (X : Real) return Real
      is (Minimum (Maximum (X, 0.0), Width));
      function Shaded (X : Real) return Real
      is (Clamp
            ((Minimum (Overhang.Projection, (Span - X) / Tangent)
              * V
              - Overhang.Gap)
             / Height));
   begin
      E := Check_Input (E, "projection", Overhang.Projection);
      E := Check_Input (E, "width", Width);
      E := Check_Input (E, "height", Height);
      E := Check_Input (E, "gap", Overhang.Gap, Nonnegative => True);
      E := Check_Input (E, "left", Overhang.Left, Nonnegative => True);
      E := Check_Input (E, "right", Overhang.Right, Nonnegative => True);
      E := Vertical (E, Vertical_Angle);
      E := Horizontal (E, Horizontal_Angle);
      if E.Kind /= Ok then
         return T.Failed (E);
      end if;
      V := Tan (Vertical_Angle);
      Reach := Overhang.Projection * V;
      if not Is_Finite (Reach) then
         return T.Failed (Not_Finite_Error);
      end if;
      if Reach <= Overhang.Gap then
         return T.Success (0.0);
      end if;
      Tangent := abs Tan (Horizontal_Angle);
      if Tangent = 0.0 then
         return T.Success (Clamp ((Reach - Overhang.Gap) / Height));
      end if;
      Extension :=
        (if Horizontal_Angle > 0.0 then Overhang.Right else Overhang.Left);
      Span := Width + Extension;
      Bottom := Overhang.Gap + Height;
      if not All_Finite ([Span, Bottom]) then
         return T.Failed (Not_Finite_Error);
      end if;
      Plateau := Clamp ((Reach - Overhang.Gap) / Height);
      Product := Minimum (Overhang.Projection, Bottom / V) * Tangent;
      if not Is_Finite (Product) then
         return T.Failed (Not_Finite_Error);
      end if;
      Full := Clip (Span - Product);
      Last := Clip (Span - Overhang.Gap / V * Tangent);
      return
        Finite
          (Clamp
             (Full
              / Width
              * Plateau
              + (Last - Full)
                / Width
                * (Shaded (Full) * 0.5 + Shaded (Last) * 0.5)));
   end Finite_Overhang_Shade;
end Ricemath_Arch_Geom.Shade;
