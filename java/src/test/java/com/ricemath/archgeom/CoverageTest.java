package com.ricemath.archgeom;

import java.io.IOException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has no Java method and no reason in java/README.md. */
public final class CoverageTest {
    private static final Set<String> NO_METHOD = Set.of("rm_archgeom_error_kind", "rm_archgeom_error_kind_name",
            "rm_archgeom_stair_design", "rm_archgeom_stair_design_f32",
            "rm_archgeom_roof_areas", "rm_archgeom_roof_areas_f32");

    private CoverageTest() {
    }

    private static String camel(String snake) {
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return out.toString();
    }

    private static boolean has(Method m, boolean f32) {
        for (Class<?> p : m.getParameterTypes()) {
            Class<?> t = p;
            while (t.isArray()) {
                t = t.getComponentType();
            }
            if (t == (f32 ? float.class : double.class)) {
                return true;
            }
        }
        return false;
    }

    /**
     * Runs the coverage check.
     *
     * @param args not used
     * @throws IOException when the header or the page cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_archgeom.h"));
        String page = Files.readString(Path.of("java/README.md"));
        Matcher m = Pattern.compile("(?m)^(?:int32_t|const char \\*)\\s*(rm_archgeom_\\w+)\\(").matcher(header);
        List<String> names = new ArrayList<>();
        while (m.find()) {
            names.add(m.group(1));
        }
        Check.that(names.size() >= 60, "the header has " + names.size() + " functions");
        for (String name : names) {
            // The number forms of this language come with their own task.
            if ((name.endsWith("_ratio") || name.endsWith("_i64"))
                    && names.contains(name.substring(0, name.lastIndexOf('_')))) {
                continue;
            }
            if (NO_METHOD.contains(name)) {
                Check.that(page.contains(name), name + " has no reason in java/README.md");
                continue;
            }
            boolean f32 = name.endsWith("_f32");
            String base = name.substring("rm_archgeom_".length(), name.length() - (f32 ? 4 : 0));
            boolean version = base.equals("version");
            String method = version ? "libraryVersion" : camel(base);
            boolean found = false;
            for (Method candidate : ArchGeom.class.getMethods()) {
                if (candidate.getName().equals(method) && Modifier.isStatic(candidate.getModifiers())
                        && (version || has(candidate, f32))) {
                    found = true;
                }
            }
            Check.that(found, name + " has no Java method " + method);
        }
        Check.finish("CoverageTest");
    }
}
