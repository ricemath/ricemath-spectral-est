Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.SpectralEst
Imports Api = RiceMath.SpectralEst.SpectralEst

' A plain test program: no test package. One function of each form of the C# class is called from
' Visual Basic and compared with the rows that the C# tests replay, at the tolerance of the C# test.
Module Program
    Private Const Eps64 As Double = 2.220446049250313E-16
    Private Const Eps32 As Double = 1.1920929E-07

    Private failures As Integer
    Private passed As Integer
    Private ReadOnly Root As String = FindRoot()

    Function Main(args As String()) As Integer
        Dim pagePath As String = If(args.Length > 0, args(0), Path.Combine(Root, "vb/README.md"))
        Run("numbers only: Drw functions replay", AddressOf ReplayNumbers)
        Run("Single: CosineWindowF and Kaiser(Single) replay", AddressOf ReplaySingle)
        Run("array: CosineWindow and Welch replay", AddressOf ReplayArray)
        Run("record: Polar replay", AddressOf ReplayRecord)
        Run("standard deviation: WelchU replay", AddressOf ReplayUncertainty)
        Run("rejected input: exception with kind and field", AddressOf RejectedInput)
        Run("each function name of the page is in the assembly", Sub() PageNames(pagePath))
        Console.WriteLine($"{passed} passed, {failures} failed")
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            passed += 1
            Console.WriteLine($"ok   {name}")
        Catch e As Exception
            failures += 1
            Console.WriteLine($"FAIL {name}: {e.GetType().Name}: {e.Message}")
        End Try
    End Sub

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Sub Close(got As Double, want As Double, limit As Double, what As String)
        Check(Math.Abs(got - want) <= limit, $"{what}: {got:R} <> {want:R} (limit {limit:E2})")
    End Sub

    Private Function FindRoot() As String
        Dim dir As DirectoryInfo = New DirectoryInfo(Directory.GetCurrentDirectory())
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir.FullName, "tests/fixtures/values.tsv"))
            dir = dir.Parent
        End While
        If dir Is Nothing Then Throw New DirectoryNotFoundException("run inside the repository")
        Return dir.FullName
    End Function

    Private Function Num(text As String) As Double
        Return Double.Parse(text, CultureInfo.InvariantCulture)
    End Function

    Private Function Whole(text As String) As Integer
        Return Integer.Parse(text, CultureInfo.InvariantCulture)
    End Function

    Private Function NumList(text As String) As Double()
        Return text.Split(","c).Where(Function(t) t.Length > 0).Select(AddressOf Num).ToArray()
    End Function

    Private Function Singles(a As Double()) As Single()
        Return a.Select(Function(v) CSng(v)).ToArray()
    End Function

    Private Function WindowOf(s As String) As Window
        Select Case s
            Case "rectangular" : Return Window.Rectangular
            Case "hann" : Return Window.Hann
            Case "hamming" : Return Window.Hamming
            Case "blackman" : Return Window.Blackman
            Case "blackman_harris" : Return Window.BlackmanHarris
            Case "flat_top" : Return Window.FlatTop
            Case Else : Throw New ArgumentException(s)
        End Select
    End Function

    ' One row of tests/fixtures/values.tsv: arguments, value and the scale of the tolerance.
    Private Structure Row
        Public Args As String()
        Public Value As String
        Public Scale As Double
    End Structure

    Private Function Rows(fn As String) As List(Of Row)
        Dim found As New List(Of Row)
        For Each line As String In File.ReadAllLines(Path.Combine(Root, "tests/fixtures/values.tsv")).Skip(2)
            Dim c As String() = line.Split(ControlChars.Tab)
            If c(0) = fn Then
                found.Add(New Row With {.Args = c(1).Split(";"c), .Value = c(3), .Scale = If(c(4).Length = 0, 1.0, Num(c(4)))})
            End If
        Next
        Return found
    End Function

    ' Given the rows of tests/fixtures/drw.tsv, when Visual Basic calls the numbers-only functions, then each agrees at 1e-14 (the C# limit).
    Private Sub ReplayNumbers()
        Dim seen As Integer = 0
        For Each line As String In File.ReadAllLines(Path.Combine(Root, "tests/fixtures/drw.tsv")).Skip(2)
            Dim c As String() = line.Split(ControlChars.Tab)
            If c(0) <> "covariance" AndAlso c(0) <> "structure_function" AndAlso c(0) <> "power" Then Continue For
            Dim a As String() = c(1).Split(";"c)
            Dim want As Double = NumList(c(3))(0)
            Dim x As Double = Num(a(0))
            Dim sd As Double = Num(a(1))
            Dim tau As Double = Num(a(2))
            Dim got As Double
            Select Case c(0)
                Case "covariance" : got = Api.DrwCovariance(x, sd, tau)
                Case "power" : got = Api.DrwPower(x, sd, tau)
                Case Else : got = Api.DrwStructureFunction(x, sd, tau)
            End Select
            Close(got, want, 1.0E-14 * Math.Max(1.0, Math.Abs(want)), c(0))
            seen += 1
        Next
        Check(seen >= 30, $"too few rows replayed: {seen}")
    End Sub

    ' Given the cosine_window and kaiser rows, when the Single forms run, then they agree at 64 and 128 eps of Single (the C# limits).
    Private Sub ReplaySingle()
        Dim seen As Integer = 0
        For Each r As Row In Rows("cosine_window")
            Dim sym As Symmetry = If(r.Args(1) = "periodic", Symmetry.Periodic, Symmetry.Symmetric)
            Dim want As Double() = NumList(r.Value)
            Dim got As Single() = Api.CosineWindowF(WindowOf(r.Args(0)), sym, Whole(r.Args(2)))
            Check(got.Length = want.Length, "length")
            For i As Integer = 0 To want.Length - 1
                Close(got(i), want(i), 64 * Eps32 * r.Scale, "Single " & String.Join(";", r.Args))
            Next
            seen += 1
        Next
        For Each r As Row In Rows("kaiser")
            Dim want As Double() = NumList(r.Value)
            Dim got As Single() = Api.Kaiser(CSng(Num(r.Args(0))), want.Length)
            Check(got.Length = want.Length, "kaiser length")
            For i As Integer = 0 To want.Length - 1
                Close(got(i), want(i), 128 * Eps32 * r.Scale, "kaiser Single")
            Next
            seen += 1
        Next
        Check(seen > 0, "no rows")
    End Sub

    ' Given the cosine_window and welch rows, when the array functions run, then each array agrees at 8 and 128 eps (the C# limits).
    Private Sub ReplayArray()
        For Each r As Row In Rows("cosine_window")
            Dim sym As Symmetry = If(r.Args(1) = "periodic", Symmetry.Periodic, Symmetry.Symmetric)
            Dim want As Double() = NumList(r.Value)
            Dim got As Double() = Api.CosineWindow(WindowOf(r.Args(0)), sym, Whole(r.Args(2)))
            Check(got.Length = want.Length, "length")
            For i As Integer = 0 To want.Length - 1
                Close(got(i), want(i), 8 * Eps64 * r.Scale, String.Join(";", r.Args))
            Next
        Next
        Dim seen As Integer = 0
        For Each r As Row In Rows("welch")
            Dim got As Double() = WelchOf(r, Nothing)
            Dim want As Double() = NumList(r.Value)
            Dim bins As Integer = got.Length
            Check(want.Length = 2 * bins, "welch length")
            For k As Integer = 0 To bins - 1
                Close(got(k), want(bins + k), 128 * Eps64 * r.Scale, "welch " & String.Join(";", r.Args.Take(6)))
            Next
            seen += 1
        Next
        Check(seen > 0, "no welch rows")
    End Sub

    ' The welch row: rate;n;overlap;window;detrend;scaling;samples. A std_dev array selects WelchU.
    Private Function WelchOf(r As Row, sd As Double()) As Double()
        Dim n As Integer = Whole(r.Args(1))
        Dim win As Double() = Api.CosineWindow(If(r.Args(3) = "hann", Window.Hann, Window.Rectangular), Symmetry.Periodic, n)
        Dim detrend As Detrend = If(r.Args(4) = "none", Detrend.None, Detrend.Constant)
        Dim scaling As Scaling = If(r.Args(5) = "density", Scaling.Density, Scaling.Spectrum)
        Dim x As Double() = NumList(r.Args(6))
        If sd Is Nothing Then
            Return Api.Welch(x, Num(r.Args(0)), win, Whole(r.Args(2)), detrend, scaling)
        End If
        Dim res As PowerUncertainty = Api.WelchU(x, sd, Num(r.Args(0)), win, Whole(r.Args(2)), detrend, scaling)
        Dim bins As Integer = n \ 2 + 1
        Check(res.UncertaintyStdDev.Length = bins AndAlso res.Bias.Length = bins AndAlso res.DegreesOfFreedom.Length = bins, "uncertainty lengths")
        Check(res.UncertaintyStdDev.All(Function(u) u >= 0 AndAlso Not Double.IsNaN(u)), "uncertainty is not negative")
        Return res.Power
    End Function

    ' Given the polar rows, when Visual Basic calls Polar with a record, then the four fields agree at 1e-14 (the C# limit).
    Private Sub ReplayRecord()
        Dim rowList As List(Of Row) = Rows("polar")
        Check(rowList.Count = 12, "12 polar rows")
        For Each r As Row In rowList
            Dim v As Double() = r.Args.Select(AddressOf Num).ToArray()
            Dim p As Polar = Api.Polar(New Complex(v(0), v(1)), New ComplexVariance(v(2), v(3), v(4)))
            Dim want As Double() = NumList(r.Value)
            Dim got As Double() = {p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}
            For i As Integer = 0 To 3
                Close(got(i), want(i), 1.0E-14 * (1 + Math.Abs(want(i))), "polar")
            Next
        Next
    End Sub

    ' Given the welch rows and a std_dev of 0.1, when WelchU runs, then its power agrees with the welch fixture and its other results are valid.
    Private Sub ReplayUncertainty()
        Dim seen As Integer = 0
        For Each r As Row In Rows("welch")
            Dim got As Double() = WelchOf(r, New Double() {0.1})
            Dim want As Double() = NumList(r.Value)
            Dim bins As Integer = got.Length
            For k As Integer = 0 To bins - 1
                Close(got(k), want(bins + k), 128 * Eps64 * r.Scale, "welch_u " & String.Join(";", r.Args.Take(6)))
            Next
            seen += 1
        Next
        Check(seen > 0, "no welch rows")
    End Sub

    ' Given a zero value with a zero variance, when Visual Basic calls Polar, then it catches SpectralEstException with its kind and field.
    Private Sub RejectedInput()
        Dim caught As SpectralEstException = Nothing
        Try
            Api.Polar(New Complex(0, 0), New ComplexVariance(0, 0, 0))
        Catch e As SpectralEstException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = ErrorKind.InvalidInput, $"kind {caught.Kind}")
        Check(caught.Argument = "value", $"argument {caught.Argument}")
        Check(caught.Reason.Length > 0, "reason")
        Check(caught.Message.StartsWith("InvalidInput: value:", StringComparison.Ordinal), caught.Message)
        Check(Api.Kaiser(5.0, 3).Length = 3, "the process goes on after an error")
    End Sub

    ' Given vb/README.md, when each name in the first column of the function table is looked up, then the assembly has it.
    Private Sub PageNames(pagePath As String)
        Dim text As String = File.ReadAllText(pagePath)
        Dim methods As HashSet(Of String) = GetType(Api).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name).ToHashSet()
        Dim types As HashSet(Of String) = GetType(Api).Assembly.GetExportedTypes().Select(Function(t) t.Name).ToHashSet()
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(text, "^\| `([A-Za-z0-9]+)` \|", RegexOptions.Multiline)
            Dim name As String = m.Groups(1).Value
            Check(methods.Contains(name) OrElse types.Contains(name), $"the page names {name}, the assembly has no such name")
            count += 1
        Next
        Check(count >= 40, $"the table of the page has {count} lines")
    End Sub
End Module
