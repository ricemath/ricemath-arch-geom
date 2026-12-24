package com.ricemath.archgeom;

import java.util.ArrayList;
import java.util.List;
import java.util.ResourceBundle;

/** Checks Measured and PropagationResult. */
public final class UncertainTest {
    private UncertainTest() {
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

    private static void badStdDev(double s) {
        try {
            new Measured(1.0, s);
            Check.that(false, "std dev " + s + " must throw");
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.INVALID_STD_DEV, "kind " + e.kind());
            Check.that(e.field().equals("std_dev"), "field " + e.field());
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Measured m = new Measured(2.5, 0.0);
        Check.that(m.value() == 2.5 && m.stdDev() == 0.0, "zero std dev");
        Check.that(new Measured(2.5, 0.1).stdDev() == 0.1, "std dev kept");
        Measured x = Measured.exact(-3.0);
        Check.that(x.value() == -3.0 && x.stdDev() == 0.0, "exact");
        badStdDev(-1.0);
        badStdDev(Double.POSITIVE_INFINITY);
        badStdDev(Double.NaN);

        Capture quiet = new Capture();
        PropagationResult ok = PropagationResult.available(1.0, 0.5, new double[] {2.0, 3.0}, List.of(), quiet);
        Check.that(ok.isAvailable(), "available");
        Check.that(ok.value() == 1.0 && ok.stdDev() == 0.5, "fields");
        Check.that(ok.gradient().length == 2 && ok.gradient()[1] == 3.0, "gradient");
        Check.that(ok.warnings().isEmpty() && quiet.warnings.isEmpty(), "quiet result");

        PropagationResult gone = PropagationResult.unavailable("no gradient here", List.of(), quiet);
        Check.that(!gone.isAvailable(), "unavailable");
        try {
            gone.value();
            Check.that(false, "unavailable access must throw");
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.OUTPUT_UNAVAILABLE, "kind " + e.kind());
            Check.that(e.reason().equals("no gradient here"), "reason " + e.reason());
            Check.that(e.getMessage().contains("no gradient here"), "message");
        }

        Capture log = new Capture();
        PropagationResult w = PropagationResult.available(1.0, 0.5, new double[] {1.0},
                List.of(new PropagationWarning("near_limit", "pitch")), log);
        Check.that(w.warnings().size() == 1 && w.warnings().get(0).input().equals("pitch"), "warnings");
        Check.that(w.toString().contains("near_limit") && w.toString().contains("pitch"), "toString");
        Check.that(log.warnings.size() == 1, "one warning event, got " + log.warnings.size());
        Check.finish("UncertainTest");
    }
}
