Imports System
Imports RiceMath.ArchGeom

Module Program
    Sub Main()
        Dim length As Double = ArchGeom.RafterLength(4.0, 0.75)
        Console.WriteLine("Rafter length: " & length)
    End Sub
End Module
