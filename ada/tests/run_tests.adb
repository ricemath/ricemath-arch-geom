with Ada.Command_Line;
with Fixture_Replay;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Arc_Tests;
with Doc_Tests;
with Pitch_Tests;
with Ramp_Tests;
with Shade_Tests;
with Stair_Tests;
with Uncertain_Second_Tests;
with Uncertain_Third_Tests;
with Expansion_Tests;
with Polygon_Tests;
with Polygon_Tools_Tests;
with Ricemath_Arch_Geom.Roof;
with Ricemath_Arch_Geom.Volume;
with Ada.Strings.Unbounded;
with Ricemath_Arch_Geom;

procedure Run_Tests is

   use Ricemath_Arch_Geom;

   type Error_Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Error_Test_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Error_Test_Case);

   procedure Check (Actual, Expected : String) is
   begin
      AUnit.Assertions.Assert
        (Actual = Expected, "got '" & Actual & "', want '" & Expected & "'");
   end Check;

   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
      Key  : constant String := "version = """;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Key'Length
              and then Line (Line'First .. Line'First + Key'Length - 1) = Key
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + Key'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
   end Cargo_Version;

   procedure Test_Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Single is new Fixture_Replay (Float);
      package Double is new Fixture_Replay (Long_Float);
   begin
      Single.Self_Test;
      Double.Self_Test;
   end Test_Fixtures;

   procedure Test_Pitch (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Single is new Pitch_Tests (Float);
      package Double is new Pitch_Tests (Long_Float);
   begin
      Single.Run;
      Double.Run;
   end Test_Pitch;

   procedure Test_Arc (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Single is new Arc_Tests (Float);
      package Double is new Arc_Tests (Long_Float);
   begin
      Single.Run;
      Double.Run;
   end Test_Arc;

   procedure Test_Polygon (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Single is new Polygon_Tests (Float);
      package Double is new Polygon_Tests (Long_Float);
   begin
      Single.Run;
      Double.Run;
   end Test_Polygon;

   procedure Test_Polygon_Tools (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Single is new Polygon_Tools_Tests (Float);
      package Double is new Polygon_Tools_Tests (Long_Float);
   begin
      Single.Run;
      Double.Run;
   end Test_Polygon_Tools;

   procedure Test_Ramp (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Single is new Ramp_Tests (Float);
      procedure Double is new Ramp_Tests (Long_Float);
   begin
      Single;
      Double;
   end Test_Ramp;

   procedure Test_Shade (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Single is new Shade_Tests (Float);
      procedure Double is new Shade_Tests (Long_Float);
   begin
      Single;
      Double;
   end Test_Shade;

   procedure Test_Uncertain_Second
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      procedure Single is new Uncertain_Second_Tests (Float);
      procedure Double is new Uncertain_Second_Tests (Long_Float);
   begin
      Single;
      Double;
   end Test_Uncertain_Second;

   procedure Test_Uncertain_Third
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      procedure Single is new Uncertain_Third_Tests (Float);
      procedure Double is new Uncertain_Third_Tests (Long_Float);
   begin
      Single;
      Double;
   end Test_Uncertain_Third;

   procedure Test_Stair (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Single is new Stair_Tests (Float);
      procedure Double is new Stair_Tests (Long_Float);
      procedure New_Single is new Expansion_Tests (Float);
      procedure New_Double is new Expansion_Tests (Long_Float);
   begin
      Single;
      Double;
      New_Single;
      New_Double;
   end Test_Stair;

   generic
      type Real is digits <>;
   --  Float arithmetic and fixture containers need SPARK_Mode Off.
   procedure Volume_Tests with SPARK_Mode => Off;
   procedure Volume_Tests is separate;

   procedure Test_Volume (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Single is new Volume_Tests (Float);
      procedure Double is new Volume_Tests (Long_Float);
   begin
      Single;
      Double;
   end Test_Volume;

   procedure Test_Doc_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Doc_Tests.Run_Example;
   end Test_Doc_Example;

   procedure Test_Doc_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Doc_Tests.Run_Functions;
   end Test_Doc_Functions;

   procedure Test_Doc_Changed (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Doc_Tests.Run_Changed_Line;
   end Test_Doc_Changed;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check (Version, Cargo_Version);
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check (Message (Invalid ("rise", "must be finite")),
             "invalid input rise: must be finite");
      Check (Message (Invalid ("vertices", "must be finite and greater than 0")),
             "invalid input vertices: must be finite and greater than 0");
      Check (Message (Not_Finite_Error),
             "the result is not finite in the type");
      Check (Message (No_Error), "");
   end Test_Texts;

   procedure Test_Batch (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : Batch_Error;
   begin
      E.Name_Last := 2;
      E.Name_Text (1 .. 2) := "xs";
      E.Actual := 3;
      E.Expected := 12;
      Check (Batch_Message (E), "xs: 3 != 12");
   end Test_Batch;

   procedure Test_Results (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F  : constant Float_Types.Result := Float_Types.Success (1.5);
      L  : constant Long_Float_Types.Result := Long_Float_Types.Success (1.5);
      FE : constant Float_Types.Result :=
        Float_Types.Failed (Not_Finite_Error);
   begin
      AUnit.Assertions.Assert (F.Ok and then F.Value = 1.5, "Float ok");
      AUnit.Assertions.Assert (L.Ok and then L.Value = 1.5, "Long_Float ok");
      AUnit.Assertions.Assert
        (not FE.Ok and then FE.Failure.Kind = Not_Finite, "failed");
   end Test_Results;

   overriding function Name (T : Error_Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Error and version"));

   overriding procedure Register_Tests (T : in out Error_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Fixtures'Unrestricted_Access, "Fixtures and float helpers");
      Register_Routine (T, Test_Pitch'Unrestricted_Access, "Pitch fixtures and Rust tests");
      Register_Routine (T, Test_Arc'Unrestricted_Access, "Arc fixtures and Rust tests");
      Register_Routine (T, Test_Polygon'Unrestricted_Access, "Polygon fixtures and Rust tests");
      Register_Routine (T, Test_Polygon_Tools'Unrestricted_Access, "Polygon tools fixtures and errors");
      Register_Routine (T, Test_Ramp'Unrestricted_Access, "Ramp and roof fixtures and Rust tests");
      Register_Routine (T, Test_Shade'Unrestricted_Access, "Shade fixtures and Rust tests");
      Register_Routine
        (T,
         Test_Uncertain_Second'Unrestricted_Access,
         "Second-half uncertainty forms");
      Register_Routine
        (T,
         Test_Uncertain_Third'Unrestricted_Access,
         "Window and landing uncertainty forms");
      Register_Routine (T, Test_Stair'Unrestricted_Access, "Stair fixtures and Rust tests");
      Register_Routine (T, Test_Volume'Unrestricted_Access, "Volume fixtures and Rust tests");
      Register_Routine (T, Test_Doc_Example'Unrestricted_Access, "Page example equals program");
      Register_Routine (T, Test_Doc_Functions'Unrestricted_Access, "Page has every function");
      Register_Routine (T, Test_Doc_Changed'Unrestricted_Access, "Changed page line is named");
      Register_Routine (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Texts'Unrestricted_Access, "Error texts equal Rust");
      Register_Routine (T, Test_Batch'Unrestricted_Access, "Batch text equals Rust");
      Register_Routine (T, Test_Results'Unrestricted_Access, "Result, both float types");
   end Register_Tests;

   Case_One : aliased Error_Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Case_One'Unrestricted_Access);
      return Result;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   use type AUnit.Status;
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
