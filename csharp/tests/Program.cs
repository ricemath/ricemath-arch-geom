using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;

namespace RiceMath.ArchGeom.Tests;

internal static class Check
{
    private static int failures;

    internal static void That(bool condition, string message)
    {
        if (!condition)
        {
            failures++;
            Console.Error.WriteLine("FAIL: " + message);
        }
    }

    internal static int Finish(string name)
    {
        Console.WriteLine(failures == 0 ? name + ": ok" : name + ": " + failures + " failures");
        return failures;
    }
}

internal static class Program
{
    private static int Main(string[] args)
    {
        string root = args.Length > 0 ? args[0] : Directory.GetCurrentDirectory();
        CoverageTest.Run(root);
        ReplayTest.Run(root);
        UncertainTest.Run(root);
        ErrorTest.Run();
        PolygonToolsTest.Run();
        PageExampleTest.Run(root);
        ThreadTest.Run();
        return Check.Finish("csharp tests") == 0 ? 0 : 1;
    }
}

internal static class CoverageTest
{
    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p.Substring(1)));

    internal static void Run(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_archgeom.h"));
        string page = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        string section = Regex.Match(page, @"^## Not callable\n(.*?)(?=^## |\z)", RegexOptions.Multiline | RegexOptions.Singleline).Groups[1].Value;
        var exceptions = Regex.Matches(section, @"^- `(\w+)`: (.+)$", RegexOptions.Multiline)
            .ToDictionary(m => m.Groups[1].Value, m => m.Groups[2].Value);
        var names = Regex.Matches(header, @"rm_archgeom_(\w+)\(").Select(m => m.Groups[1].Value).ToList();
        Check.That(names.Count > 50, "header functions found: " + names.Count);
        MethodInfo[] methods = typeof(ArchGeom).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string name in names)
        {
            // The number forms of this language come with their own task.
            if ((name.EndsWith("_ratio", StringComparison.Ordinal) || name.EndsWith("_i64", StringComparison.Ordinal))
                && names.Contains(name.Substring(0, name.LastIndexOf('_'))))
            {
                continue;
            }

            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = f32 ? name.Substring(0, name.Length - 4) : name;
            if (exceptions.ContainsKey(name) || exceptions.ContainsKey(baseName))
            {
                Check.That(exceptions.GetValueOrDefault(name, exceptions.GetValueOrDefault(baseName, ""))!.Length > 10, "reason for " + name);
                continue;
            }

            var found = methods.Where(m => m.Name == Pascal(baseName)).ToList();
            Check.That(found.Count > 0, "no C# method for " + name);
            if (f32)
            {
                Check.That(found.Any(m => m.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal))),
                    "no float overload for " + name);
            }
        }

        foreach (string listed in exceptions.Keys)
        {
            Check.That(names.Contains(listed), "README lists a function that the header lacks: " + listed);
        }

        Check.That(ArchGeom.Version().Length > 0, "version");
        Check.Finish("CoverageTest");
    }
}

internal static class ErrorTest
{
    internal static void Run()
    {
        var bad = Assert<ArchGeomException>(() => ArchGeom.PitchAngle(-1.0, 1.0));
        Check.That(bad != null && bad.Kind == ErrorKind.InvalidInput && bad.Field == "rise", "negative rise: " + bad?.Message);
        Check.That(bad != null && bad.Reason.Length > 0 && bad.ParameterPosition == 0, "reason and position");
        var nan = Assert<ArchGeomException>(() => ArchGeom.RafterLength(double.NaN, 0.5));
        Check.That(nan != null && nan.Kind is ErrorKind.InvalidInput or ErrorKind.NotFinite, "nan input");
        var f32 = Assert<ArchGeomException>(() => ArchGeom.PitchAngle(-1.0f, 1.0f));
        Check.That(f32 != null && f32.Kind == ErrorKind.InvalidInput, "f32 error");
        var verts = Assert<ArchGeomException>(() => ArchGeom.PolygonProps(new double[] { 0, 0, 1, 1 }));
        Check.That(verts != null && verts.Kind == ErrorKind.InvalidInput, "two vertices");
        Assert<ArgumentException>(() => ArchGeom.PolygonProps(new double[] { 0, 0, 1 }));
        Check.That(Math.Abs(ArchGeom.PitchAngle(1.0, 1.0) - Math.PI / 4) < 1e-12, "process alive after errors");
        Check.Finish("ErrorTest");
    }

    private static T? Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        Check.That(false, "no " + typeof(T).Name);
        return null;
    }
}

internal static class PolygonToolsTest
{
    internal static void Run()
    {
        double[] square = { 0, 0, 1, 0, 1, 1, 0, 1 };
        Check.That(Math.Abs(ArchGeom.PolygonProps(square).Area - 1.0) < 1e-12, "square area");
        Check.That(ArchGeom.PolygonTriangulate(square).Length == 6, "two triangles");
        Check.That(ArchGeom.PolygonOffset(square, 0.1, 2.0).Length == 8, "offset square");
        float[] squareF = { 0, 0, 1, 0, 1, 1, 0, 1 };
        Check.That(ArchGeom.PolygonTriangulate(squareF).Length == 6, "two triangles f32");
        double[] clipped = ArchGeom.PolygonClipHalfPlane(square, new double[] { 0.5, 0 }, new double[] { 0.5, 1 });
        Check.That(clipped.Length >= 6, "half plane clip");
        Check.That(ArchGeom.PolygonClipConvex(square, new double[] { 0.5, 0.5, 2, 0.5, 2, 2, 0.5, 2 }).Length >= 6, "convex clip");
        double[] outer = { 0, 0, 4, 0, 4, 4, 0, 4 };
        double[] hole = { 1, 1, 2, 1, 2, 2, 1, 2 };
        Check.That(Math.Abs(ArchGeom.PolygonWithHolesProps(outer, new[] { hole }).Area - 15.0) < 1e-9, "area with a hole");
        var groups = ArchGeom.HipRoofFraming(10, 6, 0.5, 0.4);
        Check.That(groups.Length > 0 && groups[0].Count > 0, "framing groups");
        var grid = new WindowGrid(1, 1, 0.1, 0.1, 2, 2);
        var shade = ArchGeom.WindowGridShade(new FiniteOverhang(0.5, 0.1, 0.1, 0.1), 0.2, grid, 0.6, 0.3);
        Check.That(shade.Cells.Length == 4, "grid cells");
        Check.That(ArchGeom.StairCheck(0.17, 0.28, new StairLimits(0.1, 0.2, 0.25, 0.4, 0.5, 0.7)).AllOk, "stair check");
        Check.Finish("PolygonToolsTest");
    }
}

internal static class ThreadTest
{
    internal static void Run()
    {
        double want = ArchGeom.RafterLength(4.0, 0.5);
        var layout = ArchGeom.StairLayout(2.7, 0.18, 0.28);
        int bad = 0;
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int i = 0; i < 2000; i++)
            {
                if (ArchGeom.RafterLength(4.0, 0.5) != want || ArchGeom.StairLayout(2.7, 0.18, 0.28) != layout)
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check.That(bad == 0, "four threads agree: " + bad);
        Check.Finish("ThreadTest");
    }
}

internal static partial class ReplayTest
{
    private static readonly Dictionary<string, int> Rows = new();

    private static double Num(string text)
    {
        string lower = text.ToLowerInvariant();
        return lower switch
        {
            "nan" => double.NaN,
            "inf" => double.PositiveInfinity,
            "-inf" => double.NegativeInfinity,
            _ => double.Parse(lower, CultureInfo.InvariantCulture),
        };
    }

    private static float[] Fs(double[] values) => values.Select(v => (float)v).ToArray();

    // A last unpaired coordinate is not a vertex.
    private static double[] Verts(double[] a, int from) => a.Skip(from).Take((a.Length - from) / 2 * 2).ToArray();

    private static double[] Flat(object? value)
    {
        var list = new List<double>();
        Append(list, value);
        return list.ToArray();
    }

    private static void Append(List<double> list, object? value)
    {
        switch (value)
        {
            case double d:
                list.Add(d);
                break;
            case float f:
                list.Add(f);
                break;
            case bool b:
                list.Add(b ? 1 : 0);
                break;
            case uint or int or long or ulong:
                list.Add(Convert.ToDouble(value, CultureInfo.InvariantCulture));
                break;
            case Array array when value.GetType().GetElementType()!.IsPrimitive:
                foreach (object? item in array)
                {
                    Append(list, item);
                }

                break;
            case Array array:
                list.Add(array.Length);
                foreach (object? item in array)
                {
                    Append(list, item);
                }

                break;
            default:
                foreach (PropertyInfo property in value!.GetType().GetProperties())
                {
                    if (property.Name == "EqualityContract")
                    {
                        continue;
                    }

                    Append(list, property.GetValue(value));
                }

                break;
        }
    }

    private static void Replay(string file, bool f32)
    {
        bool header = true;
        double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
        foreach (string line in File.ReadAllLines(file))
        {
            if (line.StartsWith('#') || string.IsNullOrWhiteSpace(line))
            {
                continue;
            }

            if (header)
            {
                Check.That(line == "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx", "columns of " + file);
                header = false;
                continue;
            }

            string[] c = line.Split('\t');
            if (c[1] != "-")
            {
                continue;
            }

            double[] args = c[3].Split(',').Select(Num).ToArray();
            string error = c[0] == "overhang_fins_shade" ? c[5].Replace("window_width", "width").Replace("window_height", "height") : c[5];
            string at = (f32 ? "f32 " : "f64 ") + c[0] + " " + c[2];
            string key = c[0] + (f32 ? "/f32" : "/f64");
            Rows[key] = Rows.GetValueOrDefault(key) + 1;
            try
            {
                double[] values = Run(c[0], args, f32);
                if (error != "-")
                {
                    Check.That(false, at + ": want " + error + " got a result");
                    continue;
                }

                double y = values[int.Parse(c[4], CultureInfo.InvariantCulture)];
                double o = Num(c[6]);
                double bound = Num(c[8]) * eps * Num(c[7]);
                Check.That(Math.Abs(y - o) <= bound, at + ": got " + y + " oracle " + o + " bound " + bound);
                if (c[9] != "-")
                {
                    double x = Num(c[9]);
                    Check.That(Math.Abs(y - x) <= bound + Math.Abs(x - o), at + ": route x got " + y + " x " + x);
                }
            }
            catch (ArchGeomException e)
            {
                if (error.StartsWith("InvalidInput:", StringComparison.Ordinal))
                {
                    Check.That(e.Kind == ErrorKind.InvalidInput && e.Field == error.Substring(13), at + ": want " + error + " got " + e.Message);
                }
                else
                {
                    Check.That(error == "NotFinite" && e.Kind == ErrorKind.NotFinite, at + ": want " + error + " got " + e.Message);
                }
            }
        }
    }

    internal static void Run(string root)
    {
        string fixtures = Path.Combine(root, "tests/fixtures");
        Replay(Path.Combine(fixtures, "cases.tsv"), false);
        Replay(Path.Combine(fixtures, "cases_f32.tsv"), true);
        foreach (string file in new[] { "stair_winder", "stair_headroom", "rust/rafter_cuts", "rust/framing", "rust/shade_window" })
        {
            Replay(Path.Combine(root, "tests/data", file + ".tsv"), false);
            Replay(Path.Combine(root, "tests/data", file + "_f32.tsv"), true);
        }

        foreach (string name in new[] { "pitch_angle", "stair_check", "polygon_props", "shadow_angles", "hip_valley", "arc_from_chord_rise", "fin_shade" })
        {
            Check.That(Rows.GetValueOrDefault(name + "/f64") > 0, "no f64 rows of " + name);
            Check.That(Rows.GetValueOrDefault(name + "/f32") > 0, "no f32 rows of " + name);
        }

        Check.Finish("ReplayTest");
    }
}

internal static class PageExampleTest
{
    private static string Show(IEnumerable<double> ring) =>
        string.Join(" ", ring.Select(v => v.ToString("F1", CultureInfo.InvariantCulture)));

    // Given csharp/README.md, when the stair, framing, shade and polygon examples run, then the page shows their output.
    internal static void Run(string root)
    {
        string page = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var tread = ArchGeom.WinderTread(Math.PI / 2, 1.0, 3.0, 1.5);
        var flight = ArchGeom.FlightClearHeight(3.0, 5.0, 1.0, 2.5);
        var landings = ArchGeom.StairLandings(3.0, 0.25, 1.5, 0.3, 1.0);
        var cuts = ArchGeom.RafterCuts(0.5, 0.75);
        var plate = new FiniteOverhang(0.5, 0.2, 0.3, 0.3);
        var grid = new WindowGrid(1.0, 1.5, 0.2, 0.2, 2, 2);
        double[] square = { 0, 0, 4, 0, 4, 4, 0, 4 };
        double[] other = { 1, 1, 5, 1, 5, 5, 1, 5 };
        double[] small = { 0, 0, 2, 0, 2, 2, 0, 2 };
        string[] lines =
        {
            string.Create(CultureInfo.InvariantCulture, $"winder tread narrow width: {tread.NarrowWidth:F4}"),
            string.Create(CultureInfo.InvariantCulture, $"flight clear height: {flight.Vertical:F4} {flight.Normal:F4}"),
            string.Create(CultureInfo.InvariantCulture, $"winder clear height: {ArchGeom.WinderClearHeight(Math.PI / 2, 1.5, Math.PI / 4, 2.5):F4}"),
            string.Create(CultureInfo.InvariantCulture, $"headroom opening start: {ArchGeom.HeadroomOpeningStart(3.0, 5.0, 2.5, 2.0):F4}"),
            string.Create(CultureInfo.InvariantCulture, $"stair landings: {landings.Risers} {landings.Flights} {landings.TotalRun:F4}"),
            string.Create(CultureInfo.InvariantCulture, $"rafter cuts: {cuts.BackingA:F4} {cuts.SideCutA:F4}"),
            string.Create(CultureInfo.InvariantCulture, $"hip roof framing groups: {ArchGeom.HipRoofFraming(10.0, 6.0, 0.5, 0.6).Length}"),
            string.Create(CultureInfo.InvariantCulture, $"overhang fins shade: {ArchGeom.OverhangFinsShade(plate, 0.2, 2.0, 1.5, 0.8, 0.7):F4}"),
            string.Create(CultureInfo.InvariantCulture, $"window grid shade: {ArchGeom.WindowGridShade(plate, 0.2, grid, 0.8, 0.7).Total:F4}"),
            "triangulate: " + string.Join(" ", ArchGeom.PolygonTriangulate(small)),
            "clip half plane: " + Show(ArchGeom.PolygonClipHalfPlane(small, new double[] { 1, 0 }, new double[] { 1, 2 })),
            "clip convex: " + Show(ArchGeom.PolygonClipConvex(square, other)),
            "offset: " + Show(ArchGeom.PolygonOffset(square, -0.5, 2.0)),
        };
        foreach (string line in lines)
        {
            Check.That(page.Contains("\n" + line + "\n", StringComparison.Ordinal), "the page shows: " + line);
        }
    }
}
