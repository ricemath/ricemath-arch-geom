--  Tests of docs/ada.md: the example code and output, and the function list.

package Doc_Tests is

   function First_Difference
     (Expected, Actual : String; First_Line : Positive) return String;
   --  Empty when the texts are equal. Else the line number and both lines.

   procedure Run_Example;
   --  The code and the output of the example are equal to the document.

   procedure Run_Functions;
   --  Every public function of the Ada packages has a section in the page.

   procedure Run_Changed_Line;
   --  One changed output line is found, and its line number is named.

end Doc_Tests;
