using System;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.ArchGeom;

/// <summary>A measured number: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. It is finite and not negative; 0 means an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation. A negative, infinite or NaN value throws an <see cref="ArchGeomException"/>.</summary>
    public double StdDev { get; } = Check(StdDev);

    /// <summary>Makes an exact input: a standard deviation of 0.</summary>
    /// <param name="value">The exact value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    private static double Check(double stdDev)
    {
        if (double.IsNaN(stdDev) || double.IsInfinity(stdDev) || stdDev < 0.0)
        {
            throw new ArchGeomException(
                ErrorKind.BadStdDev,
                "std_dev",
                "the standard deviation must be finite and not negative",
                null,
                null,
                null,
                null,
                null,
                stdDev);
        }

        return stdDev;
    }
}

[StructLayout(LayoutKind.Sequential)]
internal struct MeasuredOutNative
{
    public double Value;
    public double StdDev;
    public int Note;
}

/// <summary>One output of an uncertain call. Reading <see cref="Value"/> or <see cref="StdDev"/> of an unavailable output throws.</summary>
public readonly struct MeasuredOutput
{
    private readonly double value;
    private readonly double stdDev;

    internal MeasuredOutput(string name, double value, double stdDev, bool available, string reason)
    {
        Name = name;
        this.value = value;
        this.stdDev = stdDev;
        IsAvailable = available;
        Reason = reason;
    }

    /// <summary>Gets the name of the output.</summary>
    public string Name { get; }

    /// <summary>Gets a value that tells whether this output has a usable value and std_dev.</summary>
    public bool IsAvailable { get; }

    /// <summary>Gets the reason when the output is unavailable, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the value. It has the same bits as the plain call.</summary>
    public double Value => IsAvailable ? value : throw Unavailable();

    /// <summary>Gets the standard deviation, in the unit of the value.</summary>
    public double StdDev => IsAvailable ? stdDev : throw Unavailable();

    /// <inheritdoc/>
    public override string ToString() =>
        IsAvailable
            ? string.Create(CultureInfo.InvariantCulture, $"{Name} = {value:R} +/- {stdDev:R}")
            : $"{Name} unavailable ({Reason})";

    private ArchGeomException Unavailable() =>
        new(ErrorKind.Unavailable, Name, Reason, null, null, null, null, null, null);
}

/// <summary>The result of an uncertain call: the outputs, the gradient and the warnings.</summary>
public sealed record PropagationResult
{
    internal PropagationResult(
        IReadOnlyList<string> inputNames,
        IReadOnlyList<MeasuredOutput> outputs,
        double[] gradient,
        IReadOnlyList<string> warnings)
    {
        InputNames = inputNames;
        Outputs = outputs;
        Gradient = gradient;
        Warnings = warnings;
    }

    /// <summary>Gets the names of the inputs, in the order of the call.</summary>
    public IReadOnlyList<string> InputNames { get; }

    /// <summary>Gets the outputs, in the order of the plain result.</summary>
    public IReadOnlyList<MeasuredOutput> Outputs { get; }

    /// <summary>Gets the partial derivatives, row-major: outputs by inputs, with exact inputs included.</summary>
    public double[] Gradient { get; }

    /// <summary>Gets the near_limit warnings. Each one names the input. A warning is not a failure.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the first output.</summary>
    public MeasuredOutput First => Outputs[0];

    /// <summary>Gets a value that tells whether the first output is available.</summary>
    public bool IsAvailable => First.IsAvailable;

    /// <summary>Gets the value of the first output; it throws when that output is unavailable.</summary>
    public double Value => First.Value;

    /// <summary>Gets the standard deviation of the first output; it throws when that output is unavailable.</summary>
    public double StdDev => First.StdDev;

    /// <summary>Gets an output by its name.</summary>
    /// <param name="name">The name of the output, as in the C header.</param>
    public MeasuredOutput this[string name]
    {
        get
        {
            foreach (MeasuredOutput output in Outputs)
            {
                if (output.Name == name)
                {
                    return output;
                }
            }

            throw new KeyNotFoundException("no output named " + name);
        }
    }

    /// <summary>Gets one partial derivative.</summary>
    /// <param name="output">The name of the output.</param>
    /// <param name="input">The name of the input.</param>
    /// <returns>The derivative of the output with respect to the input.</returns>
    public double Partial(string output, string input)
    {
        int row = -1;
        for (int k = 0; k < Outputs.Count; k++)
        {
            if (Outputs[k].Name == output)
            {
                row = k;
            }
        }

        int column = -1;
        for (int k = 0; k < InputNames.Count; k++)
        {
            if (InputNames[k] == input)
            {
                column = k;
            }
        }

        if (row < 0 || column < 0)
        {
            throw new KeyNotFoundException("no output " + output + " or input " + input);
        }

        return Gradient[(row * InputNames.Count) + column];
    }

    /// <inheritdoc/>
    public override string ToString()
    {
        var text = new StringBuilder();
        for (int k = 0; k < Outputs.Count; k++)
        {
            text.Append(k == 0 ? string.Empty : "; ").Append(Outputs[k]);
        }

        foreach (string warning in Warnings)
        {
            text.Append(" [WARNING ").Append(warning).Append(']');
        }

        return text.ToString();
    }
}

internal static unsafe class Uncertain
{
    private const int NearLimit = 1;
    private const int UnavailableNote = 2;

    internal static void CheckShape(ReadOnlySpan<Measured> inputs, ReadOnlySpan<double> correlation, int count)
    {
        if (inputs.Length != count)
        {
            throw new ArgumentException("expected " + count + " inputs, found " + inputs.Length, nameof(inputs));
        }

        if (!correlation.IsEmpty && correlation.Length != count * count)
        {
            throw new ArgumentException("the correlation matrix must have " + (count * count) + " numbers (row-major)", nameof(correlation));
        }
    }

    internal static PropagationResult Build(string[] inputs, string[] outputs, Span<MeasuredOutNative> native, Span<double> gradient)
    {
        var list = new List<MeasuredOutput>(outputs.Length);
        var warnings = new List<string>();
        for (int k = 0; k < outputs.Length; k++)
        {
            MeasuredOutNative item = native[k];
            int kind = item.Note & 0xFF;
            int place = item.Note >> 8;
            string text = Text(item.Note);
            if (kind == NearLimit)
            {
                string source = place > 0 && place <= inputs.Length ? "input " + inputs[place - 1] + ": " : string.Empty;
                string warning = source + text + " (output " + outputs[k] + ")";
                if (!warnings.Contains(warning))
                {
                    warnings.Add(warning);
                }
            }

            bool available = kind != UnavailableNote;
            list.Add(new MeasuredOutput(outputs[k], item.Value, item.StdDev, available, available ? string.Empty : text));
        }

        return new PropagationResult(inputs, list, gradient.ToArray(), warnings);
    }

    private static string Text(int note)
    {
        byte* p = Native.NoteText(note);
        return p == null ? string.Empty : Marshal.PtrToStringUTF8((IntPtr)p) ?? string.Empty;
    }
}
