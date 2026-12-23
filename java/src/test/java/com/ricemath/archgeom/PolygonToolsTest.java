package com.ricemath.archgeom;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Polygon tools agree with the in-place reference rows in both precisions. */
public final class PolygonToolsTest {
    private PolygonToolsTest() { }

    private static double area(double[] points) {
        double sum = 0;
        for (int i = 0; i < points.length; i += 2) {
            int j = (i + 2) % points.length;
            sum += points[i] * points[j + 1] - points[j] * points[i + 1];
        }
        return Math.abs(sum / 2);
    }

    private static float[] narrow(double[] values) {
        float[] out = new float[values.length];
        for (int i = 0; i < values.length; i++) { out[i] = (float) values[i]; }
        return out;
    }

    private static double[] widen(float[] values) {
        double[] out = new double[values.length];
        for (int i = 0; i < values.length; i++) { out[i] = values[i]; }
        return out;
    }

    private static double[] call(String name, double[] v, double[] p, boolean f32) {
        if (name.equals("polygon_triangulate")) {
            long[] triangles = f32 ? ArchGeom.polygonTriangulate(narrow(v)) : ArchGeom.polygonTriangulate(v);
            double sum = 0;
            for (int i = 0; i < triangles.length; i += 3) {
                double[] points = new double[6];
                for (int j = 0; j < 3; j++) {
                    int index = Math.toIntExact(triangles[i + j]);
                    Check.that(index >= 0 && index < v.length / 2, "triangle index");
                    points[j * 2] = v[index * 2];
                    points[j * 2 + 1] = v[index * 2 + 1];
                }
                sum += area(points);
            }
            return new double[] {triangles.length / 3, sum};
        }
        double[] out;
        if (name.equals("polygon_offset")) {
            out = f32 ? widen(ArchGeom.polygonOffset(narrow(v), (float) p[0], (float) p[1]))
                    : ArchGeom.polygonOffset(v, p[0], p[1]);
        } else if (name.equals("polygon_clip_convex")) {
            out = f32 ? widen(ArchGeom.polygonClipConvex(narrow(v), narrow(p))) : ArchGeom.polygonClipConvex(v, p);
        } else {
            double[] a = Arrays.copyOfRange(p, 0, 2), b = Arrays.copyOfRange(p, 2, 4);
            out = f32 ? widen(ArchGeom.polygonClipHalfPlane(narrow(v), narrow(a), narrow(b)))
                    : ArchGeom.polygonClipHalfPlane(v, a, b);
        }
        double[] result = new double[out.length + 1];
        result[0] = out.length / 2;
        System.arraycopy(out, 0, result, 1, out.length);
        return result;
    }

    private static double[] parse(String text) {
        return Arrays.stream(text.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    /**
     * Given reference rows and invalid rings, when Java calls C, then values agree and errors are raised.
     * @param args unused
     * @throws IOException if a reference file cannot be read
     */
    public static void main(String[] args) throws IOException {
        for (String name : new String[] {"polygon_triangulate", "polygon_clip_half_plane", "polygon_clip_convex", "polygon_offset"}) {
            int checked = 0;
            for (String line : Files.readAllLines(Path.of("tests/data/polygon_tools/" + name + ".tsv"))) {
                if (line.startsWith("#") || line.startsWith("function")) { continue; }
                String[] f = line.split("\t"), rings = f[3].split(";");
                double[] v = parse(rings[0]), p = rings.length > 1 ? parse(rings[1]) : new double[0];
                for (boolean f32 : new boolean[] {false, true}) {
                    double[] got = call(name, v, p, f32);
                    int index = Integer.parseInt(f[4]);
                    double oracle = Double.parseDouble(f[6]), scale = Double.parseDouble(f[7]);
                    double bound = Double.parseDouble(f[8]) * (f32 ? Math.ulp(1.0f) : Math.ulp(1.0)) * scale;
                    double value = index < got.length ? got[index] : 0;
                    Check.near(value, oracle, bound, name + ":" + f[2] + ":" + index);
                }
                checked++;
            }
            Check.that(checked > 0, name + " reference rows exercised");
            for (boolean f32 : new boolean[] {false, true}) {
                boolean raised = false;
                try { call(name, new double[] {0, 0, 1, 1, 2, 2}, new double[] {0, 0, 1, 1, 2, 2}, f32); }
                catch (ArchGeomException e) { raised = true; }
                Check.that(raised, name + " rejects collinear input");
            }
        }
        Check.that(Arrays.equals(ArchGeom.polygonTriangulate(new double[] {0,0,4,0,0,3}), new long[] {0,1,2}), "documented triangle");
        Check.that(Arrays.equals(ArchGeom.polygonOffset(new double[] {0,0,4,0,4,4,0,4}, 1.0, 2.0),
                new double[] {-1,-1,5,-1,5,5,-1,5}), "documented offset");
        double[] triangle = {0,0,4,0,0,3};
        Check.that(Arrays.equals(ArchGeom.polygonClipHalfPlane(triangle, new double[] {0,0}, new double[] {4,0}), triangle), "documented half plane");
        Check.that(Arrays.equals(ArchGeom.polygonClipConvex(triangle, triangle), triangle), "documented convex clip");
        double[] many = new double[128];
        for (int i = 0; i < 64; i++) {
            many[2*i] = Math.cos(i * 2 * Math.PI / 64);
            many[2*i+1] = Math.sin(i * 2 * Math.PI / 64);
        }
        double[] bigSquare = {-2,-2,2,-2,2,2,-2,2};
        Check.that(ArchGeom.polygonClipConvex(bigSquare, many).length == 128, "private buffers grow to fit a many-sided clip");
        Check.that(ArchGeom.polygonClipConvex(narrow(bigSquare), narrow(many)).length == 128, "float buffers grow");
        Check.that(ArchGeom.polygonClipHalfPlane(triangle, new double[] {-1,0}, new double[] {-1,1}).length == 0, "empty clip");
        boolean endpointError = false;
        try { ArchGeom.polygonClipHalfPlane(triangle, new double[] {0}, new double[] {0,1}); }
        catch (IllegalArgumentException e) { endpointError = true; }
        Check.that(endpointError, "short endpoint rejected before native access");
        Check.finish("PolygonToolsTest");
    }
}
