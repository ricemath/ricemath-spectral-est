using System;
using System.Collections.Generic;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.SpectralEst;

/// <summary>Finds the C library. The variable RICEMATH_SPECTRAL_EST_LIB names the file.</summary>
internal static class Loader
{
    internal const string Library = "ricemath_spectral_est_capi";
    internal const string Variable = "RICEMATH_SPECTRAL_EST_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? Library + ".dll"
        : OperatingSystem.IsMacOS() ? "lib" + Library + ".dylib"
        : "lib" + Library + ".so";

    private static string PortableRid =>
        (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux")
        + "-" + RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();

#pragma warning disable CA2255
    [ModuleInitializer]
    internal static void Init() => NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
#pragma warning restore CA2255

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        var env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env) && NativeLibrary.TryLoad(env, out var fromEnv))
        {
            return fromEnv;
        }

        var baseDir = System.IO.Path.GetDirectoryName(assembly.Location) ?? string.Empty;
        foreach (var rid in new[] { RuntimeInformation.RuntimeIdentifier, PortableRid })
        {
            var packaged = System.IO.Path.Combine(baseDir, "runtimes", rid, "native", FileName);
            if (System.IO.File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out var fromPackage))
            {
                return fromPackage;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out var fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException(
            $"Cannot load the C library. Set the environment variable {Variable} to the full path of {FileName}"
            + (string.IsNullOrEmpty(env) ? "." : $" ({Variable} is set to \"{env}\", which did not load)."));
    }
}

internal static unsafe class Errors
{
    internal static void Check(int status, Detail* detail)
    {
        if (status == 0)
        {
            return;
        }

        var kind = status is >= 1 and <= 5 ? (ErrorKind)status : ErrorKind.Internal;
        var argument = Text(detail->Argument, 64);
        var reason = Text(detail->Reason, 256);
        throw new SpectralEstException(kind, argument, reason);
    }

    private static string Text(byte* p, int max)
    {
        var n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }
}

/// <summary>Holds pinned arrays for the time of one call.</summary>
internal sealed unsafe class Pins : IDisposable
{
    private readonly List<GCHandle> handles = new();

    public View<T> View<T>(ReadOnlySpan<T> items)
        where T : unmanaged
    {
        if (items.Length == 0)
        {
            return default;
        }

        var copy = items.ToArray();
        return new View<T> { Data = (T*)Pin(copy), Len = (nuint)copy.Length };
    }

    public Out<T> Buffer<T>(long length)
        where T : unmanaged => Buffer<T>(new T[checked((int)length)]);

    public Out<T> Buffer<T>(T[] data)
        where T : unmanaged
    {
        if (data.Length == 0)
        {
            return new Out<T>(data, default);
        }

        var staging = new T[data.Length];
        var native = new Buffer<T> { Data = (T*)Pin(data), Len = (nuint)data.Length, Staging = (T*)Pin(staging) };
        return new Out<T>(data, native);
    }

    public void Dispose()
    {
        foreach (var h in handles)
        {
            h.Free();
        }

        handles.Clear();
    }

    private IntPtr Pin(Array a)
    {
        var h = GCHandle.Alloc(a, GCHandleType.Pinned);
        handles.Add(h);
        return h.AddrOfPinnedObject();
    }
}
