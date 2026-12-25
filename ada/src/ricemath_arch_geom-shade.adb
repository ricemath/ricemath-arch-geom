package body Ricemath_Arch_Geom.Shade is
   use F;
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   function Finite (V : Real) return T.Result
   is (if Is_Finite (V) then T.Success (V) else T.Failed (Not_Finite_Error));
   function Clamp (V : Real) return Real
   is (if V > 0.0 then (if V < 1.0 then V else 1.0) else 0.0);
   function Angle_Check
     (E         : Error;
      Name      : String;
      V, Lo, Hi : Real;
      Reason    : String;
      Open_Lo   : Boolean := False;
      Open_Hi   : Boolean := False) return Error
   is (if E.Kind /= Ok
       then E
       elsif not Is_Finite (V)
       then Invalid (Name, "must be finite")
       elsif V < Lo
         or else V > Hi
         or else (Open_Lo and V = Lo)
         or else (Open_Hi and V = Hi)
       then Invalid (Name, Reason)
       else No_Error);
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
      E                                       : Error := No_Error;
      V, Reach, Tangent, Span, Bottom         : Real;
      Extension, Plateau, Full, Last, Product : Real;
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

   function Spread
     (Ins : U.Input_Array; G : U.Real_Array; C : U.Matrix) return Real;
   function Shaded_Output
     (Nominal : Real;
      Ins     : U.Input_Array;
      V       : Real;
      G       : U.Real_Array;
      C       : U.Matrix;
      Kink    : Boolean := False) return U.Output;

   function Spread
     (Ins : U.Input_Array; G : U.Real_Array; C : U.Matrix) return Real
   is
      O : constant U.Output := U.Propagate (0.0, Ins, G, C);
   begin
      return (if O.Ok and then O.Available then O.Deviation else 0.0);
   end Spread;
   --  Standard deviation of the linear term of a gradient: the same sum as
   --  the sigma of the Rust core.

   function Shaded_Output
     (Nominal : Real;
      Ins     : U.Input_Array;
      V       : Real;
      G       : U.Real_Array;
      C       : U.Matrix;
      Kink    : Boolean := False) return U.Output
   is
      S     : constant Real := 2.0 * Spread (Ins, G, C);
      Near  : constant Boolean :=
        S > 0.0
        and then ((V - S <= 0.0 and then V + S >= 0.0)
                  or else (V - S <= 1.0 and then V + S >= 1.0));
      Z     : constant U.Real_Array (G'Range) := [others => 0.0];
      Use_G : constant U.Real_Array :=
        (if (V >= 0.0 and then V <= 1.0) or else Near then G else Z);
      Out_G : U.Real_Array := Use_G;
   begin
      if Kink then
         Out_G (Out_G'Last) := F.Nan;
      end if;
      declare
         R : constant U.Output :=
           U.Propagate (Nominal, Ins, U.Usable_Gradient (Ins, Out_G), C);
      begin
         if Near and then R.Ok and then R.Available then
            return U.With_Near_Limit (R, "projection");
         end if;
         return R;
      end;
   end Shaded_Output;

   function Overhang_Shade
     (Projection, Gap, Height, Vertical_Angle : U.Measured) return U.Output
   is (Overhang_Shade
         (Projection, Gap, Height, Vertical_Angle, U.Identity (4)));

   function Overhang_Shade
     (Projection, Gap, Height, Vertical_Angle : U.Measured;
      Correlation                             : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Overhang_Shade
          (Projection.Value, Gap.Value, Height.Value, Vertical_Angle.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         P   : constant Real := Projection.Value;
         Tn  : constant Real :=
           Sin (Vertical_Angle.Value) / Cos (Vertical_Angle.Value);
         Cs  : constant Real := Cos (Vertical_Angle.Value);
         H   : constant Real := Height.Value;
         V   : constant Real := (P * Tn - Gap.Value) / H;
         Ins : constant U.Input_Array :=
           [U.Make_Input ("projection", Projection, 0.0, Infinity),
            U.Make_Input ("gap", Gap, 0.0, Infinity),
            U.Make_Input ("height", Height, 0.0, Infinity),
            U.Make_Input ("vertical_angle", Vertical_Angle, 0.0, Half_Pi)];
      begin
         return
           Shaded_Output
             (X.Value,
              Ins,
              V,
              [Tn / H, -1.0 / H, -V / H, P / (Cs * Cs) / H],
              Correlation);
      end;
   end Overhang_Shade;

   function Overhang_Projection
     (Gap, Height, Vertical_Angle, Fraction : U.Measured) return U.Output
   is (Overhang_Projection
         (Gap, Height, Vertical_Angle, Fraction, U.Identity (4)));

   function Overhang_Projection
     (Gap, Height, Vertical_Angle, Fraction : U.Measured;
      Correlation                           : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Overhang_Projection
          (Gap.Value, Height.Value, Vertical_Angle.Value, Fraction.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         S   : constant Real := Sin (Vertical_Angle.Value);
         C   : constant Real := Cos (Vertical_Angle.Value);
         Q   : constant Real := Gap.Value + Fraction.Value * Height.Value;
         Ins : constant U.Input_Array :=
           [U.Make_Input ("gap", Gap, 0.0, Infinity),
            U.Make_Input ("height", Height, 0.0, Infinity),
            U.Make_Input ("vertical_angle", Vertical_Angle, 0.0, Half_Pi),
            U.Make_Input ("fraction", Fraction, 0.0, 1.0)];
      begin
         return
           U.Propagate
             (X.Value,
              Ins,
              U.Usable_Gradient
                (Ins,
                 [C / S,
                  Fraction.Value * C / S,
                  -Q / (S * S),
                  Height.Value * C / S]),
              Correlation);
      end;
   end Overhang_Projection;

   function Fin_Shade
     (Projection, Gap, Width, Horizontal_Angle : U.Measured) return U.Output
   is (Fin_Shade (Projection, Gap, Width, Horizontal_Angle, U.Identity (4)));

   function Fin_Shade
     (Projection, Gap, Width, Horizontal_Angle : U.Measured;
      Correlation                              : U.Matrix) return U.Output
   is
      X : constant T.Result :=
        Fin_Shade
          (Projection.Value, Gap.Value, Width.Value, Horizontal_Angle.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         A     : constant Real := Horizontal_Angle.Value;
         Sg    : constant Real := (if A < 0.0 then -1.0 else 1.0);
         Cs    : constant Real := Cos (A);
         Tn    : constant Real := Sg * (Sin (A) / Cs);
         W     : constant Real := Width.Value;
         P     : constant Real := Projection.Value;
         V     : constant Real := (P * Tn - Gap.Value) / W;
         Ins   : constant U.Input_Array :=
           [U.Make_Input ("projection", Projection, 0.0, Infinity),
            U.Make_Input ("gap", Gap, 0.0, Infinity),
            U.Make_Input ("width", Width, 0.0, Infinity),
            U.Make_Input
              ("horizontal_angle", Horizontal_Angle, -Half_Pi, Half_Pi)];
         G     : constant U.Real_Array :=
           [Tn / W, -1.0 / W, -V / W, P * Sg / (Cs * Cs) / W];
         Sd    : constant Real := Horizontal_Angle.Std_Dev;
         Reach : constant Real := P * Tan (Absolute (A) + 2.0 * Sd);
         Kink  : constant Boolean :=
           (A = 0.0 and then Gap.Value = 0.0)
           or else (Sd > 0.0
                    and then Absolute (A) <= 2.0 * Sd
                    and then Gap.Value < Reach);
      begin
         return Shaded_Output (X.Value, Ins, V, G, Correlation, Kink);
      end;
   end Fin_Shade;
   function Shadow_Angles
     (Altitude, Azimuth, Wall_Azimuth : U.Measured) return Measured_Angles
   is (Shadow_Angles (Altitude, Azimuth, Wall_Azimuth, U.Identity (3)));

   function Shadow_Angles
     (Altitude, Azimuth, Wall_Azimuth : U.Measured; Correlation : U.Matrix)
      return Measured_Angles
   is
      X : constant Angles_Result :=
        Shadow_Angles (Altitude.Value, Azimuth.Value, Wall_Azimuth.Value);
      function Sigma (G : U.Real_Array) return Real;
      function Sigma (G : U.Real_Array) return Real is
         Std : constant U.Real_Array :=
           [Altitude.Std_Dev, Azimuth.Std_Dev, Wall_Azimuth.Std_Dev];
         V   : Real := 0.0;
      begin
         for I in 1 .. 3 loop
            for J in 1 .. 3 loop
               V := V + G (I) * Std (I) * Correlation (I, J) * Std (J) * G (J);
            end loop;
         end loop;
         return Sqrt (Maximum (V, 0.0));
      end Sigma;
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      declare
         Ins    : constant U.Input_Array :=
           [U.Make_Input ("altitude", Altitude, -Half_Pi, Half_Pi),
            U.Make_Input ("azimuth", Azimuth, -Tau, Tau),
            U.Make_Input ("wall_azimuth", Wall_Azimuth, -Tau, Tau)];
         Raw    : constant Real := Azimuth.Value - Wall_Azimuth.Value;
         Gd     : constant U.Real_Array := [0.0, 1.0, -1.0];
         Sd     : constant Real := Sigma (Gd);
         Wrap   : constant Real :=
           (Real'Rounding ((Raw / Pi - 1.0) / 2.0) * 2.0 + 1.0) * Pi;
         Al     : constant Real := Altitude.Value;
         Y      : constant Real := Sin (Al);
         Cx     : constant Real := Cos (Al);
         C      : constant Real := Cos (Raw);
         Xv     : constant Real := Cx * C;
         Gy     : constant U.Real_Array := [Cx, 0.0, 0.0];
         Gx     : constant U.Real_Array :=
           [-Y * C, -Cx * Sin (Raw), Cx * Sin (Raw)];
         Spread : constant Real := Hypot (Sigma (Gy), Sigma (Gx));
         Reach  : constant Real := Hypot (Y, Xv);
         D2     : constant Real := Y * Y + Xv * Xv;
         Gv     : constant U.Real_Array :=
           [(Xv * Gy (1) - Y * Gx (1)) / D2,
            (Xv * Gy (2) - Y * Gx (2)) / D2,
            (Xv * Gy (3) - Y * Gx (3)) / D2];
         H_Bad  : constant Boolean :=
           Sd > 0.0 and then Absolute (Raw - Wrap) <= 2.0 * Sd;
         V_Bad  : constant Boolean :=
           Reach = 0.0 or else (Spread > 0.0 and then Reach <= 2.0 * Spread);
         H_Out  : constant U.Output :=
           (if H_Bad
            then
              U.Unavailable_Output
                (X.Value.Horizontal,
                 3,
                 "azimuth difference wraps within two standard deviations")
            else
              U.Propagate
                (X.Value.Horizontal,
                 Ins,
                 U.Usable_Gradient (Ins, Gd),
                 Correlation));
         V_Out  : constant U.Output :=
           (if V_Bad
            then
              U.Unavailable_Output
                (X.Value.Vertical,
                 3,
                 "vertical angle has no single slope where altitude and the "
                 & "horizontal cosine are both near 0")
            else
              U.Propagate
                (X.Value.Vertical,
                 Ins,
                 U.Usable_Gradient (Ins, Gv),
                 Correlation));
      begin
         if not H_Out.Ok then
            return (Ok => False, Failure => H_Out.Failure);
         end if;
         return
           (Ok         => True,
            Horizontal => H_Out,
            Vertical   => V_Out,
            Facing     => X.Value.Facing);
      end;
   end Shadow_Angles;

   function Finite_Overhang_Shade
     (Overhang                                        : Measured_Overhang;
      Width, Height, Vertical_Angle, Horizontal_Angle : U.Measured)
      return U.Output
   is (Finite_Overhang_Shade
         (Overhang,
          Width,
          Height,
          Vertical_Angle,
          Horizontal_Angle,
          U.Identity (8)));

   function Finite_Overhang_Shade
     (Overhang                                        : Measured_Overhang;
      Width, Height, Vertical_Angle, Horizontal_Angle : U.Measured;
      Correlation                                     : U.Matrix)
      return U.Output
   is
      X : constant T.Result :=
        Finite_Overhang_Shade
          ((Projection => Overhang.Projection.Value,
            Gap        => Overhang.Gap.Value,
            Left       => Overhang.Left.Value,
            Right      => Overhang.Right.Value),
           Width.Value,
           Height.Value,
           Vertical_Angle.Value,
           Horizontal_Angle.Value);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      end if;
      return
        W.Propagate_Window
          (X.Value,
           [U.Make_Input ("projection", Overhang.Projection, 0.0, Infinity),
            U.Make_Input ("gap", Overhang.Gap, 0.0, Infinity),
            U.Make_Input ("left", Overhang.Left, 0.0, Infinity),
            U.Make_Input ("right", Overhang.Right, 0.0, Infinity),
            U.Make_Input ("width", Width, 0.0, Infinity),
            U.Make_Input ("height", Height, 0.0, Infinity),
            U.Make_Input ("vertical_angle", Vertical_Angle, 0.0, Half_Pi),
            U.Make_Input
              ("horizontal_angle", Horizontal_Angle, -Half_Pi, Half_Pi)],
           False,
           Correlation);
   end Finite_Overhang_Shade;
end Ricemath_Arch_Geom.Shade;
