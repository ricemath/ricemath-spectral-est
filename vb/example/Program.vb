Imports System
Imports RiceMath.SpectralEst

Module Program
    Sub Main()
        Dim window As Double() = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 4)
        Console.WriteLine(String.Join(" ", window))
    End Sub
End Module
