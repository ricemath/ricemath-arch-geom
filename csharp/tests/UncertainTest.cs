using System;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.ArchGeom.Tests;

internal static class UncertainTest
{
    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p.Substring(1)));

    private static double[] List(string text) =>
        text.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    internal static void Run(string root)
    {
        PlainCallsStay();
        ReplayReference(root);
        Warnings();
        Errors();
        Coverage(root);
        PageExamples(root);
    }

    // Given plain calls with double and float arguments, when they compile and run, then no
    // overload is ambiguous and the uncertain value has the same bits as the plain value.
    private static void PlainCallsStay()
    {
        double plain = ArchGeom.PitchAngle(1.0, 2.0);
        float plainF = ArchGeom.PitchAngle(1.0f, 2.0f);
        Check.That(plainF > 0.46f && plainF < 0.47f, "float call runs");
        PropagationResult measured = ArchGeom.PitchAngle(new Measured(1.0, 0.01), new Measured(2.0, 0.02));
        Check.That(BitConverter.DoubleToInt64Bits(measured.Value) == BitConverter.DoubleToInt64Bits(plain), "uncertain value has the plain bits");
        PropagationResult exact = ArchGeom.PitchAngle(Measured.Exact(1.0), Measured.Exact(2.0));
        Check.That(exact.StdDev == 0.0, "all inputs exact give std_dev 0");
        double slope = ArchGeom.SlopeFactor(0.5);
        Check.That(BitConverter.DoubleToInt64Bits(ArchGeom.SlopeFactor(new Measured(0.5, 0.01)).Value) == BitConverter.DoubleToInt64Bits(slope), "slope_factor bits");
    }

    // Given the reference table, when the overloads run, then value, std_dev and gradient agree.
    private static void ReplayReference(string root)
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests/data/uncertain_reference.tsv"));
        int rows = 0;
        foreach (string line in lines.Where(l => l.Length > 0))
        {
            string[] f = line.Split('\t');
            double[] x = List(f[1]);
            double[] u = List(f[2]);
            var args = new object[x.Length];
            for (int k = 0; k < x.Length; k++)
            {
                args[k] = new Measured(x[k], u[k]);
            }

            MethodInfo? method = typeof(ArchGeom).GetMethod(Pascal(f[0]), args.Select(_ => typeof(Measured)).ToArray());
            Check.That(method != null, "overload for " + f[0]);
            if (method == null)
            {
                continue;
            }

            var result = (PropagationResult)method.Invoke(null, args)!;
            Close(result.Value, double.Parse(f[3], CultureInfo.InvariantCulture), f[0] + " value");
            Close(result.StdDev, double.Parse(f[4], CultureInfo.InvariantCulture), f[0] + " std_dev");
            double[] gradient = List(f[5]);
            Check.That(result.Gradient.Length == gradient.Length, f[0] + " gradient length");
            for (int k = 0; k < Math.Min(gradient.Length, result.Gradient.Length); k++)
            {
                Close(result.Gradient[k], gradient[k], f[0] + " gradient " + k);
            }

            rows++;
        }

        Check.That(rows == 11, "reference rows replayed: " + rows);
    }

    private static void Close(double got, double want, string what)
    {
        Check.That(Math.Abs(got - want) <= 1e-9 * Math.Max(Math.Abs(want), 1e-300), what + ": got " + got + ", want " + want);
    }

    // Given an input within two standard deviations of its limit, then the full result comes with a warning that names it.
    private static void Warnings()
    {
        PropagationResult near = ArchGeom.PitchAngle(new Measured(1.0, 0.01), new Measured(0.02, 0.01));
        Check.That(near.Warnings.Count > 0, "a near_limit warning is given");
        Check.That(near.Warnings.Any(w => w.Contains("run", StringComparison.Ordinal)), "the warning names the input");
        Check.That(near.ToString().Contains("WARNING", StringComparison.Ordinal), "ToString shows the warning");
        Check.That(near.IsAvailable && near.StdDev > 0.0, "the result is complete");
        PropagationResult far = ArchGeom.PitchAngle(new Measured(1.0, 0.01), new Measured(2.0, 0.02));
        Check.That(far.Warnings.Count == 0, "no warning far from the limits");
    }

    private static void Errors()
    {
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            ArchGeomException? caught = null;
            try
            {
                _ = new Measured(1.0, bad);
            }
            catch (ArchGeomException e)
            {
                caught = e;
            }

            Check.That(caught?.Kind == ErrorKind.BadStdDev && caught.Field == "std_dev", "bad std_dev " + bad);
        }

        ArchGeomException? native = null;
        try
        {
            ArchGeom.PitchAnglePropagate(new[] { new Measured(1.0, 0.01), new Measured(2.0, 0.02) }, new[] { 1.0, 2.0, 2.0, 1.0 });
        }
        catch (ArchGeomException e)
        {
            native = e;
        }

        Check.That(native?.Kind == ErrorKind.BadCorrelation, "bad correlation matrix");
        ArchGeomException? outside = null;
        try
        {
            ArchGeom.PitchAngle(new Measured(1.0, 0.1), new Measured(-2.0, 0.1));
        }
        catch (ArchGeomException e)
        {
            outside = e;
        }

        Check.That(outside?.Kind == ErrorKind.InvalidInput, "a nominal value outside its range is an error");
        ArchGeomException? prismInvalid = null;
        try
        {
            ArchGeom.TruncatedPrismVolume(
                new Measured(0.0, 0.01), new Measured(0.0, 0.01),
                new Measured(1.0, 0.01), new Measured(0.0, 0.01),
                new Measured(0.0, 0.01), new Measured(1.0, 0.01),
                new Measured(-1.0, 0.01), new Measured(1.0, 0.01), new Measured(1.0, 0.01));
        }
        catch (ArchGeomException e)
        {
            prismInvalid = e;
        }

        Check.That(prismInvalid?.Kind == ErrorKind.InvalidInput, "truncated_prism_volume invalid input is an error");
        double correlated = ArchGeom.PitchAnglePropagate(new[] { new Measured(1.0, 0.01), new Measured(2.0, 0.02) }, new[] { 1.0, 0.5, 0.5, 1.0 }).StdDev;
        double independent = ArchGeom.PitchAngle(new Measured(1.0, 0.01), new Measured(2.0, 0.02)).StdDev;
        Check.That(correlated != independent, "the correlation matrix changes std_dev");
    }

    // Given the scope table, then each in-scope function has an overload with Measured arguments and a Propagate method.
    private static void Coverage(string root)
    {
        string scope = File.ReadAllText(Path.Combine(root, "docs/uncertainty-scope.md"));
        var names = Regex.Matches(scope, @"^\| `(\w+)` \| in scope \|", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToList();
        Check.That(names.Count > 30, "in-scope functions found: " + names.Count);
        MethodInfo[] methods = typeof(ArchGeom).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string name in names)
        {
            bool overload = methods.Any(m => m.Name == Pascal(name) && m.ReturnType == typeof(PropagationResult)
                && m.GetParameters().All(p => p.ParameterType == typeof(Measured)));
            bool propagate = methods.Any(m => m.Name == Pascal(name) + "Propagate");
            Check.That(overload && propagate, "uncertain forms of " + name);
        }
    }

    // Given csharp/README.md, when the examples of its uncertainty section run, then the output is equal to the page.
    private static void PageExamples(string root)
    {
        string page = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        double plain = ArchGeom.RafterLength(12.0, 0.5);
        PropagationResult rafter = ArchGeom.RafterLength(new Measured(12.0, 0.1), new Measured(0.5, 0.01));
        PropagationResult warned = ArchGeom.RafterLength(new Measured(0.1, 0.06), Measured.Exact(0.5));
        string[] lines =
        {
            string.Create(CultureInfo.InvariantCulture, $"rafter length: {plain:F4}"),
            string.Create(CultureInfo.InvariantCulture, $"rafter length: {rafter.Value:F4} +/- {rafter.StdDev:F4}"),
            warned.ToString(),
        };
        foreach (string line in lines)
        {
            Check.That(page.Contains("\n" + line + "\n", StringComparison.Ordinal), "the page shows: " + line);
        }
    }
}
