package com.ricemath.archgeom;

import java.io.IOException;

/** Checks the platform names and the error for a platform that the jar does not hold. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws IOException if a temporary file fails
     */
    public static void main(String[] args) throws IOException {
        Check.that(Native.platform("Linux", "amd64").equals("linux-x86_64"), "linux amd64");
        Check.that(Native.platform("Linux", "aarch64").equals("linux-aarch64"), "linux aarch64");
        Check.that(Native.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos");
        Check.that(Native.platform("Mac OS X", "x86_64").equals("macos-x86_64"), "macos intel");
        Check.that(Native.platform("Windows 11", "amd64").equals("windows-x86_64"), "windows");
        Check.that(Native.fromJar("plan9-riscv", "none.lib") == null, "an absent platform gives null");
        String message = Native.missingPlatform("plan9-riscv", "none.lib", null).getMessage();
        Check.that(message.contains("plan9-riscv"), "the error names the platform: " + message);
        Check.that(message.contains(Native.PROPERTY), "the error names the property: " + message);
        Check.finish("LoaderTest");
    }
}
