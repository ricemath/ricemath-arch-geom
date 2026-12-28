Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.ArchGeom

' Visual Basic calls of the C# assembly: one function of each form, compared with the data
' that the C# tests replay, at the tolerance of the C# tests.
Module Program
    Private failures As Integer

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & message)
        End If
    End Sub

    Private Function Num(text As String) As Double
        Select Case text.ToLowerInvariant()
            Case "nan"
                Return Double.NaN
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Nums(text As String) As Double()
        Return text.Split(","c).Select(AddressOf Num).ToArray()
    End Function

    ' The rows of one function in a replay table that expect a result, with the columns of the table.
    Private Function Rows(table As String, name As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In File.ReadAllLines(table)
            If line.StartsWith("#"c) OrElse String.IsNullOrWhiteSpace(line) Then Continue For
            Dim c As String() = line.Split(ControlChars.Tab)
            If c(0) = name AndAlso c(1) = "-" Then result.Add(c)
        Next
        Return result
    End Function

    Private Function Bound(c As String(), isSingle As Boolean) As Double
        Dim eps As Double = If(isSingle, Math.Pow(2, -23), Math.Pow(2, -52))
        Return Num(c(8)) * eps * Num(c(7))
    End Function

    Private Sub Agree(got As Double, c As String(), isSingle As Boolean, what As String)
        Dim oracle As Double = Num(c(6))
        Check(Math.Abs(got - oracle) <= Bound(c, isSingle), what & ": got " & got & " oracle " & oracle)
    End Sub

    ' Form 1: numbers only.
    Private Sub NumbersOnly(root As String)
        Dim count As Integer = 0
        For Each c As String() In Rows(Path.Combine(root, "tests/fixtures/cases.tsv"), "pitch_angle")
            If c(5) <> "-" Then Continue For
            Dim a As Double() = Nums(c(3))
            Agree(ArchGeom.PitchAngle(a(0), a(1)), c, False, "pitch_angle " & c(2))
            count += 1
        Next
        Check(count > 0, "no f64 rows of pitch_angle")
    End Sub

    ' Form 2: Single.
    Private Sub SingleForm(root As String)
        Dim count As Integer = 0
        For Each c As String() In Rows(Path.Combine(root, "tests/fixtures/cases_f32.tsv"), "pitch_angle")
            If c(5) <> "-" Then Continue For
            Dim a As Double() = Nums(c(3))
            Dim got As Single = ArchGeom.PitchAngle(CSng(a(0)), CSng(a(1)))
            Agree(got, c, True, "f32 pitch_angle " & c(2))
            count += 1
        Next
        Check(count > 0, "no f32 rows of pitch_angle")
    End Sub

    ' Form 3: array.
    Private Sub ArrayForm(root As String)
        Dim count As Integer = 0
        For Each c As String() In Rows(Path.Combine(root, "tests/fixtures/cases.tsv"), "polygon_props")
            If c(5) <> "-" Then Continue For
            Dim r As PolygonPropsResult = ArchGeom.PolygonProps(Nums(c(3)))
            Dim values As Double() = {r.Area, r.SignedArea, r.Perimeter, r.Cx, r.Cy}
            Agree(values(Integer.Parse(c(4), CultureInfo.InvariantCulture)), c, False, "polygon_props " & c(2))
            count += 1
        Next
        Check(count > 0, "no rows of polygon_props")
    End Sub

    ' Form 4: record structure.
    Private Sub StructureForm(root As String)
        Dim count As Integer = 0
        For Each c As String() In Rows(Path.Combine(root, "tests/fixtures/cases.tsv"), "hip_valley")
            If c(5) <> "-" Then Continue For
            Dim a As Double() = Nums(c(3))
            Dim r As HipValleyResult = ArchGeom.HipValley(a(0), a(1), a(2))
            Dim values As Double() = {r.PlanLength, r.Length, r.Pitch, r.PlanAngle, r.Dihedral}
            Agree(values(Integer.Parse(c(4), CultureInfo.InvariantCulture)), c, False, "hip_valley " & c(2))
            count += 1
        Next
        Check(count > 0, "no rows of hip_valley")
    End Sub

    ' Form 5: measured number with a standard deviation.
    Private Sub MeasuredForm(root As String)
        Dim count As Integer = 0
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests/data/uncertain_reference.tsv"))
            Dim f As String() = line.Split(ControlChars.Tab)
            If f.Length < 6 OrElse f(0) <> "pitch_angle" Then Continue For
            Dim x As Double() = Nums(f(1))
            Dim u As Double() = Nums(f(2))
            Dim r As PropagationResult = ArchGeom.PitchAngle(New Measured(x(0), u(0)), New Measured(x(1), u(1)))
            Close(r.Value, Num(f(3)), "value")
            Close(r.StdDev, Num(f(4)), "std_dev")
            Dim gradient As Double() = Nums(f(5))
            Check(r.Gradient.Length = gradient.Length, "gradient length")
            For k As Integer = 0 To Math.Min(gradient.Length, r.Gradient.Length) - 1
                Close(r.Gradient(k), gradient(k), "gradient " & k)
            Next
            count += 1
        Next
        Check(count > 0, "no reference rows of pitch_angle")
        Dim near As PropagationResult = ArchGeom.PitchAngle(New Measured(1.0, 0.01), New Measured(0.02, 0.01))
        Check(near.Warnings.Count > 0, "a near_limit warning is given")
    End Sub

    Private Sub Close(got As Double, want As Double, what As String)
        Check(Math.Abs(got - want) <= 1.0E-9 * Math.Max(Math.Abs(want), 1.0E-300), what & ": got " & got & ", want " & want)
    End Sub

    ' Form 6: a rejected input gives an exception with the kind and the field.
    Private Sub Rejected(root As String)
        Dim caught As ArchGeomException = Nothing
        Try
            ArchGeom.PitchAngle(-1.0, 1.0)
        Catch e As ArchGeomException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception for a negative rise")
        If caught IsNot Nothing Then
            Check(caught.Kind = ErrorKind.InvalidInput, "kind: " & caught.Kind.ToString())
            Check(caught.Field = "rise", "field: " & caught.Field)
        End If
        Dim count As Integer = 0
        For Each c As String() In Rows(Path.Combine(root, "tests/fixtures/cases.tsv"), "pitch_angle")
            If Not c(5).StartsWith("InvalidInput:", StringComparison.Ordinal) Then Continue For
            Dim a As Double() = Nums(c(3))
            Try
                ArchGeom.PitchAngle(a(0), a(1))
                Check(False, "no exception for " & c(2))
            Catch e As ArchGeomException
                Check(e.Kind = ErrorKind.InvalidInput AndAlso e.Field = c(5).Substring(13), c(2) & ": " & e.Message)
            End Try
            count += 1
        Next
        Check(count > 0, "no rejected rows of pitch_angle")
    End Sub

    ' Each function on the page exists in the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb/README.md"))
        Dim methods As HashSet(Of String) = typeof_ArchGeom().GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name).ToHashSet()
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(page, "^\*\*Visual Basic:\*\* `ArchGeom\.(\w+)\(", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(1).Value), "the page names a function that the assembly lacks: " & m.Groups(1).Value)
            count += 1
        Next
        Check(count > 40, "functions named on the page: " & count)
    End Sub

    Private Function typeof_ArchGeom() As Type
        Return GetType(RiceMath.ArchGeom.ArchGeom)
    End Function

    Function Main(args As String()) As Integer
        Dim root As String = If(args.Length > 0, args(0), Directory.GetCurrentDirectory())
        NumbersOnly(root)
        SingleForm(root)
        ArrayForm(root)
        StructureForm(root)
        MeasuredForm(root)
        Rejected(root)
        PageNames(root)
        Console.WriteLine(If(failures = 0, "vb tests: ok", "vb tests: " & failures & " failures"))
        Return If(failures = 0, 0, 1)
    End Function
End Module
