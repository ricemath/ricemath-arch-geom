using System;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.ArchGeom;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetailNative
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];

    public readonly string FieldText()
    {
        fixed (byte* p = Field)
        {
            return Text(p, 32);
        }
    }

    public readonly string ReasonText()
    {
        fixed (byte* p = Reason)
        {
            return Text(p, 128);
        }
    }

    private static string Text(byte* p, int size)
    {
        int length = 0;
        while (length < size && p[length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(p, length);
    }
}

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_arch_geom_capi";

    [LibraryImport(Library, EntryPoint = "rm_archgeom_version")]
    internal static partial byte* Version();
}

internal static unsafe class Helpers
{
    internal static ReadOnlySpan<T> NonEmpty<T>(ReadOnlySpan<T> span)
        where T : unmanaged
    {
        return span.IsEmpty ? new T[1] : span;
    }

    internal static nuint Pairs<T>(ReadOnlySpan<T> span, string name)
    {
        if (span.Length % 2 != 0)
        {
            throw new ArgumentException("the numbers must be x,y pairs", name);
        }

        return (nuint)(span.Length / 2);
    }

    internal static nuint Capacity(nuint vertices)
    {
        return Math.Max(8, (2 * vertices) + 4);
    }

    // The core reports the needed size in count when a private buffer is too small.
    internal static bool Grow(int code, in ErrorDetailNative detail, nuint count, ref nuint capacity)
    {
        if (code != 0 && count > capacity && detail.ReasonText().StartsWith("the buffer is too small", StringComparison.Ordinal))
        {
            capacity = count;
            return true;
        }

        return false;
    }
}

/// <summary>Finds the native library: the variable, then the package, then the system search.</summary>
internal static class Loader
{
    internal const string Variable = "RICEMATH_ARCH_GEOM_LIB";

    // A library that installs its own native resolver at load needs a module initializer.
#pragma warning disable CA2255
    [ModuleInitializer]
    internal static void Install()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }
#pragma warning restore CA2255

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_arch_geom_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_arch_geom_capi.dylib" : "libricemath_arch_geom_capi.so";
    }

    internal static string Missing()
    {
        return $"The native library {FileName()} was not found. Set the environment variable {Variable} to the full path of {FileName()}, "
            + "or install the package that holds it for this platform.";
    }

    private static string PackageFolder()
    {
        string arch = RuntimeInformation.OSArchitecture.ToString().ToLowerInvariant();
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        return Path.Combine(AppContext.BaseDirectory, "runtimes", os + "-" + arch, "native");
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string? given = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(given))
        {
            if (NativeLibrary.TryLoad(given, out IntPtr chosen))
            {
                return chosen;
            }

            throw new DllNotFoundException($"The file named by {Variable} could not be loaded: {given}. {Missing()}");
        }

        foreach (string folder in new[] { PackageFolder(), AppContext.BaseDirectory })
        {
            string file = Path.Combine(folder, FileName());
            if (File.Exists(file) && NativeLibrary.TryLoad(file, out IntPtr packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(FileName(), assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException(Missing());
    }
}
