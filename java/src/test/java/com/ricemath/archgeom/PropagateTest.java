package com.ricemath.archgeom;

import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.ResourceBundle;

/** Checks the uncertain overloads and the Propagate methods against the C library. */
public final class PropagateTest {
    private PropagateTest() {
    }

    private static final class Capture implements System.Logger {
        private final List<String> warnings = new ArrayList<>();

        @Override
        public String getName() {
            return "capture";
        }

        @Override
        public boolean isLoggable(Level level) {
            return true;
        }

        @Override
        public void log(Level level, ResourceBundle bundle, String msg, Throwable thrown) {
            if (level == Level.WARNING) {
                warnings.add(msg);
            }
        }

        @Override
        public void log(Level level, ResourceBundle bundle, String format, Object... params) {
            if (level == Level.WARNING) {
                warnings.add(format);
            }
        }
    }

    // One valid sample for each in-scope function; the sample proves the Propagate call reaches C.
    private static final Map<String, double[]> SAMPLES = Map.ofEntries(
            Map.entry("pitchAngle", new double[] {1, 2}),
            Map.entry("pitchFromAngle", new double[] {0.5}),
            Map.entry("slopeFactor", new double[] {0.5}),
            Map.entry("rafterLength", new double[] {12, 0.75}),
            Map.entry("hipValley", new double[] {5, 0.5, 0.75}),
            Map.entry("hipValleyAtCorner", new double[] {5, 0.5, 0.75, 1.5}),
            Map.entry("roofSurfaceArea", new double[] {100, 0.5}),
            Map.entry("gableEndArea", new double[] {20, 0.5}),
            Map.entry("prismoidalVolume", new double[] {10, 12, 14, 5}),
            Map.entry("averageEndAreaVolume", new double[] {10, 14, 5}),
            Map.entry("frustumVolume", new double[] {10, 14, 5}),
            Map.entry("coneFrustumVolume", new double[] {1, 2, 3}),
            Map.entry("sphericalCapVolume", new double[] {2, 1}),
            Map.entry("arcFromChordRise", new double[] {4, 1}),
            Map.entry("arcFromRadiusAngle", new double[] {3, 1}),
            Map.entry("stairLayout", new double[] {2.7, 0.19, 0.25}),
            Map.entry("spiralStairLayout", new double[] {2.7, 0.19, 3.0, 0.6}),
            Map.entry("rampLayout", new double[] {0.9, 0.0833, 0.76, 1.5}),
            Map.entry("curvedRampSlopes", new double[] {0.9, 1.5, 3.0, 1.0}),
            Map.entry("resultantSlope", new double[] {0.05, 0.02}),
            Map.entry("shadowAngles", new double[] {0.5, 0.3, 0.1}),
            Map.entry("overhangShade", new double[] {0.5, 0.1, 1.2, 0.6}),
            Map.entry("overhangProjection", new double[] {0.1, 1.2, 0.6, 0.5}),
            Map.entry("finShade", new double[] {0.3, 0.1, 0.5, 0.3}),
            Map.entry("finiteOverhangShade", new double[] {0.5, 0.1, 0.2, 0.2, 1.0, 1.2, 0.6, 0.2}),
            Map.entry("overhangFinsShade", new double[] {0.5, 0.1, 0.2, 0.2, 0.3, 1.0, 1.2, 0.6, 0.2}),
            Map.entry("rafterCuts", new double[] {0.5, 0.75}),
            Map.entry("winderTread", new double[] {0.5, 0.05, 1.0, 0.5}),
            Map.entry("flightClearHeight", new double[] {2.7, 3.6, 1.0, 2.0}),
            Map.entry("winderClearHeight", new double[] {1.5, 0.3, 0.5, 2.0}),
            Map.entry("headroomOpeningStart", new double[] {2.7, 3.6, 2.0, 1.9}),
            Map.entry("stairLandings", new double[] {3.0, 0.19, 1.5, 0.25, 0.9}));

    private static PropagationOutputs run(String base, double[] x, double[] u, double[][] r) throws Exception {
        Method m = ArchGeom.class.getMethod(base + "Propagate", double[].class, double[].class, double[][].class);
        try {
            return (PropagationOutputs) m.invoke(null, x, u, r);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException re) {
                throw re;
            }
            throw e;
        }
    }

    private static void coverage() throws Exception {
        int count = 0;
        for (Method m : ArchGeom.class.getMethods()) {
            String name = m.getName();
            if (!Modifier.isStatic(m.getModifiers()) || !name.endsWith("Propagate")) {
                continue;
            }
            count++;
            String base = name.substring(0, name.length() - "Propagate".length());
            double[] x = SAMPLES.get(base);
            Check.that(x != null, "no sample for " + base);
            if (x == null) {
                continue;
            }
            double[] u = new double[x.length];
            for (int i = 0; i < x.length; i++) {
                u[i] = 1e-6 * Math.abs(x[i]);
            }
            PropagationOutputs out = run(base, x, u, null);
            Check.that(out.size() >= 1, base + " outputs");
            boolean overload = false;
            for (Method o : ArchGeom.class.getMethods()) {
                if (o.getName().equals(base) && o.getParameterCount() > 0
                        && (o.getParameterTypes()[0] == Measured.class
                        || o.getParameterTypes()[0] == ArchGeom.MeasuredFiniteOverhang.class)) {
                    overload = true;
                }
            }
            Check.that(overload, base + " has a Measured overload");
        }
        Check.that(count == 32 && count == SAMPLES.size(), "propagate method count " + count);
    }

    private static void reference() throws IOException {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            String[] f = line.split("\t");
            double[] x = list(f[1]);
            double[] u = list(f[2]);
            double want = Double.parseDouble(f[3]);
            double wantSd = Double.parseDouble(f[4]);
            double[] wantGrad = list(f[5]);
            Measured[] m = new Measured[x.length];
            for (int i = 0; i < x.length; i++) {
                m[i] = new Measured(x[i], u[i]);
            }
            PropagationResult p = switch (f[0]) {
                case "pitch_angle" -> ArchGeom.pitchAngle(m[0], m[1]);
                case "slope_factor" -> ArchGeom.slopeFactor(m[0]);
                case "rafter_length" -> ArchGeom.rafterLength(m[0], m[1]);
                case "prismoidal_volume" -> ArchGeom.prismoidalVolume(m[0], m[1], m[2], m[3]);
                case "average_end_area_volume" -> ArchGeom.averageEndAreaVolume(m[0], m[1], m[2]);
                case "frustum_volume" -> ArchGeom.frustumVolume(m[0], m[1], m[2]);
                case "cone_frustum_volume" -> ArchGeom.coneFrustumVolume(m[0], m[1], m[2]);
                case "spherical_cap_volume" -> ArchGeom.sphericalCapVolume(m[0], m[1]);
                default -> null;
            };
            Check.that(p != null, "unknown row " + f[0]);
            if (p == null) {
                continue;
            }
            rows++;
            Check.that(Double.doubleToLongBits(p.value()) == Double.doubleToLongBits(want)
                    || Math.abs(p.value() - want) <= 1e-9 * Math.abs(want), f[0] + " value");
            Check.near(p.stdDev(), wantSd, 1e-9 * Math.abs(wantSd), f[0] + " std dev");
            for (int i = 0; i < wantGrad.length; i++) {
                Check.near(p.gradient()[i], wantGrad[i], 1e-9 * Math.max(Math.abs(wantGrad[i]), 1e-12),
                        f[0] + " gradient " + i);
            }
        }
        Check.that(rows >= 8, "reference rows " + rows);
        Measured rise = new Measured(1.0, 0.01);
        Measured run = new Measured(2.0, 0.02);
        Check.that(Double.doubleToLongBits(ArchGeom.pitchAngle(rise, run).value())
                == Double.doubleToLongBits(ArchGeom.pitchAngle(1.0, 2.0)), "nominal has the plain bits");
    }

    private static double[] list(String text) {
        String[] parts = text.split(",");
        double[] v = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            v[i] = Double.parseDouble(parts[i]);
        }
        return v;
    }

    private static void correlation() {
        double[] x = {1.0, 2.0};
        double[] u = {0.1, 0.2};
        for (double rho : new double[] {0.0, 0.5, -0.8, 1.0}) {
            PropagationResult p = ArchGeom.pitchAnglePropagate(x, u, new double[][] {{1, rho}, {rho, 1}}).get(0);
            double[] g = p.gradient();
            double variance = g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1]
                    + 2.0 * g[0] * g[1] * u[0] * u[1] * rho;
            Check.near(p.stdDev(), Math.sqrt(variance), 1e-12, "correlated std dev rho " + rho);
        }
        PropagationResult none = ArchGeom.pitchAnglePropagate(x, u, null).get(0);
        PropagationResult identity = ArchGeom.pitchAnglePropagate(x, u, new double[][] {{1, 0}, {0, 1}}).get(0);
        Check.that(none.stdDev() == identity.stdDev(), "null correlation is the identity");
        PropagationResult mixed = ArchGeom.pitchAngle(new Measured(1.0, 0.1), Measured.exact(2.0));
        Check.near(mixed.stdDev(), Math.abs(mixed.gradient()[0]) * 0.1, 1e-15, "mixed exact");
        PropagationResult exact = ArchGeom.pitchAngle(Measured.exact(1.0), Measured.exact(2.0));
        Check.that(exact.stdDev() == 0.0, "all exact has zero std dev");
        try {
            ArchGeom.pitchAnglePropagate(x, u, new double[][] {{1, 2}, {2, 1}});
            Check.that(false, "a correlation out of range must throw");
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.INVALID_CORRELATION, "kind " + e.kind());
        }
        try {
            ArchGeom.pitchAnglePropagate(x, new double[] {-1.0, 0.1}, null);
            Check.that(false, "a negative std dev must throw");
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.INVALID_STD_DEV, "kind " + e.kind());
        }
        try {
            ArchGeom.pitchAnglePropagate(x, u, new double[][] {{1.0}});
            Check.that(false, "a bad matrix shape must throw");
        } catch (IllegalArgumentException e) {
            Check.that(e.getMessage().contains("rows"), "shape message");
        }
    }

    private static void ranges() {
        try {
            ArchGeom.pitchAngle(new Measured(1.0, 0.1), new Measured(0.0, 0.1));
            Check.that(false, "run 0 must throw");
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            Check.that(e.field().equals("run") && !e.reason().isEmpty(), "field " + e.field());
        }
        Capture log = new Capture();
        System.Logger saved = Uncertain.logger;
        Uncertain.logger = log;
        try {
            PropagationResult near = ArchGeom.pitchAngle(new Measured(1.0, 0.1), new Measured(0.05, 0.1));
            Check.that(near.isAvailable() && near.stdDev() > 0.0, "near-limit result is full");
            Check.that(near.warnings().size() == 1 && near.warnings().get(0).kind().equals("near_limit")
                    && near.warnings().get(0).input().equals("run"), "warnings " + near.warnings());
            Check.that(near.toString().contains("near_limit"), "toString shows the warning");
            Check.that(log.warnings.size() == 1, "one WARNING, got " + log.warnings.size());
            ArchGeom.pitchAngle(new Measured(1.0, 0.001), new Measured(2.0, 0.001));
            Check.that(log.warnings.size() == 1, "a far result logs nothing");
            PropagationOutputs fins = ArchGeom.hipValley(new Measured(5.0, 0.5), new Measured(0.5, 0.01),
                    new Measured(0.75, 0.01));
            Check.that(fins.size() == 5 && fins.get("dihedral").isAvailable(), "multi outputs");
        } finally {
            Uncertain.logger = saved;
        }
    }

    private static void seams() {
        // The shadow wrap: horizontal angle jumps by 2 pi where azimuth - wall_azimuth passes pi.
        PropagationOutputs wrap = ArchGeom.shadowAngles(new Measured(0.5, 0.01), new Measured(3.12, 0.02),
                Measured.exact(0.0));
        Check.that(!wrap.get("horizontal").isAvailable(), "the wrapped horizontal angle is unavailable");
        Check.that(wrap.get("vertical").isAvailable(), "the vertical angle stays");
        try {
            wrap.get("horizontal").value();
            Check.that(false, "an unavailable value must throw");
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.OUTPUT_UNAVAILABLE && !e.reason().isEmpty(), "unavailable " + e);
        }
        // A stair count jump with every output affected: the call raises the binding exception.
        try {
            ArchGeom.stairLayout(new Measured(1.9, 0.005), Measured.exact(0.19), Measured.exact(0.25));
            Check.that(false, "a jump of every output must throw");
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.OUTPUT_UNAVAILABLE && !e.reason().isEmpty()
                    && !e.field().isEmpty(), "jump error " + e);
        }
        // A corner: the shade fraction reaches its clamp. The result is full and carries near_limit.
        PropagationResult corner = ArchGeom.overhangShade(new Measured(0.3, 0.001), Measured.exact(0.0),
                Measured.exact(1.0), Measured.exact(0.0));
        Check.that(corner.isAvailable(), "corner result is available");
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws Exception when a check cannot run
     */
    public static void main(String[] args) throws Exception {
        coverage();
        reference();
        correlation();
        ranges();
        seams();
        Check.finish("PropagateTest");
    }
}
