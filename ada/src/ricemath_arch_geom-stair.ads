with Ricemath_Arch_Geom.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Stair with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   package U is new Ricemath_Arch_Geom.Uncertain (Real);
   type Layout is record
      Risers, Treads                            : Natural := 0;
      Riser, Total_Run, Angle, Nosing, Step_Sum : Real := 0.0;
   end record;
   type Limits is record
      Riser_Min, Riser_Max, Tread_Min, Tread_Max : Real := 0.0;
      Step_Sum_Min, Step_Sum_Max                 : Real := 0.0;
   end record;
   type Check is record
      Riser_Ok, Tread_Ok, Step_Sum_Ok : Boolean := False;
   end record;
   type Spiral is record
      Risers, Treads                     : Natural := 0;
      Riser, Tread_Angle, Walkline_Tread : Real := 0.0;
      Walkline_Angle, Rise_Per_Turn      : Real := 0.0;
   end record;
   package Layout_Result_Type is new Generic_Result (Layout);
   subtype Layout_Result is Layout_Result_Type.Result;
   package Check_Result_Type is new Generic_Result (Check);
   subtype Check_Result is Check_Result_Type.Result;
   package Spiral_Result_Type is new Generic_Result (Spiral);
   subtype Spiral_Result is Spiral_Result_Type.Result;
   --  Lengths share caller units; angles are radians. Invalid_Input names
   --  the first bad argument; Not_Finite means result overflow.
   function Stair_Layout
     (Total_Rise, Max_Riser, Tread : Real) return Layout_Result;
   --  n=max(ceil(total_rise/max_riser),1), riser=total_rise/n,
   --  run=(n-1)*tread, angle=atan2(riser,tread),
   --  nosing=(n-1)*hypot(riser,tread), step sum=2*riser+tread.
   --  Errors: inputs >0 in order; n>2^24 names max_riser.
   function Stair_Check
     (Riser, Tread : Real; Lim : Limits) return Check_Result;
   --  Unitless flags: min<=value<=max for riser, tread and 2*riser+tread.
   --  Errors: riser, tread >0; limits finite, >=0, max>=min (names the max).
   --  An overflowing step sum fails its flag without a Not_Finite error.
   function All_Ok (V : Check) return Boolean
   is (V.Riser_Ok and then V.Tread_Ok and then V.Step_Sum_Ok);
   --  Unitless conjunction of the three flags; no errors.
   function Spiral_Stair_Layout
     (Total_Rise, Max_Riser, Turn, Walkline_Radius : Real)
      return Spiral_Result;
   --  n as above; t=n-1; tread_angle=turn/t; walk=radius*tread_angle;
   --  walk_angle=atan2(riser,walk); rise_per_turn=riser*(2*pi/tread_angle).
   --  Turn and angles in radians. Errors: inputs >0; n>2^24 or t<1 name
   --  max_riser; Not_Finite for nonfinite results.
   type Measured_Layout (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Risers      : Natural := 0;
            Treads      : Natural := 0;
            Riser       : U.Output;
            Total_Run   : U.Output;
            Angle       : U.Output;
            Nosing_Line : U.Output;
            Step_Sum    : U.Output;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   type Measured_Spiral (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Risers         : Natural := 0;
            Treads         : Natural := 0;
            Riser          : U.Output;
            Tread_Angle    : U.Output;
            Walkline_Tread : U.Output;
            Walkline_Angle : U.Output;
            Rise_Per_Turn  : U.Output;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   --  Measured overloads. Risers and treads are exact counts. When the
   --  riser count changes within two standard deviations of
   --  total_rise / max_riser, every output is unavailable.
   function Stair_Layout
     (Total_Rise, Max_Riser, Tread : U.Measured) return Measured_Layout;
   function Stair_Layout
     (Total_Rise, Max_Riser, Tread : U.Measured; Correlation : U.Matrix)
      return Measured_Layout;
   function Spiral_Stair_Layout
     (Total_Rise, Max_Riser, Turn, Walkline_Radius : U.Measured)
      return Measured_Spiral;
   function Spiral_Stair_Layout
     (Total_Rise, Max_Riser, Turn, Walkline_Radius : U.Measured;
      Correlation                                  : U.Matrix)
      return Measured_Spiral;
end Ricemath_Arch_Geom.Stair;
