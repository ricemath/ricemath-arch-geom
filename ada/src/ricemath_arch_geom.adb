package body Ricemath_Arch_Geom
  with SPARK_Mode => On
is
   --  SPARK_Mode is Off on the String builders, which use concatenation.

   package body Generic_Floats with SPARK_Mode => Off is
      --  Float checks need SPARK_Mode Off.
      procedure Check_Input
        (E : in out Error; Name : String; V : Real;
         Nonnegative : Boolean := False; Finite_Only : Boolean := False) is
      begin
         if E.Kind /= Ok then
            return;
         elsif not Is_Finite (V) then
            E := Invalid (Name, "must be finite");
         elsif not Finite_Only then
            if Nonnegative and then V < 0.0 then
               E := Invalid (Name, "must be finite and not negative");
            elsif not Nonnegative and then V <= 0.0 then
               E := Invalid (Name, "must be finite and greater than 0");
            end if;
         end if;
      end Check_Input;
      function All_Finite (Values : Reals) return Boolean
      is (for all X of Values => Is_Finite (X));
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
