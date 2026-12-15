package body Ricemath_Arch_Geom
  with SPARK_Mode => On
is
   --  SPARK_Mode is Off on the String builders, which use concatenation.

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
