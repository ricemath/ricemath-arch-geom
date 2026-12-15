with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Ricemath_Arch_Geom
  with SPARK_Mode => On
is
   --  SPARK_Mode is Off on the String builders, which use concatenation.

   package body Generic_Floats with SPARK_Mode => Off is
      --  Float arithmetic and elementary functions need SPARK_Mode Off.
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function Decode is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);

      function Nan return Real is
        (Real (Decode (16#7FF8_0000_0000_0000#)));
      function Infinity return Real is
        (Real (Decode (16#7FF0_0000_0000_0000#)));
      function Sqrt (X : Real) return Real is
        (if X < 0.0 then Nan else Math.Sqrt (X));
      function Sin (X : Real) return Real is
        (if Is_Finite (X) then Math.Sin (X) else Nan);
      function Cos (X : Real) return Real is
        (if Is_Finite (X) then Math.Cos (X) else Nan);
      function Tan (X : Real) return Real is
        (if Is_Finite (X) then Math.Tan (X) else Nan);
      function Atan (X : Real) return Real is
        (if Is_Nan (X) then Nan else Math.Arctan (X));

      function Atan2 (Y, X : Real) return Real is
      begin
         if Is_Nan (X) or else Is_Nan (Y) then
            return Nan;
         elsif Y = 0.0 then
            if X < 0.0 or else Real'Copy_Sign (1.0, X) < 0.0 then
               return Real'Copy_Sign (Pi, Y);
            end if;
            return Y;
         end if;
         return Math.Arctan (Y, X);
      end Atan2;

      function Hypot (X, Y : Real) return Real is
         A : constant Real := Maximum (abs X, abs Y);
         B : constant Real := Minimum (abs X, abs Y);
      begin
         if abs X = Infinity or else abs Y = Infinity then
            return Infinity;
         elsif Is_Nan (X) or else Is_Nan (Y) then
            return Nan;
         elsif A = 0.0 then
            return 0.0;
         end if;
         return A * Sqrt (1.0 + (B / A) * (B / A));
      end Hypot;

      function To_Count (X : Real) return Count_Result is
      begin
         if X >= 0.0 and then X <= 16_777_216.0
           and then Floor (X) = X
         then
            return (Valid => True, Value => Natural (X));
         end if;
         return (Valid => False, Value => 0);
      end To_Count;
   end Generic_Floats;

   function Invalid (Name : String; Reason : String) return Error
   with SPARK_Mode => Off
   is
      E : Error (Invalid_Input);
   begin
      E.Name_Last := Name'Length;
      E.Reason_Last := Reason'Length;
      E.Name_Text (1 .. Name'Length) := Name;
      E.Reason_Text (1 .. Reason'Length) := Reason;
      return E;
   end Invalid;

   function Message (E : Error) return String with SPARK_Mode => Off is
   begin
      case E.Kind is
         when Ok            =>
            return "";

         when Not_Finite    =>
            return "the result is not finite in the type";

         when Invalid_Input =>
            return
              "invalid input "
              & E.Name_Text (1 .. E.Name_Last)
              & ": "
              & E.Reason_Text (1 .. E.Reason_Last);
      end case;
   end Message;

   function Image (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Image;

   function Batch_Message (E : Batch_Error) return String
   with SPARK_Mode => Off
   is
   begin
      return
        E.Name_Text (1 .. E.Name_Last)
        & ": "
        & Image (E.Actual)
        & " != "
        & Image (E.Expected);
   end Batch_Message;

end Ricemath_Arch_Geom;
