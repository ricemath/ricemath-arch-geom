with Ricemath_Arch_Geom.Uncertain;

generic
   type Real is digits <>;
   with package U is new Ricemath_Arch_Geom.Uncertain (Real);
package Ricemath_Arch_Geom.Window_Trace with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   --  The shaded fraction of a window below a plate (and fins), with forward
   --  derivatives. Each comparison of the plain call is a numbered choice,
   --  so that a side of a seam can be forced and its full gradient read.
   function Propagate_Window
     (Nominal     : Real;
      Inputs      : U.Input_Array;
      With_Fin    : Boolean;
      Correlation : U.Matrix) return U.Output
   with
     Pre =>
       Inputs'First = 1
       and then Inputs'Length = (if With_Fin then 9 else 8);
   --  Inputs in order: projection, gap, left, right, [fin_projection,]
   --  width, height, vertical_angle, horizontal_angle. Nominal is the plain
   --  result. The gradient is that of the side with the largest standard
   --  deviation; the first input that reaches a change of branch within two
   --  standard deviations gives the near_limit note; the slope in the
   --  horizontal angle is unavailable at a corner near 0.
end Ricemath_Arch_Geom.Window_Trace;
