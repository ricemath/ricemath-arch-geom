with Ricemath_Arch_Geom.Uncertain;
with Ricemath_Arch_Geom.Window_Trace;

generic
   type Real is digits <>;
package Ricemath_Arch_Geom.Expansion with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions need SPARK_Mode Off.
   package F is new Generic_Floats (Real);
   package T is new Generic_Types (Real);
   package U is new Ricemath_Arch_Geom.Uncertain (Real);
   package W is new Ricemath_Arch_Geom.Window_Trace (Real, U);
   type Winder_Tread_Value is record
      Narrow_Width, Walkline_Width, Wide_Width, Area : Real := 0.0;
   end record;
   package Winder_Results is new Generic_Result (Winder_Tread_Value);
   type Flight_Clearance is record
      Vertical, Normal : Real := 0.0;
   end record;
   package Clearance_Results is new Generic_Result (Flight_Clearance);
   type Landing_Layout is record
      Risers, Flights, Landings, Risers_Longest, Risers_Shortest : Natural :=
        0;
      Riser, Landing_Height, Total_Run                           : Real := 0.0;
   end record;
   package Landing_Results is new Generic_Result (Landing_Layout);
   type Rafter_Cut_Angles is record
      Backing_A, Backing_B, Side_Cut_A, Side_Cut_B : Real := 0.0;
   end record;
   package Cut_Results is new Generic_Result (Rafter_Cut_Angles);
   type Rafter_Kind is (Common, Hip, Jack);
   type Rafter_Group is record
      Kind   : Rafter_Kind := Common;
      Count  : Natural := 0;
      Length : Real := 0.0;
   end record;
   type Rafter_Groups is array (Natural range <>) of Rafter_Group;
   type Areas is array (Natural range <>) of Real;
   type Window_Grid is record
      Window_Width, Window_Height, Spacing_X, Spacing_Y : Real := 0.0;
      Columns, Rows                                     : Natural := 0;
   end record;
   type Buffer_Result is record
      Failure         : Error := No_Error;
      Needed, Written : Natural := 0;
      Too_Small       : Boolean := False;
      Total           : Real := 0.0;
   end record;
   --  Lengths use one caller unit, areas its square, angles radians.
   --  Input errors name the first bad argument; nonfinite results fail.
   function Winder_Tread
     (Angle, Inner_Distance, Stair_Width, Walkline_Distance : Real)
      return Winder_Results.Result;
   --  Width at pivot distance d is 2*d*tan(angle/2); angle in (0,pi).
   function Flight_Clear_Height
     (Total_Rise, Total_Run, Opening_Start, Opening_Height : Real)
      return Clearance_Results.Result;
   --  Positive rise/run/height; opening start in [0,total_run].
   function Winder_Clear_Height
     (Turn, Winder_Rise, Opening_Angle, Opening_Height : Real) return T.Result;
   --  Positive turn/rise/height; opening angle in [0,turn].
   function Headroom_Opening_Start
     (Total_Rise, Total_Run, Opening_Height, Min_Clear : Real) return T.Result;
   --  Positive lengths, min_clear <= opening_height. Result can exceed run.
   function Stair_Landings
     (Total_Rise, Max_Riser, Max_Flight_Rise, Tread_Depth, Landing_Depth :
        Real) return Landing_Results.Result;
   --  Positive lengths except landing depth >=0.
   --  Counts <=2^24, flights<=risers.
   function Rafter_Cuts (Pitch_A, Pitch_B : Real) return Cut_Results.Result;
   --  Positive finite rise/run ratios; returns four angles in radians.
   type Rafter_Cuts_Output (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Backing_A, Backing_B, Side_Cut_A, Side_Cut_B : U.Output;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   function Rafter_Cuts
     (Pitch_A, Pitch_B : U.Measured) return Rafter_Cuts_Output;
   function Rafter_Cuts
     (Pitch_A, Pitch_B : U.Measured; Correlation : U.Matrix)
      return Rafter_Cuts_Output;
   --  Measured form: each angle with its standard deviation, gradient and
   --  note, from the full gradient and the correlation matrix.
   procedure Hip_Roof_Framing
     (Length, Width, Pitch, Spacing : Real;
      Output                        : in out Rafter_Groups;
      Result                        : out Buffer_Result);
   --  Positive inputs, width<=length, length/spacing<=1000000.
   --  Writes common, hip, then jack groups. Short buffer writes nothing.
   function Overhang_Fins_Shade
     (Plate                                                           :
        T.Finite_Overhang;
      Fin_Projection, Width, Height, Vertical_Angle, Horizontal_Angle : Real)
      return T.Result;
   --  Fraction of window area shaded by plate and fins. Lengths use one unit.
   --  Positive projection/size; gap/extensions/fin >=0; va in [0,pi/2),
   --  abs(ha)<pi/2. Window size is checked before the plate fields.
   procedure Window_Grid_Shade
     (Plate                            : T.Finite_Overhang;
      Fin_Projection                   : Real;
      Grid                             : Window_Grid;
      Vertical_Angle, Horizontal_Angle : Real;
      Output                           : in out Areas;
      Result                           : out Buffer_Result);
   --  Positive window size; spacing >=0; counts in 1..2^24. Grid fields first.
   --  Writes areas row by row from the top, left to right. Total is their sum.
   --  Short buffer writes nothing; other failures may leave partial output.
   type Measured_Winder_Tread (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Narrow_Width, Walkline_Width, Wide_Width, Area : U.Output;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   type Measured_Clearance (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Vertical, Normal : U.Output;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   --  Measured forms of the stair clearance functions. Each output has the
   --  plain value, its standard deviation, the full gradient and the note.
   --  A near_limit note also shows when a dependent pair of inputs comes
   --  within two standard deviations of its limit.
   function Winder_Tread
     (Angle, Inner_Distance, Stair_Width, Walkline_Distance : U.Measured)
      return Measured_Winder_Tread;
   function Winder_Tread
     (Angle, Inner_Distance, Stair_Width, Walkline_Distance : U.Measured;
      Correlation                                           : U.Matrix)
      return Measured_Winder_Tread;
   function Flight_Clear_Height
     (Total_Rise, Total_Run, Opening_Start, Opening_Height : U.Measured)
      return Measured_Clearance;
   function Flight_Clear_Height
     (Total_Rise, Total_Run, Opening_Start, Opening_Height : U.Measured;
      Correlation                                           : U.Matrix)
      return Measured_Clearance;
   function Winder_Clear_Height
     (Turn, Winder_Rise, Opening_Angle, Opening_Height : U.Measured)
      return U.Output;
   function Winder_Clear_Height
     (Turn, Winder_Rise, Opening_Angle, Opening_Height : U.Measured;
      Correlation                                       : U.Matrix)
      return U.Output;
   function Headroom_Opening_Start
     (Total_Rise, Total_Run, Opening_Height, Min_Clear : U.Measured)
      return U.Output;
   function Headroom_Opening_Start
     (Total_Rise, Total_Run, Opening_Height, Min_Clear : U.Measured;
      Correlation                                       : U.Matrix)
      return U.Output;
   type Measured_Overhang is record
      Projection, Gap, Left, Right : U.Measured;
   end record;
   function Overhang_Fins_Shade
     (Plate                                                           :
        Measured_Overhang;
      Fin_Projection, Width, Height, Vertical_Angle, Horizontal_Angle :
        U.Measured) return U.Output;
   function Overhang_Fins_Shade
     (Plate                                                           :
        Measured_Overhang;
      Fin_Projection, Width, Height, Vertical_Angle, Horizontal_Angle :
        U.Measured;
      Correlation                                                     :
        U.Matrix) return U.Output;
   --  Measured form. Inputs in order: projection, gap, left, right,
   --  fin_projection, width, height, vertical_angle, horizontal_angle.
   --  Same seam and near_limit rules as Finite_Overhang_Shade.
   type Measured_Landings (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Risers, Flights : Natural := 0;
            Riser           : U.Output;
            Landing_Height  : U.Output;
            Total_Run       : U.Output;

         when False =>
            Failure : Error := Not_Finite_Error;
      end case;
   end record;
   function Stair_Landings
     (Total_Rise, Max_Riser, Max_Flight_Rise, Tread_Depth, Landing_Depth :
        U.Measured) return Measured_Landings;
   function Stair_Landings
     (Total_Rise, Max_Riser, Max_Flight_Rise, Tread_Depth, Landing_Depth :
        U.Measured;
      Correlation                                                         :
        U.Matrix) return Measured_Landings;
   --  Measured form. Risers and flights are exact counts. Where a riser or
   --  flight count can change within two standard deviations, a length
   --  whose step is at most 1 percent of its standard deviation carries the
   --  near_limit note; any other length is unavailable.
end Ricemath_Arch_Geom.Expansion;
