package body Ricemath_Arch_Geom.Whole_Task is
   use R.F;
   function Stair_Design
     (Total_Rise, Max_Riser, Tread : Real;
      Limits                       : S.Limits;
      Opening_Height, Min_Clear    : Real) return Design_Results.Result
   is
      Layout  : constant S.Layout_Result :=
        S.Stair_Layout (Total_Rise, Max_Riser, Tread);
      Check   : S.Check_Result;
      Failure : Error;
      Opening : E.T.Result;
      V       : Design;
   begin
      if not Layout.Ok then
         return (False, Layout.Failure);
      end if;
      Check := S.Stair_Check (Layout.Value.Riser, Tread, Limits);
      if not Check.Ok then
         return (False, Check.Failure);
      end if;
      Failure := Check_Input (No_Error, "opening_height", Opening_Height);
      Failure := Check_Input (Failure, "min_clear", Min_Clear);
      if Failure.Kind /= Ok then
         return (False, Failure);
      end if;
      if Min_Clear > Opening_Height then
         return
           (False, Invalid ("min_clear", "must not exceed opening_height"));
      end if;
      V.Layout := Layout.Value;
      V.Check := Check.Value;
      V.All_Ok := S.All_Ok (Check.Value);
      V.Has_Opening_Start := Layout.Value.Treads /= 0;
      if V.Has_Opening_Start then
         Opening :=
           E.Headroom_Opening_Start
             (Total_Rise, Layout.Value.Total_Run, Opening_Height, Min_Clear);
         if not Opening.Ok then
            return (False, Opening.Failure);
         end if;
         V.Opening_Start := Opening.Value;
      end if;
      return (True, V);
   end Stair_Design;

   function Roof_Areas
     (Kind : Roof_Kind; Length, Width, Pitch, Overhang : Real)
      return Roof_Results.Result
   is
      Failure              : Error := Check_Input (No_Error, "length", Length);
      L, W, Factor, Half_W : Real;
      Surface, Wall        : R.T.Result;
      V                    : Areas;
   begin
      Failure := Check_Input (Failure, "width", Width);
      Failure := Check_Input (Failure, "pitch", Pitch);
      Failure := Check_Input (Failure, "overhang", Overhang, True);
      if Failure.Kind /= Ok then
         return (False, Failure);
      end if;
      if Kind = Hip and then Length < Width then
         return
           (False,
            Invalid ("length", "must not be less than width for a hip roof"));
      end if;
      L := Length + 2.0 * Overhang;
      W := Width + 2.0 * Overhang;
      Factor := Hypot (1.0, Pitch);
      V.Plan_Area := L * W;
      if not Is_Finite (V.Plan_Area) then
         return (False, Not_Finite_Error);
      end if;
      Surface := R.Roof_Surface_Area (V.Plan_Area, Pitch);
      if not Surface.Ok then
         return (False, Surface.Failure);
      end if;
      V.Roof_Area := Surface.Value;
      Half_W := W * 0.5;
      V.Rise := Half_W * Pitch;
      V.Rafter_Length := Half_W * Factor;
      if Kind = Gable then
         Wall := R.Gable_End_Area (Width, Pitch);
         if not Wall.Ok then
            return (False, Wall.Failure);
         end if;
         V.Eave_Length := 2.0 * L;
         V.Ridge_Length := L;
         V.Rake_Length := 4.0 * Half_W * Factor;
         V.Gable_Wall_Area := 2.0 * Wall.Value;
      else
         V.Eave_Length := 2.0 * (L + W);
         V.Ridge_Length := L - W;
         V.Hip_Length := 4.0 * Half_W * Sqrt (2.0 + Pitch * Pitch);
      end if;
      return
        (if All_Finite
              ([V.Plan_Area,
                V.Roof_Area,
                V.Eave_Length,
                V.Ridge_Length,
                V.Rake_Length,
                V.Hip_Length,
                V.Gable_Wall_Area,
                V.Rise,
                V.Rafter_Length])
         then (True, V)
         else (False, Not_Finite_Error));
   end Roof_Areas;
end Ricemath_Arch_Geom.Whole_Task;
