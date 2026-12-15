with Ada.Long_Float_Text_IO;
with Ricemath_Arch_Geom.Pitch;
with Ricemath_Arch_Geom.Stair;

package body Doc_Example is

   package Pitch is new Ricemath_Arch_Geom.Pitch (Long_Float);
   package Stair is new Ricemath_Arch_Geom.Stair (Long_Float);

   LF : constant Character := Character'Val (10);

   function Fixed (X : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, X, Aft => 4, Exp => 0);
      for I in Text'Range loop
         if Text (I) /= ' ' then
            return Text (I .. Text'Last);
         end if;
      end loop;
      return Text;
   end Fixed;

   function Output return String is
      Rafter : constant Pitch.T.Result := Pitch.Rafter_Length (4.0, 0.75);
      Layout : constant Stair.Layout_Result :=
        Stair.Stair_Layout (2.8, 0.18, 0.28);
      Bad    : constant Pitch.T.Result := Pitch.Pitch_Angle (-1.0, 1.0);
   begin
      return
        "rafter_length(4, 0.75) = " & Fixed (Rafter.Value) & LF
        & "stair_layout: risers = "
        & Ricemath_Arch_Geom.Image (Layout.Value.Risers)
        & ", riser = " & Fixed (Layout.Value.Riser) & LF
        & "error: " & Ricemath_Arch_Geom.Message (Bad.Failure) & LF;
   end Output;

end Doc_Example;
