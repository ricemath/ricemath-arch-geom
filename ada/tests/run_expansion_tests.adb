with Expansion_Tests;
procedure Run_Expansion_Tests is
   procedure Single is new Expansion_Tests (Float);
   procedure Double is new Expansion_Tests (Long_Float);
begin
   Single;
   Double;
end Run_Expansion_Tests;
