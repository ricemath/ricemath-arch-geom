package body Ricemath_Arch_Geom
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the body builds Strings with concatenation.

   function Invalid (Name : String; Reason : String) return Error is
      E : Error (Invalid_Input);
   begin
      E.Name_Last := Name'Length;
      E.Reason_Last := Reason'Length;
      E.Name_Text (1 .. Name'Length) := Name;
      E.Reason_Text (1 .. Reason'Length) := Reason;
      return E;
   end Invalid;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Ok =>
            return "";

         when Not_Finite =>
            return "the result is not finite in the type";

         when Invalid_Input =>
            return
              "invalid input " & E.Name_Text (1 .. E.Name_Last) & ": "
              & E.Reason_Text (1 .. E.Reason_Last);
      end case;
   end Message;

   function Image (N : Natural) return String is
      Digits_Text : constant String := "0123456789";
      Buffer      : String (1 .. 12);
      Pos         : Natural := Buffer'Last;
      Rest        : Natural := N;
   begin
      loop
         Buffer (Pos) := Digits_Text (Rest mod 10 + 1);
         Rest := Rest / 10;
         exit when Rest = 0;
         Pos := Pos - 1;
      end loop;
      return Buffer (Pos .. Buffer'Last);
   end Image;

   function Batch_Message (E : Batch_Error) return String is
   begin
      return
        E.Name_Text (1 .. E.Name_Last) & ": " & Image (E.Actual) & " != "
        & Image (E.Expected);
   end Batch_Message;

end Ricemath_Arch_Geom;
