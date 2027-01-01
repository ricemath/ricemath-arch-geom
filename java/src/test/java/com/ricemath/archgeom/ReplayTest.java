package com.ricemath.archgeom;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/** Replays the shared case files of the repository against the Java methods. */
public final class ReplayTest {
    private static final Map<String, Integer> ROWS = new HashMap<>();

    private ReplayTest() {
    }

    private static double num(String text) {
        String lower = text.toLowerCase(Locale.ROOT);
        return switch (lower) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(lower);
        };
    }

    private static double[] d(double... values) {
        return values;
    }

    private static float f(double[] a, int i) {
        return (float) a[i];
    }

    private static float[] floats(double[] a) {
        float[] out = new float[a.length];
        for (int i = 0; i < a.length; i++) {
            out[i] = (float) a[i];
        }
        return out;
    }

    // Match the shared Rust replay: a last unpaired coordinate is not a vertex.
    private static double[] vertices(double[] a, int from) {
        double[] out = new double[(a.length - from) / 2 * 2];
        System.arraycopy(a, from, out, 0, out.length);
        return out;
    }

    private static ArchGeom.StairLimits limits(double[] a) {
        return new ArchGeom.StairLimits(a[2], a[3], a[4], a[5], a[6], a[7]);
    }

    private static double[] framing(ArchGeom.FramingList list) {
        double[] flat = list.toArray();
        double[] values = new double[flat.length+1];
        values[0] = list.groups().size();
        System.arraycopy(flat,0,values,1,flat.length);
        return values;
    }

    private static double[] run(String name, double[] a, boolean f32) {
        switch (name) {
            case "roof_areas":
                return f32 ? ArchGeom.roofAreas((int) a[0], f(a, 1), f(a, 2), f(a, 3), f(a, 4)).toArray()
                        : ArchGeom.roofAreas((int) a[0], a[1], a[2], a[3], a[4]).toArray();
            case "stair_design":
                ArchGeom.StairLimits lim = new ArchGeom.StairLimits(a[3], a[4], a[5], a[6], a[7], a[8]);
                ArchGeom.StairDesign result = f32
                        ? ArchGeom.stairDesign(f(a, 0), f(a, 1), f(a, 2), lim, f(a, 9), f(a, 10))
                        : ArchGeom.stairDesign(a[0], a[1], a[2], lim, a[9], a[10]);
                Check.that(result.allOk() == result.check().allOk(), "combined stair check");
                Check.that(result.openingStart().isPresent() == (result.layout().treads() > 0),
                        "opening presence");
                return result.toArray();
            case "pitch_angle":
                return f32 ? d(ArchGeom.pitchAngle(f(a, 0), f(a, 1))) : d(ArchGeom.pitchAngle(a[0], a[1]));
            case "pitch_from_angle":
                return f32 ? d(ArchGeom.pitchFromAngle(f(a, 0))) : d(ArchGeom.pitchFromAngle(a[0]));
            case "slope_factor":
                return f32 ? d(ArchGeom.slopeFactor(f(a, 0))) : d(ArchGeom.slopeFactor(a[0]));
            case "rafter_length":
                return f32 ? d(ArchGeom.rafterLength(f(a, 0), f(a, 1))) : d(ArchGeom.rafterLength(a[0], a[1]));
            case "hip_valley":
                return f32 ? ArchGeom.hipValley(f(a, 0), f(a, 1), f(a, 2)).toArray()
                        : ArchGeom.hipValley(a[0], a[1], a[2]).toArray();
            case "roof_surface_area":
                return f32 ? d(ArchGeom.roofSurfaceArea(f(a, 0), f(a, 1))) : d(ArchGeom.roofSurfaceArea(a[0], a[1]));
            case "gable_end_area":
                return f32 ? d(ArchGeom.gableEndArea(f(a, 0), f(a, 1))) : d(ArchGeom.gableEndArea(a[0], a[1]));
            case "prismoidal_volume":
                return f32 ? d(ArchGeom.prismoidalVolume(f(a, 0), f(a, 1), f(a, 2), f(a, 3)))
                        : d(ArchGeom.prismoidalVolume(a[0], a[1], a[2], a[3]));
            case "average_end_area_volume":
                return f32 ? d(ArchGeom.averageEndAreaVolume(f(a, 0), f(a, 1), f(a, 2)))
                        : d(ArchGeom.averageEndAreaVolume(a[0], a[1], a[2]));
            case "frustum_volume":
                return f32 ? d(ArchGeom.frustumVolume(f(a, 0), f(a, 1), f(a, 2)))
                        : d(ArchGeom.frustumVolume(a[0], a[1], a[2]));
            case "cone_frustum_volume":
                return f32 ? d(ArchGeom.coneFrustumVolume(f(a, 0), f(a, 1), f(a, 2)))
                        : d(ArchGeom.coneFrustumVolume(a[0], a[1], a[2]));
            case "spherical_cap_volume":
                return f32 ? d(ArchGeom.sphericalCapVolume(f(a, 0), f(a, 1)))
                        : d(ArchGeom.sphericalCapVolume(a[0], a[1]));
            case "arc_from_chord_rise":
                return f32 ? ArchGeom.arcFromChordRise(f(a, 0), f(a, 1)).toArray()
                        : ArchGeom.arcFromChordRise(a[0], a[1]).toArray();
            case "arc_from_radius_angle":
                return f32 ? ArchGeom.arcFromRadiusAngle(f(a, 0), f(a, 1)).toArray()
                        : ArchGeom.arcFromRadiusAngle(a[0], a[1]).toArray();
            case "stair_layout":
                return f32 ? ArchGeom.stairLayout(f(a, 0), f(a, 1), f(a, 2)).toArray()
                        : ArchGeom.stairLayout(a[0], a[1], a[2]).toArray();
            case "stair_check":
                return f32 ? ArchGeom.stairCheck(f(a, 0), f(a, 1), limits(a)).toArray()
                        : ArchGeom.stairCheck(a[0], a[1], limits(a)).toArray();
            case "ramp_layout":
                return f32 ? ArchGeom.rampLayout(f(a, 0), f(a, 1), f(a, 2), f(a, 3)).toArray()
                        : ArchGeom.rampLayout(a[0], a[1], a[2], a[3]).toArray();
            case "ramp_check":
                return f32 ? ArchGeom.rampCheck(f(a, 0), f(a, 1), f(a, 2), f(a, 3)).toArray()
                        : ArchGeom.rampCheck(a[0], a[1], a[2], a[3]).toArray();
            case "polygon_props":
                return f32 ? ArchGeom.polygonProps(floats(vertices(a, 0))).toArray()
                        : ArchGeom.polygonProps(vertices(a, 0)).toArray();
            case "polygon_volume_under_plane":
                return f32 ? d(ArchGeom.polygonVolumeUnderPlane(floats(vertices(a, 3)), f(a, 0), f(a, 1), f(a, 2)))
                        : d(ArchGeom.polygonVolumeUnderPlane(vertices(a, 3), a[0], a[1], a[2]));
            case "shadow_angles":
                return f32 ? ArchGeom.shadowAngles(f(a, 0), f(a, 1), f(a, 2)).toArray()
                        : ArchGeom.shadowAngles(a[0], a[1], a[2]).toArray();
            case "overhang_shade":
                return f32 ? d(ArchGeom.overhangShade(f(a, 0), f(a, 1), f(a, 2), f(a, 3)))
                        : d(ArchGeom.overhangShade(a[0], a[1], a[2], a[3]));
            case "overhang_projection":
                return f32 ? d(ArchGeom.overhangProjection(f(a, 0), f(a, 1), f(a, 2), f(a, 3)))
                        : d(ArchGeom.overhangProjection(a[0], a[1], a[2], a[3]));
            case "fin_shade":
                return f32 ? d(ArchGeom.finShade(f(a, 0), f(a, 1), f(a, 2), f(a, 3)))
                        : d(ArchGeom.finShade(a[0], a[1], a[2], a[3]));
            case "winder_tread":
                return f32 ? ArchGeom.winderTread(f(a, 0), f(a, 1), f(a, 2), f(a, 3)).toArray() : ArchGeom.winderTread(a[0], a[1], a[2], a[3]).toArray();
            case "flight_clear_height":
                return f32 ? ArchGeom.flightClearHeight(f(a, 0), f(a, 1), f(a, 2), f(a, 3)).toArray() : ArchGeom.flightClearHeight(a[0], a[1], a[2], a[3]).toArray();
            case "winder_clear_height":
                return f32 ? d(ArchGeom.winderClearHeight(f(a, 0), f(a, 1), f(a, 2), f(a, 3))) : d(ArchGeom.winderClearHeight(a[0], a[1], a[2], a[3]));
            case "headroom_opening_start":
                return f32 ? d(ArchGeom.headroomOpeningStart(f(a, 0), f(a, 1), f(a, 2), f(a, 3))) : d(ArchGeom.headroomOpeningStart(a[0], a[1], a[2], a[3]));
            case "stair_landings":
                return f32 ? ArchGeom.stairLandings(f(a, 0), f(a, 1), f(a, 2), f(a, 3), f(a, 4)).toArray() : ArchGeom.stairLandings(a[0], a[1], a[2], a[3], a[4]).toArray();
            case "rafter_cuts":
                return f32 ? ArchGeom.rafterCuts(f(a, 0), f(a, 1)).toArray() : ArchGeom.rafterCuts(a[0], a[1]).toArray();
            case "hip_roof_framing":
                return f32 ? framing(ArchGeom.hipRoofFraming(f(a,0),f(a,1),f(a,2),f(a,3)))
                    : framing(ArchGeom.hipRoofFraming(a[0],a[1],a[2],a[3]));
            case "overhang_fins_shade":
                ArchGeom.FiniteOverhang plate = new ArchGeom.FiniteOverhang(a[0],a[1],a[2],a[3]);
                return f32 ? d(ArchGeom.overhangFinsShade(plate,f(a,4),f(a,5),f(a,6),f(a,11),f(a,12)) * f(a,5) * f(a,6))
                    : d(ArchGeom.overhangFinsShade(plate,a[4],a[5],a[6],a[11],a[12]) * a[5] * a[6]);
            case "window_grid_shade":
                ArchGeom.FiniteOverhang overhang = new ArchGeom.FiniteOverhang(a[0],a[1],a[2],a[3]);
                ArchGeom.WindowGrid grid = new ArchGeom.WindowGrid(a[5],a[6],a[7],a[8],(int)a[9],(int)a[10]);
                return f32 ? ArchGeom.windowGridShade(overhang,f(a,4),grid,f(a,11),f(a,12)).toArray()
                    : ArchGeom.windowGridShade(overhang,a[4],grid,a[11],a[12]).toArray();
            default:
                throw new IllegalArgumentException("no Java call for " + name);
        }
    }

    private static void replay(Path file, boolean f32) throws IOException {
        List<String> lines = Files.readAllLines(file);
        boolean header = true;
        double eps = f32 ? Math.ulp(1.0f) : Math.ulp(1.0);
        for (String line : lines) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            if (header) {
                Check.that(line.equals("function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"),
                        "columns of " + file);
                header = false;
                continue;
            }
            String[] c = line.split("\t");
            if (!c[1].equals("-")) {
                continue;
            }
            String[] words = c[3].split(",");
            double[] args = new double[words.length];
            for (int i = 0; i < words.length; i++) {
                args[i] = num(words[i]);
            }
            if (c[0].equals("overhang_fins_shade")) {
                c[5] = c[5].replace("window_width", "width").replace("window_height", "height");
            }
            String at = (f32 ? "f32 " : "f64 ") + c[0] + " " + c[2];
            ROWS.merge(c[0] + (f32 ? "/f32" : "/f64"), 1, Integer::sum);
            try {
                double[] values = run(c[0], args, f32);
                if (!c[5].equals("-")) {
                    Check.that(false, at + ": want " + c[5] + " got a result");
                    continue;
                }
                double y = values[Integer.parseInt(c[4])];
                double o = num(c[6]);
                double bound = num(c[8]) * eps * num(c[7]);
                Check.that(Math.abs(y - o) <= bound, at + ": got " + y + " oracle " + o + " bound " + bound);
                if (!c[9].equals("-")) {
                    double x = num(c[9]);
                    Check.that(Math.abs(y - x) <= bound + Math.abs(x - o), at + ": route x got " + y + " x " + x);
                }
            } catch (ArchGeomException e) {
                if (c[5].startsWith("InvalidInput:")) {
                    Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals(c[5].substring(13)),
                            at + ": want " + c[5] + " got " + e.getMessage());
                } else {
                    Check.that(c[5].equals("NotFinite") && e.kind() == ErrorKind.NOT_FINITE,
                            at + ": want " + c[5] + " got " + e.getMessage());
                }
            }
        }
    }

    /**
     * Runs the replay.
     *
     * @param args an optional folder of the case files, by default tests/fixtures
     * @throws IOException when a case file cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path folder = Path.of(args.length > 0 ? args[0] : "tests/fixtures");
        replay(Path.of("tests/data/whole_task.tsv"), false);
        replay(Path.of("tests/data/whole_task.tsv"), true);
        ArchGeom.StairLimits limits = new ArchGeom.StairLimits(0, 1, 0, 1, 0, 3);
        Check.that(ArchGeom.stairDesign(1.0, 1.0, 1.0, limits, 2.0, 1.0)
                .openingStart().isEmpty(), "one riser has no opening");
        replay(folder.resolve("cases.tsv"), false);
        replay(folder.resolve("cases_f32.tsv"), true);
        for (String file : List.of("stair_winder", "stair_headroom", "rust/rafter_cuts", "rust/framing", "rust/shade_window")) {
            replay(Path.of("tests/data/"+file+".tsv"),false);
            replay(Path.of("tests/data/"+file+"_f32.tsv"),true);
        }
        for (String name : List.of("pitch_angle", "stair_check", "polygon_props", "shadow_angles", "hip_valley",
                "arc_from_chord_rise", "fin_shade")) {
            Check.that(ROWS.getOrDefault(name + "/f64", 0) > 0, "no f64 rows of " + name);
            Check.that(ROWS.getOrDefault(name + "/f32", 0) > 0, "no f32 rows of " + name);
        }
        Check.finish("ReplayTest");
    }
}
