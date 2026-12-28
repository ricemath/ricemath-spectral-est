Imports System
Imports RiceMath.SpectralEst

Module Program
    Sub Main()
        Dim weights As Double() = SpectralEst.CosineWindow(Window.Hann, Symmetry.Periodic, 4)
        Console.WriteLine(String.Join(" ", weights))
    End Sub
End Module
