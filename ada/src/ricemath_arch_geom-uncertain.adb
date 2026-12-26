package body Ricemath_Arch_Geom.Uncertain
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic and math functions.

   function Identity (N : Positive) return Matrix is
      M : Matrix (1 .. N, 1 .. N) := [others => [others => 0.0]];
   begin
      for I in 1 .. N loop
         M (I, I) := 1.0;
      end loop;
      return M;
   end Identity;

   function Make_Note (Kind : Note_Kind; Text : String) return Note;

   function Make_Note (Kind : Note_Kind; Text : String) return Note is
      N : Note;
   begin
      N.Kind := Kind;
      N.Last := Natural'Min (Text'Length, Max_Text);
      N.Text (1 .. N.Last) := Text (Text'First .. Text'First + N.Last - 1);
      return N;
   end Make_Note;

   function Image (N : Note) return String is
   begin
      case N.Kind is
         when No_Note     =>
            return "none";

         when Near_Limit  =>
            return "near_limit: " & N.Text (1 .. N.Last);

         when Unavailable =>
            return "unavailable: " & N.Text (1 .. N.Last);
      end case;
   end Image;

   function Make_Input
     (Name : String; Datum : Measured; Lower, Upper : Real) return Input
   is
      I : Input;
   begin
      I.Last := Name'Length;
      I.Name (1 .. I.Last) := Name;
      I.Datum := Datum;
      I.Lower := Lower;
      I.Upper := Upper;
      return I;
   end Make_Input;

   function Value (O : Output) return Real is
   begin
      if not O.Available then
         raise Unavailable_Error with Image (O.Flag);
      end if;
      return O.Nominal;
   end Value;

   function Std_Dev (O : Output) return Real is
   begin
      if not O.Available then
         raise Unavailable_Error with Image (O.Flag);
      end if;
      return O.Deviation;
   end Std_Dev;

   function Gradient (O : Output) return Real_Array is
   begin
      if not O.Available then
         raise Unavailable_Error with Image (O.Flag);
      end if;
      return O.Grad (1 .. O.Count);
   end Gradient;

   function Is_Available (O : Output) return Boolean
   is (O.Available);

   function Note_Of (O : Output) return Note
   is (O.Flag);

   function Bad_Std_Dev (Name : String) return Error
   is (Invalid
         ("std_dev", "of input " & Name & " is negative, infinite or NaN"));

   function Std_Devs_Bad
     (Inputs : Input_Array; Failure : out Error) return Boolean;

   function Correlation_Bad
     (N : Natural; Correlation : Matrix; Failure : out Error) return Boolean;

   function Std_Devs_Bad
     (Inputs : Input_Array; Failure : out Error) return Boolean
   is
   begin
      Failure := Invalid ("std_dev", "unchecked");
      for K in Inputs'Range loop
         declare
            S : constant Real := Inputs (K).Datum.Std_Dev;
         begin
            if F.Is_Nan (S) or else not F.Is_Finite (S) or else S < 0.0 then
               Failure := Bad_Std_Dev (Inputs (K).Name (1 .. Inputs (K).Last));
               return True;
            end if;
         end;
      end loop;
      return False;
   end Std_Devs_Bad;

   function Correlation_Bad
     (N : Natural; Correlation : Matrix; Failure : out Error) return Boolean
   is
   begin
      Failure := Invalid ("correlation", "unchecked");
      if N > 0
        and then (Correlation'Length (1) /= N
                  or else Correlation'Length (2) /= N)
      then
         Failure := Invalid ("correlation", "must be square");
         return True;
      end if;
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               R  : constant Real :=
                 Correlation
                   (Correlation'First (1) + I - 1,
                    Correlation'First (2) + J - 1);
               RT : constant Real :=
                 Correlation
                   (Correlation'First (1) + J - 1,
                    Correlation'First (2) + I - 1);
            begin
               if F.Is_Nan (R)
                 or else F.Absolute (R) > 1.0
                 or else R /= RT
                 or else (I = J and then R /= 1.0)
               then
                  Failure :=
                    Invalid
                      ("correlation",
                       "must be symmetric, unit diagonal, within [-1, 1]");
                  return True;
               end if;
            end;
         end loop;
      end loop;
      return False;
   end Correlation_Bad;

   function Propagate
     (Nominal     : Real;
      Inputs      : Input_Array;
      Gradient    : Real_Array;
      Correlation : Matrix) return Output
   is
      N        : constant Natural := Inputs'Length;
      Variance : Real := 0.0;
      Result   : Output (True);
      Finite   : Boolean;
      Bad      : Error;
      First_I  : constant Integer := Inputs'First;
      First_G  : constant Integer := Gradient'First;
   begin
      if Std_Devs_Bad (Inputs, Bad) then
         return (Ok => False, Failure => Bad);
      end if;

      if Correlation_Bad (N, Correlation, Bad) then
         return (Ok => False, Failure => Bad);
      end if;

      for I in 1 .. N loop
         for J in 1 .. N loop
            Variance :=
              Variance
              + Gradient (First_G + I - 1)
                * Inputs (First_I + I - 1).Datum.Std_Dev
                * Correlation
                    (Correlation'First (1) + I - 1,
                     Correlation'First (2) + J - 1)
                * Gradient (First_G + J - 1)
                * Inputs (First_I + J - 1).Datum.Std_Dev;
         end loop;
      end loop;

      Result.Count := N;
      Result.Nominal := Nominal;
      for I in 1 .. N loop
         Result.Grad (I) := Gradient (First_G + I - 1);
      end loop;

      Finite := F.Is_Finite (Variance);
      for I in 1 .. N loop
         Finite := Finite and then F.Is_Finite (Result.Grad (I));
      end loop;
      if not Finite then
         Result.Available := False;
         Result.Flag :=
           Make_Note (Unavailable, "gradient or std_dev not representable");
         return Result;
      end if;
      Result.Deviation := F.Sqrt (F.Maximum (Variance, 0.0));

      for K in Inputs'Range loop
         declare
            S : constant Real := Inputs (K).Datum.Std_Dev;
            V : constant Real := Inputs (K).Datum.Value;
         begin
            if S > 0.0
              and then (V - 2.0 * S <= Inputs (K).Lower
                        or else V + 2.0 * S >= Inputs (K).Upper)
            then
               Result.Flag :=
                 Make_Note
                   (Near_Limit, Inputs (K).Name (1 .. Inputs (K).Last));
               exit;
            end if;
         end;
      end loop;
      return Result;
   end Propagate;

   function Unavailable_Output
     (Nominal : Real; Count : Natural; Reason : String) return Output
   is
      R : Output (True);
   begin
      R.Count := Count;
      R.Nominal := Nominal;
      R.Available := False;
      R.Flag := Make_Note (Unavailable, Reason);
      return R;
   end Unavailable_Output;

   function With_Near_Limit (O : Output; Name : String) return Output is
      R : Output := O;
   begin
      if R.Flag.Kind = No_Note then
         R.Flag := Make_Note (Near_Limit, Name);
      end if;
      return R;
   end With_Near_Limit;

   function Usable_Gradient
     (Inputs : Input_Array; Gradient : Real_Array) return Real_Array
   is
      Result : Real_Array (Gradient'Range) := Gradient;
   begin
      for K in Gradient'Range loop
         if not F.Is_Finite (Result (K))
           and then Inputs (Inputs'First + K - Gradient'First).Datum.Std_Dev
                    = 0.0
         then
            Result (K) := 0.0;
         end if;
      end loop;
      return Result;
   end Usable_Gradient;

end Ricemath_Arch_Geom.Uncertain;
