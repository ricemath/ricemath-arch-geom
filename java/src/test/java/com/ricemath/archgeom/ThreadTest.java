package com.ricemath.archgeom;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Calls the library from 4 threads at once and compares with the one-thread results. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the thread check.
     *
     * @param args not used
     * @throws InterruptedException when a join is interrupted
     */
    public static void main(String[] args) throws InterruptedException {
        double[] square = {0, 0, 2, 0, 2, 2, 0, 2};
        double wantRafter = ArchGeom.rafterLength(4.0, 0.75);
        double wantArea = ArchGeom.polygonProps(square).area();
        AtomicInteger bad = new AtomicInteger();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread thread = new Thread(() -> {
                for (int i = 0; i < 500; i++) {
                    if (ArchGeom.rafterLength(4.0, 0.75) != wantRafter
                            || ArchGeom.polygonProps(square).area() != wantArea) {
                        bad.incrementAndGet();
                    }
                    try {
                        ArchGeom.rafterLength(4.0, -1.0);
                        bad.incrementAndGet();
                    } catch (ArchGeomException e) {
                        if (e.kind() != ErrorKind.INVALID_INPUT) {
                            bad.incrementAndGet();
                        }
                    }
                }
            });
            thread.setUncaughtExceptionHandler((worker, failure) -> bad.incrementAndGet());
            threads.add(thread);
            thread.start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        Check.that(bad.get() == 0, bad.get() + " wrong results from 4 threads");
        Check.near(wantArea, 4.0, 1e-12, "square area");
        Check.finish("ThreadTest");
    }
}
