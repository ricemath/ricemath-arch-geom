using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace RiceMath.ArchGeom;

public static unsafe partial class ArchGeom
{
    /// <summary>Gets the version text of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8((IntPtr)Native.Version()) ?? string.Empty;

    /// <summary>Polygon properties of an outer ring minus holes; each ring holds x,y pairs.</summary>
    public static PolygonPropsResult PolygonWithHolesProps(ReadOnlySpan<double> outer, IReadOnlyList<double[]> holes)
    {
        ArgumentNullException.ThrowIfNull(holes);
        int n = holes.Count;
        var handles = new GCHandle[n];
        var pointers = new double*[Math.Max(n, 1)];
        var lengths = new nuint[Math.Max(n, 1)];
        PolygonPropsResult result = default;
        ErrorDetailNative detail = default;
        int code;
        try
        {
            for (int i = 0; i < n; i++)
            {
                if (holes[i].Length % 2 != 0)
                {
                    throw new ArgumentException("a hole must hold x,y pairs", nameof(holes));
                }

                handles[i] = GCHandle.Alloc(holes[i], GCHandleType.Pinned);
                pointers[i] = (double*)handles[i].AddrOfPinnedObject();
                lengths[i] = (nuint)(holes[i].Length / 2);
            }

            fixed (double* outer_p = Helpers.NonEmpty(outer))
            fixed (double** holes_p = pointers)
            fixed (nuint* lens_p = lengths)
            {
                code = Native.PolygonWithHolesProps(outer_p, Helpers.Pairs(outer, "outer"), holes_p, lens_p, (nuint)n, &result, &detail);
            }
        }
        finally
        {
            foreach (GCHandle handle in handles)
            {
                if (handle.IsAllocated)
                {
                    handle.Free();
                }
            }
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Offsets a simple ring by a signed distance; returns x,y pairs.</summary>
    public static double[] PolygonOffset(ReadOnlySpan<double> vertices, double distance, double miterLimit)
    {
        nuint n = Helpers.Pairs(vertices, "vertices");
        nuint capacity = Helpers.Capacity(n);
        while (true)
        {
            var output = new double[checked((int)capacity * 2)];
            nuint count = 0;
            ErrorDetailNative detail = default;
            int code;
            fixed (double* vertices_p = Helpers.NonEmpty(vertices))
            fixed (double* output_p = output)
            {
                code = Native.PolygonOffset(vertices_p, n, distance, miterLimit, output_p, capacity, &count, &detail);
            }

            if (Helpers.Grow(code, in detail, count, ref capacity))
            {
                continue;
            }

            ArchGeomException.ThrowIfFailed(code, in detail);
            return output.AsSpan(0, checked((int)count * 2)).ToArray();
        }
    }

    /// <summary>Triangulates a simple ring into zero-based index triples.</summary>
    public static int[] PolygonTriangulate(ReadOnlySpan<double> vertices)
    {
        nuint n = Helpers.Pairs(vertices, "vertices");
        nuint capacity = Helpers.Capacity(n);
        var scratch = new nuint[Math.Max((int)n, 1)];
        while (true)
        {
            var output = new nuint[checked((int)capacity * 3)];
            nuint count = 0;
            ErrorDetailNative detail = default;
            int code;
            fixed (double* vertices_p = Helpers.NonEmpty(vertices))
            fixed (nuint* output_p = output)
            fixed (nuint* scratch_p = scratch)
            {
                code = Native.PolygonTriangulate(vertices_p, n, output_p, capacity, scratch_p, n, &count, &detail);
            }

            if (Helpers.Grow(code, in detail, count, ref capacity))
            {
                continue;
            }

            ArchGeomException.ThrowIfFailed(code, in detail);
            var result = new int[checked((int)count * 3)];
            for (int i = 0; i < result.Length; i++)
            {
                result[i] = checked((int)output[i]);
            }

            return result;
        }
    }

    /// <summary>Keeps the part of a ring left of the directed line; each point holds two numbers.</summary>
    public static double[] PolygonClipHalfPlane(ReadOnlySpan<double> vertices, ReadOnlySpan<double> lineStart, ReadOnlySpan<double> lineEnd)
    {
        if (lineStart.Length != 2 || lineEnd.Length != 2)
        {
            throw new ArgumentException("line endpoints must each hold two numbers");
        }

        nuint n = Helpers.Pairs(vertices, "vertices");
        nuint capacity = Helpers.Capacity(n);
        while (true)
        {
            var output = new double[checked((int)capacity * 2)];
            nuint count = 0;
            ErrorDetailNative detail = default;
            int code;
            fixed (double* vertices_p = Helpers.NonEmpty(vertices))
            fixed (double* start_p = lineStart)
            fixed (double* end_p = lineEnd)
            fixed (double* output_p = output)
            {
                code = Native.PolygonClipHalfPlane(vertices_p, n, start_p, end_p, output_p, capacity, &count, &detail);
            }

            if (Helpers.Grow(code, in detail, count, ref capacity))
            {
                continue;
            }

            ArchGeomException.ThrowIfFailed(code, in detail);
            return output.AsSpan(0, checked((int)count * 2)).ToArray();
        }
    }

    /// <summary>Clips a ring to a strictly convex ring; both hold x,y pairs.</summary>
    public static double[] PolygonClipConvex(ReadOnlySpan<double> vertices, ReadOnlySpan<double> clip)
    {
        nuint n = Helpers.Pairs(vertices, "vertices");
        nuint m = Helpers.Pairs(clip, "clip");
        nuint capacity = Helpers.Capacity(n);
        while (true)
        {
            var output = new double[checked((int)capacity * 2)];
            var scratchA = new double[checked((int)capacity * 2)];
            var scratchB = new double[checked((int)capacity * 2)];
            nuint count = 0;
            ErrorDetailNative detail = default;
            int code;
            fixed (double* vertices_p = Helpers.NonEmpty(vertices))
            fixed (double* clip_p = Helpers.NonEmpty(clip))
            fixed (double* output_p = output)
            fixed (double* a_p = scratchA)
            fixed (double* b_p = scratchB)
            {
                code = Native.PolygonClipConvex(vertices_p, n, clip_p, m, output_p, capacity, a_p, capacity, b_p, capacity, &count, &detail);
            }

            if (Helpers.Grow(code, in detail, count, ref capacity))
            {
                continue;
            }

            ArchGeomException.ThrowIfFailed(code, in detail);
            return output.AsSpan(0, checked((int)count * 2)).ToArray();
        }
    }

    /// <summary>Signed grid volume; heights are row-major with the given columns per row.</summary>
    public static double GridVolume(ReadOnlySpan<double> heights, int columns, double dx, double dy, double datum)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(columns);
        double result = 0;
        ErrorDetailNative detail = default;
        int code;
        fixed (double* heights_p = Helpers.NonEmpty(heights))
        {
            code = Native.GridVolume(heights_p, (nuint)heights.Length, (nuint)columns, dx, dy, datum, &result, &detail);
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Signed triangular prism volume; vertices hold three x,y pairs and heights hold three numbers.</summary>
    public static double TruncatedPrismVolume(ReadOnlySpan<double> vertices, ReadOnlySpan<double> heights)
    {
        if (vertices.Length != 6 || heights.Length != 3)
        {
            throw new ArgumentException("a prism needs 6 vertex numbers and 3 heights");
        }

        double result = 0;
        ErrorDetailNative detail = default;
        int code;
        fixed (double* vertices_p = vertices)
        fixed (double* heights_p = heights)
        {
            code = Native.TruncatedPrismVolume(vertices_p, heights_p, &result, &detail);
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Rafter groups of a hip roof over a rectangle: common, hip and jack rafters.</summary>
    public static RafterGroup[] HipRoofFraming(double length, double width, double pitch, double spacing)
    {
        var groups = new RafterGroup[1024];
        nuint written = 0;
        ErrorDetailNative detail = default;
        int code;
        fixed (RafterGroup* groups_p = groups)
        {
            code = Native.HipRoofFraming(length, width, pitch, spacing, groups_p, (nuint)groups.Length, &written, &detail);
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return groups.AsSpan(0, checked((int)written)).ToArray();
    }

    /// <summary>Shaded areas of a window grid, row by row from the top, and their sum.</summary>
    public static WindowGridShadeResult WindowGridShade(FiniteOverhang overhang, double finProjection, WindowGrid grid, double verticalAngle, double horizontalAngle)
    {
        ulong count = (ulong)grid.Columns * grid.Rows;
        if (count >= 16777216UL)
        {
            throw new ArgumentException("grid is too large", nameof(grid));
        }

        var cells = new double[Math.Max((int)count, 1)];
        double total = 0;
        ErrorDetailNative detail = default;
        int code;
        fixed (double* cells_p = cells)
        {
            code = Native.WindowGridShade(&overhang, finProjection, &grid, verticalAngle, horizontalAngle, cells_p, (nuint)count, &total, &detail);
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return new WindowGridShadeResult(cells.AsSpan(0, (int)count).ToArray(), total);
    }

    /// <summary>Polygon properties of an outer ring minus holes; each ring holds x,y pairs.</summary>
    public static PolygonPropsResultF32 PolygonWithHolesProps(ReadOnlySpan<float> outer, IReadOnlyList<float[]> holes)
    {
        ArgumentNullException.ThrowIfNull(holes);
        int n = holes.Count;
        var handles = new GCHandle[n];
        var pointers = new float*[Math.Max(n, 1)];
        var lengths = new nuint[Math.Max(n, 1)];
        PolygonPropsResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        try
        {
            for (int i = 0; i < n; i++)
            {
                if (holes[i].Length % 2 != 0)
                {
                    throw new ArgumentException("a hole must hold x,y pairs", nameof(holes));
                }

                handles[i] = GCHandle.Alloc(holes[i], GCHandleType.Pinned);
                pointers[i] = (float*)handles[i].AddrOfPinnedObject();
                lengths[i] = (nuint)(holes[i].Length / 2);
            }

            fixed (float* outer_p = Helpers.NonEmpty(outer))
            fixed (float** holes_p = pointers)
            fixed (nuint* lens_p = lengths)
            {
                code = Native.PolygonWithHolesPropsF32(outer_p, Helpers.Pairs(outer, "outer"), holes_p, lens_p, (nuint)n, &result, &detail);
            }
        }
        finally
        {
            foreach (GCHandle handle in handles)
            {
                if (handle.IsAllocated)
                {
                    handle.Free();
                }
            }
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Offsets a simple ring by a signed distance; returns x,y pairs.</summary>
    public static float[] PolygonOffset(ReadOnlySpan<float> vertices, float distance, float miterLimit)
    {
        nuint n = Helpers.Pairs(vertices, "vertices");
        nuint capacity = Helpers.Capacity(n);
        while (true)
        {
            var output = new float[checked((int)capacity * 2)];
            nuint count = 0;
            ErrorDetailNative detail = default;
            int code;
            fixed (float* vertices_p = Helpers.NonEmpty(vertices))
            fixed (float* output_p = output)
            {
                code = Native.PolygonOffsetF32(vertices_p, n, distance, miterLimit, output_p, capacity, &count, &detail);
            }

            if (Helpers.Grow(code, in detail, count, ref capacity))
            {
                continue;
            }

            ArchGeomException.ThrowIfFailed(code, in detail);
            return output.AsSpan(0, checked((int)count * 2)).ToArray();
        }
    }

    /// <summary>Triangulates a simple ring into zero-based index triples.</summary>
    public static int[] PolygonTriangulate(ReadOnlySpan<float> vertices)
    {
        nuint n = Helpers.Pairs(vertices, "vertices");
        nuint capacity = Helpers.Capacity(n);
        var scratch = new nuint[Math.Max((int)n, 1)];
        while (true)
        {
            var output = new nuint[checked((int)capacity * 3)];
            nuint count = 0;
            ErrorDetailNative detail = default;
            int code;
            fixed (float* vertices_p = Helpers.NonEmpty(vertices))
            fixed (nuint* output_p = output)
            fixed (nuint* scratch_p = scratch)
            {
                code = Native.PolygonTriangulateF32(vertices_p, n, output_p, capacity, scratch_p, n, &count, &detail);
            }

            if (Helpers.Grow(code, in detail, count, ref capacity))
            {
                continue;
            }

            ArchGeomException.ThrowIfFailed(code, in detail);
            var result = new int[checked((int)count * 3)];
            for (int i = 0; i < result.Length; i++)
            {
                result[i] = checked((int)output[i]);
            }

            return result;
        }
    }

    /// <summary>Keeps the part of a ring left of the directed line; each point holds two numbers.</summary>
    public static float[] PolygonClipHalfPlane(ReadOnlySpan<float> vertices, ReadOnlySpan<float> lineStart, ReadOnlySpan<float> lineEnd)
    {
        if (lineStart.Length != 2 || lineEnd.Length != 2)
        {
            throw new ArgumentException("line endpoints must each hold two numbers");
        }

        nuint n = Helpers.Pairs(vertices, "vertices");
        nuint capacity = Helpers.Capacity(n);
        while (true)
        {
            var output = new float[checked((int)capacity * 2)];
            nuint count = 0;
            ErrorDetailNative detail = default;
            int code;
            fixed (float* vertices_p = Helpers.NonEmpty(vertices))
            fixed (float* start_p = lineStart)
            fixed (float* end_p = lineEnd)
            fixed (float* output_p = output)
            {
                code = Native.PolygonClipHalfPlaneF32(vertices_p, n, start_p, end_p, output_p, capacity, &count, &detail);
            }

            if (Helpers.Grow(code, in detail, count, ref capacity))
            {
                continue;
            }

            ArchGeomException.ThrowIfFailed(code, in detail);
            return output.AsSpan(0, checked((int)count * 2)).ToArray();
        }
    }

    /// <summary>Clips a ring to a strictly convex ring; both hold x,y pairs.</summary>
    public static float[] PolygonClipConvex(ReadOnlySpan<float> vertices, ReadOnlySpan<float> clip)
    {
        nuint n = Helpers.Pairs(vertices, "vertices");
        nuint m = Helpers.Pairs(clip, "clip");
        nuint capacity = Helpers.Capacity(n);
        while (true)
        {
            var output = new float[checked((int)capacity * 2)];
            var scratchA = new float[checked((int)capacity * 2)];
            var scratchB = new float[checked((int)capacity * 2)];
            nuint count = 0;
            ErrorDetailNative detail = default;
            int code;
            fixed (float* vertices_p = Helpers.NonEmpty(vertices))
            fixed (float* clip_p = Helpers.NonEmpty(clip))
            fixed (float* output_p = output)
            fixed (float* a_p = scratchA)
            fixed (float* b_p = scratchB)
            {
                code = Native.PolygonClipConvexF32(vertices_p, n, clip_p, m, output_p, capacity, a_p, capacity, b_p, capacity, &count, &detail);
            }

            if (Helpers.Grow(code, in detail, count, ref capacity))
            {
                continue;
            }

            ArchGeomException.ThrowIfFailed(code, in detail);
            return output.AsSpan(0, checked((int)count * 2)).ToArray();
        }
    }

    /// <summary>Signed grid volume; heights are row-major with the given columns per row.</summary>
    public static float GridVolume(ReadOnlySpan<float> heights, int columns, float dx, float dy, float datum)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(columns);
        float result = 0;
        ErrorDetailNative detail = default;
        int code;
        fixed (float* heights_p = Helpers.NonEmpty(heights))
        {
            code = Native.GridVolumeF32(heights_p, (nuint)heights.Length, (nuint)columns, dx, dy, datum, &result, &detail);
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Signed triangular prism volume; vertices hold three x,y pairs and heights hold three numbers.</summary>
    public static float TruncatedPrismVolume(ReadOnlySpan<float> vertices, ReadOnlySpan<float> heights)
    {
        if (vertices.Length != 6 || heights.Length != 3)
        {
            throw new ArgumentException("a prism needs 6 vertex numbers and 3 heights");
        }

        float result = 0;
        ErrorDetailNative detail = default;
        int code;
        fixed (float* vertices_p = vertices)
        fixed (float* heights_p = heights)
        {
            code = Native.TruncatedPrismVolumeF32(vertices_p, heights_p, &result, &detail);
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Rafter groups of a hip roof over a rectangle: common, hip and jack rafters.</summary>
    public static RafterGroupF32[] HipRoofFraming(float length, float width, float pitch, float spacing)
    {
        var groups = new RafterGroupF32[1024];
        nuint written = 0;
        ErrorDetailNative detail = default;
        int code;
        fixed (RafterGroupF32* groups_p = groups)
        {
            code = Native.HipRoofFramingF32(length, width, pitch, spacing, groups_p, (nuint)groups.Length, &written, &detail);
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return groups.AsSpan(0, checked((int)written)).ToArray();
    }

    /// <summary>Shaded areas of a window grid, row by row from the top, and their sum.</summary>
    public static WindowGridShadeResultF32 WindowGridShade(FiniteOverhangF32 overhang, float finProjection, WindowGridF32 grid, float verticalAngle, float horizontalAngle)
    {
        ulong count = (ulong)grid.Columns * grid.Rows;
        if (count >= 16777216UL)
        {
            throw new ArgumentException("grid is too large", nameof(grid));
        }

        var cells = new float[Math.Max((int)count, 1)];
        float total = 0;
        ErrorDetailNative detail = default;
        int code;
        fixed (float* cells_p = cells)
        {
            code = Native.WindowGridShadeF32(&overhang, finProjection, &grid, verticalAngle, horizontalAngle, cells_p, (nuint)count, &total, &detail);
        }

        ArchGeomException.ThrowIfFailed(code, in detail);
        return new WindowGridShadeResultF32(cells.AsSpan(0, (int)count).ToArray(), total);
    }

}