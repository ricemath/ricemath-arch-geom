package com.ricemath.archgeom;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.ResourceBundle;

/** Runs the C _propagate calls and builds the results. Package private. */
final class Uncertain {
    private static final int NOTE_NEAR_LIMIT = 1;
    private static final int NOTE_UNAVAILABLE = 2;
    private static final Map<String, String[][]> TABLE = new HashMap<>();
    /** The logger for the one WARNING of a call. Tests may replace it. */
    static volatile System.Logger logger = System.getLogger("com.ricemath.archgeom");

    static {
        TABLE.put("pitch_angle", new String[][] {{"rise", "run"}, {"angle"}});
        TABLE.put("pitch_from_angle", new String[][] {{"angle"}, {"pitch"}});
        TABLE.put("slope_factor", new String[][] {{"pitch"}, {"slope_factor"}});
        TABLE.put("rafter_length", new String[][] {{"run", "pitch"}, {"length"}});
        TABLE.put("hip_valley", new String[][] {{"rise", "pitch_a", "pitch_b"}, {"plan_length", "length", "pitch", "plan_angle", "dihedral"}});
        TABLE.put("hip_valley_at_corner", new String[][] {{"rise", "pitch_a", "pitch_b", "corner"}, {"plan_length", "length", "pitch", "plan_angle", "dihedral"}});
        TABLE.put("roof_surface_area", new String[][] {{"plan_area", "pitch"}, {"area"}});
        TABLE.put("gable_end_area", new String[][] {{"span", "pitch"}, {"area"}});
        TABLE.put("prismoidal_volume", new String[][] {{"a1", "am", "a2", "length"}, {"volume"}});
        TABLE.put("average_end_area_volume", new String[][] {{"a1", "a2", "length"}, {"volume"}});
        TABLE.put("frustum_volume", new String[][] {{"a1", "a2", "height"}, {"volume"}});
        TABLE.put("cone_frustum_volume", new String[][] {{"r1", "r2", "height"}, {"volume"}});
        TABLE.put("spherical_cap_volume", new String[][] {{"radius", "height"}, {"volume"}});
        TABLE.put("arc_from_chord_rise", new String[][] {{"chord", "rise"}, {"radius", "angle", "chord", "rise", "arc_length", "area"}});
        TABLE.put("arc_from_radius_angle", new String[][] {{"radius", "angle"}, {"radius", "angle", "chord", "rise", "arc_length", "area"}});
        TABLE.put("stair_layout", new String[][] {{"total_rise", "max_riser", "tread"}, {"risers", "riser", "treads", "total_run", "angle", "nosing_line", "step_sum"}});
        TABLE.put("spiral_stair_layout", new String[][] {{"total_rise", "max_riser", "turn", "walkline_radius"}, {"risers", "riser", "treads", "tread_angle", "walkline_tread", "walkline_angle", "rise_per_turn"}});
        TABLE.put("ramp_layout", new String[][] {{"total_rise", "max_slope", "max_run_rise", "landing"}, {"runs", "run_rise", "run_length", "slope_length", "total_length", "angle"}});
        TABLE.put("curved_ramp_slopes", new String[][] {{"rise", "turn", "centre_radius", "width"}, {"inner", "centre", "outer", "centre_length"}});
        TABLE.put("resultant_slope", new String[][] {{"running", "cross"}, {"slope"}});
        TABLE.put("shadow_angles", new String[][] {{"altitude", "azimuth", "wall_azimuth"}, {"horizontal", "vertical", "facing"}});
        TABLE.put("overhang_shade", new String[][] {{"projection", "gap", "height", "vertical_angle"}, {"fraction"}});
        TABLE.put("overhang_projection", new String[][] {{"gap", "height", "vertical_angle", "fraction"}, {"projection"}});
        TABLE.put("fin_shade", new String[][] {{"projection", "gap", "width", "horizontal_angle"}, {"fraction"}});
        TABLE.put("finite_overhang_shade", new String[][] {{"projection", "gap", "left", "right", "width", "height", "vertical_angle", "horizontal_angle"}, {"fraction"}});
        TABLE.put("overhang_fins_shade", new String[][] {{"projection", "gap", "left", "right", "fin_projection", "width", "height", "vertical_angle", "horizontal_angle"}, {"fraction"}});
        TABLE.put("rafter_cuts", new String[][] {{"pitch_a", "pitch_b"}, {"backing_a", "backing_b", "side_cut_a", "side_cut_b"}});
        TABLE.put("winder_tread", new String[][] {{"angle", "inner_distance", "stair_width", "walkline_distance"}, {"narrow_width", "walkline_width", "wide_width", "area"}});
        TABLE.put("flight_clear_height", new String[][] {{"total_rise", "total_run", "opening_start", "opening_height"}, {"vertical", "normal"}});
        TABLE.put("winder_clear_height", new String[][] {{"turn", "winder_rise", "opening_angle", "opening_height"}, {"clear_height"}});
        TABLE.put("headroom_opening_start", new String[][] {{"total_rise", "total_run", "opening_height", "min_clear"}, {"opening_start"}});
        TABLE.put("stair_landings", new String[][] {{"total_rise", "max_riser", "max_flight_rise", "tread_depth", "landing_depth"}, {"risers", "flights", "riser", "landing_height", "total_run"}});
    }

    /** A logger that drops everything: the call logs one WARNING itself. */
    private static final class Silent implements System.Logger {
        @Override
        public String getName() {
            return "silent";
        }

        @Override
        public boolean isLoggable(Level level) {
            return false;
        }

        @Override
        public void log(Level level, ResourceBundle bundle, String msg, Throwable thrown) {
            // nothing: see Uncertain.logger
        }

        @Override
        public void log(Level level, ResourceBundle bundle, String format, Object... params) {
            // nothing: see Uncertain.logger
        }
    }

    private static final System.Logger SILENT = new Silent();

    private Uncertain() {
    }

    /** Runs a function with one output and independent inputs. */
    static PropagationResult single(String name, Measured... inputs) {
        return multi(name, inputs).get(0);
    }

    /** Runs a function with independent inputs. */
    static PropagationOutputs multi(String name, Measured... inputs) {
        double[] values = new double[inputs.length];
        double[] stdDevs = new double[inputs.length];
        for (int i = 0; i < inputs.length; i++) {
            values[i] = inputs[i].value();
            stdDevs[i] = inputs[i].stdDev();
        }
        return propagate(name, values, stdDevs, null);
    }

    /** Runs a function on arrays and a correlation matrix (null for the identity). */
    static PropagationOutputs propagate(String name, double[] values, double[] stdDevs, double[][] correlation) {
        String[][] spec = TABLE.get(name);
        int n = spec[0].length;
        if (values.length != n || stdDevs.length != n) {
            throw new IllegalArgumentException(name + " takes " + n + " inputs");
        }
        double[] flat = null;
        if (correlation != null) {
            if (correlation.length != n) {
                throw new IllegalArgumentException("the correlation matrix must have " + n + " rows");
            }
            flat = new double[n * n];
            for (int i = 0; i < n; i++) {
                if (correlation[i].length != n) {
                    throw new IllegalArgumentException("each correlation row must hold " + n + " numbers");
                }
                System.arraycopy(correlation[i], 0, flat, i * n, n);
            }
        }
        String[] outputs = spec[1];
        Native.Raw raw;
        try {
            raw = Native.propagate(name, values, stdDevs, flat, outputs.length);
        } catch (ArchGeomException e) {
            if (e.kind() == ErrorKind.OUTPUT_UNAVAILABLE && e.field().isEmpty()) {
                throw ArchGeomException.of(ErrorKind.OUTPUT_UNAVAILABLE, outputs[0], e.reason(), Double.NaN);
            }
            throw e;
        }
        return build(spec, raw);
    }

    private static PropagationOutputs build(String[][] spec, Native.Raw raw) {
        String[] inputs = spec[0];
        String[] outputs = spec[1];
        int n = inputs.length;
        List<PropagationResult> results = new ArrayList<>();
        List<PropagationWarning> all = new ArrayList<>();
        String firstReason = "";
        int availableCount = 0;
        boolean firstAvailable = true;
        for (int k = 0; k < outputs.length; k++) {
            int note = raw.note()[k];
            int kind = note & 255;
            int position = (note >> 8) - 1;
            String where = position >= 0 && position < n ? inputs[position] : "";
            List<PropagationWarning> warnings = new ArrayList<>();
            if (kind == NOTE_UNAVAILABLE) {
                String reason = Native.noteText(note).replaceFirst("^unavailable: ", "") + (where.isEmpty() ? "" : " (input " + where + ")");
                if (k == 0) {
                    firstReason = reason;
                    firstAvailable = false;
                }
                results.add(PropagationResult.unavailable(reason, warnings, SILENT));
                continue;
            }
            if (kind == NOTE_NEAR_LIMIT) {
                warnings.add(new PropagationWarning("near_limit", where.isEmpty() ? "seam" : where));
            }
            all.addAll(warnings);
            double[] gradient = new double[n];
            System.arraycopy(raw.gradient(), k * n, gradient, 0, n);
            results.add(PropagationResult.available(raw.value()[k], raw.stdDev()[k], gradient, warnings, SILENT));
            availableCount++;
        }
        if ((!firstAvailable && outputs.length == 1) || availableCount == 0) {
            throw ArchGeomException.of(ErrorKind.OUTPUT_UNAVAILABLE, outputs[0], firstReason, Double.NaN);
        }
        PropagationOutputs result = new PropagationOutputs(List.of(outputs), results);
        if (!all.isEmpty()) {
            logger.log(System.Logger.Level.WARNING, result.toString());
        }
        return result;
    }
}
