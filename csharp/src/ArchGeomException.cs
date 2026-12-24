using System;
using System.Text;

namespace RiceMath.ArchGeom;

/// <summary>The kinds of error that the library reports.</summary>
public enum ErrorKind
{
    /// <summary>An input is outside its range or has the wrong shape.</summary>
    InvalidInput = 1,

    /// <summary>The result is not a finite number.</summary>
    NotFinite = 2,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The library caught an internal panic.</summary>
    Panic = 4,

    /// <summary>The library reported an error of an unknown kind.</summary>
    UnknownError = 5,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 6,

    /// <summary>The correlation matrix is not symmetric, has no unit diagonal, or is not positive semidefinite.</summary>
    BadCorrelation = 7,

    /// <summary>An output is unavailable (a jump across a seam), or no output has a usable uncertainty.</summary>
    Unavailable = 8,
}

/// <summary>The one exception of the library. It carries the fields of the C error detail.</summary>
public sealed class ArchGeomException : Exception
{
    internal ArchGeomException(
        ErrorKind kind,
        string field,
        string reason,
        int? parameterPosition,
        ulong? expected,
        ulong? found,
        ulong? index,
        double? expectedValue,
        double? foundValue)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        Field = field;
        Reason = reason;
        ParameterPosition = parameterPosition;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the name of the input that caused the error, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in plain words, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the zero-based place of the C parameter, when the error names one.</summary>
    public int? ParameterPosition { get; }

    /// <summary>Gets the expected count, when the library reports one.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the found count, when the library reports one.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the bad element, when the library reports one.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected value, when the library reports one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the found value, when the library reports one.</summary>
    public double? FoundValue { get; }

    internal static unsafe void ThrowIfFailed(int code, in ErrorDetailNative detail)
    {
        if (code == 0)
        {
            return;
        }

        int rawKind = code & 0xFF;
        ErrorKind kind = rawKind is >= 1 and <= 8 ? (ErrorKind)rawKind : ErrorKind.UnknownError;
        int place = code >> 8;
        uint set = detail.Set;
        throw new ArchGeomException(
            kind,
            detail.FieldText(),
            detail.ReasonText(),
            place > 0 ? place - 1 : null,
            (set & 1) != 0 ? detail.Expected : null,
            (set & 2) != 0 ? detail.Found : null,
            (set & 4) != 0 ? detail.Index : null,
            (set & 8) != 0 ? detail.ExpectedValue : null,
            (set & 16) != 0 ? detail.FoundValue : null);
    }

    private static string Describe(ErrorKind kind, string field, string reason)
    {
        var text = new StringBuilder(kind.ToString());
        if (field.Length > 0)
        {
            text.Append(": ").Append(field);
        }

        if (reason.Length > 0)
        {
            text.Append(": ").Append(reason);
        }

        return text.ToString();
    }
}
