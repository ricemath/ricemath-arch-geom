package com.ricemath.archgeom;

/** A tiny check helper for the plain Java test programs. */
final class Check {
    private static int failures;

    private Check() {
    }

    static synchronized void that(boolean ok, String message) {
        if (!ok) {
            failures++;
            if (failures <= 50) {
                System.err.println("FAIL: " + message);
            }
        }
    }

    static void near(double got, double want, double tolerance, String message) {
        that(Math.abs(got - want) <= tolerance, message + ": got " + got + " want " + want);
    }

    static synchronized void finish(String name) {
        if (failures > 0) {
            System.err.println(name + ": " + failures + " failure(s)");
            System.exit(1);
        }
        System.out.println(name + ": ok");
    }
}
