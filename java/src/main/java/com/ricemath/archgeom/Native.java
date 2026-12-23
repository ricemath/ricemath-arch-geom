package com.ricemath.archgeom;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Arrays;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** Loads the C library and makes the calls. Package private. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.arch-geom.lib";
    static final String ENVIRONMENT = "RICEMATH_ARCH_GEOM_LIB";
    private static final String LIBRARY = "ricemath_arch_geom_capi";
    private static final long DETAIL_SIZE = 208L;
    private static final int FIELD_OFFSET = 48;
    private static final int FIELD_SIZE = 32;
    private static final int REASON_OFFSET = 80;
    private static final int REASON_SIZE = 128;
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static volatile SymbolLookup lookup;

    private Native() {
    }

    private static SymbolLookup lookup() {
        SymbolLookup found = lookup;
        if (found == null) {
            synchronized (Native.class) {
                found = lookup;
                if (found == null) {
                    found = load();
                    lookup = found;
                }
            }
        }
        return found;
    }

    private static SymbolLookup load() {
        if (ValueLayout.ADDRESS.byteSize() != 8L) {
            throw new UnsupportedOperationException("ricemath archgeom needs a 64-bit Java");
        }
        String file = System.mapLibraryName(LIBRARY);
        String named = System.getProperty(PROPERTY);
        if (named == null || named.isEmpty()) {
            named = System.getenv(ENVIRONMENT);
        }
        if (named != null && !named.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(named), Arena.global());
            } catch (IllegalArgumentException e) {
                throw failure(file, "the file " + named + " did not load", e);
            }
        }
        String platform = platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
        try {
            SymbolLookup packed = fromJar(platform, file);
            if (packed != null) {
                return packed;
            }
        } catch (IOException | IllegalArgumentException e) {
            throw failure(file, "the library in the jar did not load", e);
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            throw missingPlatform(platform, file, e);
        }
    }

    /** Names the platform as os-arch, for example linux-x86_64. Other systems give their raw names. */
    static String platform(String osName, String osArch) {
        String name = osName.toLowerCase(Locale.ROOT);
        String os = name.startsWith("linux") ? "linux"
                : name.startsWith("mac") || name.startsWith("darwin") ? "macos"
                : name.startsWith("windows") ? "windows" : name.trim();
        String arch = osArch.toLowerCase(Locale.ROOT);
        String cpu = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
                : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : arch.trim();
        return os + "-" + cpu;
    }

    /** Copies native/platform/file from the jar to a private temporary folder and loads it. */
    static SymbolLookup fromJar(String platform, String file) throws IOException {
        try (InputStream in = Native.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (in == null) {
                return null;
            }
            Path folder = Files.createTempDirectory("ricemath-arch-geom-");
            Path copy = folder.resolve(file);
            Files.copy(in, copy, StandardCopyOption.REPLACE_EXISTING);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                try {
                    Files.deleteIfExists(copy);
                    Files.deleteIfExists(folder);
                } catch (IOException e) {
                    copy.toFile().deleteOnExit();
                    folder.toFile().deleteOnExit();
                }
            }));
            return SymbolLookup.libraryLookup(copy, Arena.global());
        }
    }

    /** The error for a platform that the jar does not hold. It names the platform and the property. */
    static UnsatisfiedLinkError missingPlatform(String platform, String file, Throwable cause) {
        return failure(file, "this jar holds no library for the platform " + platform
                + " and none is on the system library path", cause);
    }

    private static UnsatisfiedLinkError failure(String file, String why, Throwable cause) {
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file + ": " + why
                + ". Set the system property " + PROPERTY + " or the environment variable "
                + ENVIRONMENT + " to the path of the file " + file + ".");
        error.initCause(cause);
        return error;
    }

    private static MemoryLayout layoutOf(Object value) {
        if (value instanceof Double) {
            return ValueLayout.JAVA_DOUBLE;
        } else if (value instanceof Float) {
            return ValueLayout.JAVA_FLOAT;
        } else if (value instanceof Long) {
            return ValueLayout.JAVA_LONG;
        } else if (value instanceof Integer) {
            return ValueLayout.JAVA_INT;
        } else if (value instanceof MemorySegment) {
            return ValueLayout.ADDRESS;
        }
        throw new IllegalArgumentException("unsupported argument type");
    }

    private static Object invoke(String name, boolean pointerResult, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> {
            MemoryLayout[] layouts = new MemoryLayout[args.length];
            for (int i = 0; i < args.length; i++) {
                layouts[i] = layoutOf(args[i]);
            }
            MemorySegment symbol = lookup().find(key).orElseThrow(
                    () -> failure(System.mapLibraryName(LIBRARY), "the function " + key + " is missing", null));
            FunctionDescriptor descriptor = pointerResult
                    ? FunctionDescriptor.of(ValueLayout.ADDRESS, layouts)
                    : FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts);
            return Linker.nativeLinker().downcallHandle(symbol, descriptor);
        });
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException("call of " + name + " failed", e);
        }
    }

    static String version() {
        MemorySegment text = (MemorySegment) invoke("rm_archgeom_version", true);
        return text(text.reinterpret(256L), 0L, 256);
    }

    static String text(MemorySegment segment, long offset, int max) {
        int length = 0;
        while (length < max && segment.get(ValueLayout.JAVA_BYTE, offset + length) != 0) {
            length++;
        }
        byte[] bytes = new byte[length];
        for (int i = 0; i < length; i++) {
            bytes[i] = segment.get(ValueLayout.JAVA_BYTE, offset + i);
        }
        return new String(bytes, StandardCharsets.UTF_8);
    }

    /** Walks a C struct of the shape letters d (real), u (uint32) and i (int32). */
    private static long walk(String shape, boolean f32, MemorySegment segment, double[] values) {
        long offset = 0L;
        long widest = 4L;
        for (int i = 0; i < shape.length(); i++) {
            char letter = shape.charAt(i);
            long size = letter == 'd' && !f32 ? 8L : 4L;
            offset = (offset + size - 1L) / size * size;
            if (values != null) {
                if (letter == 'd') {
                    values[i] = f32 ? segment.get(ValueLayout.JAVA_FLOAT, offset)
                            : segment.get(ValueLayout.JAVA_DOUBLE, offset);
                } else if (letter == 'u') {
                    values[i] = Integer.toUnsignedLong(segment.get(ValueLayout.JAVA_INT, offset));
                } else {
                    values[i] = segment.get(ValueLayout.JAVA_INT, offset);
                }
            }
            offset += size;
            widest = Math.max(widest, size);
        }
        return (offset + widest - 1L) / widest * widest;
    }

    /** Calls a computing function. The output is read with the shape letters. */
    static double[] call(Arena arena, String name, boolean f32, String shape, Object... in) {
        MemorySegment out = arena.allocate(Math.max(8L, walk(shape, f32, null, null)), 8L);
        MemorySegment detail = arena.allocate(DETAIL_SIZE, 8L);
        Object[] all = Arrays.copyOf(in, in.length + 2);
        all[in.length] = out;
        all[in.length + 1] = detail;
        int code = (Integer) invoke(name, false, all);
        if (code != 0) {
            throw exception(code, detail);
        }
        double[] values = new double[shape.length()];
        walk(shape, f32, out, values);
        return values;
    }

    static MemorySegment grid(Arena arena, ArchGeom.WindowGrid grid, boolean f32) {
        double[] values = {grid.windowWidth(),grid.windowHeight(),grid.spacingX(),grid.spacingY()};
        MemorySegment out = arena.allocate(f32 ? 24L : 40L, 8L);
        for (int i=0; i<4; i++) {
            if (f32) { out.setAtIndex(ValueLayout.JAVA_FLOAT,i,(float)values[i]); }
            else { out.setAtIndex(ValueLayout.JAVA_DOUBLE,i,values[i]); }
        }
        long offset = f32 ? 16L : 32L;
        out.set(ValueLayout.JAVA_INT,offset,grid.columns());
        out.set(ValueLayout.JAVA_INT,offset+4L,grid.rows());
        return out;
    }

    static double[] buffer(Arena arena, String name, boolean f32, boolean framing, long count, Object... in) {
        long size = framing ? (f32 ? 12L : 16L) : (f32 ? 4L : 8L);
        MemorySegment out = arena.allocate(Math.max(8L,size*count),8L);
        MemorySegment extra = arena.allocate(8L,8L);
        MemorySegment detail = arena.allocate(DETAIL_SIZE,8L);
        Object[] all = Arrays.copyOf(in,in.length+4);
        all[in.length]=out; all[in.length+1]=count; all[in.length+2]=extra; all[in.length+3]=detail;
        int code = (Integer)invoke(name,false,all);
        if (code != 0) { throw exception(code,detail); }
        int length = Math.toIntExact(framing ? extra.get(ValueLayout.JAVA_LONG,0L) : count);
        double[] values = new double[framing ? length*3 : length+1];
        if (framing) {
            for (int i=0; i<length; i++) {
                double[] group = new double[3];
                walk("uud",f32,out.asSlice(i*size,size),group);
                System.arraycopy(group,0,values,i*3,3);
            }
        } else {
            for (int i=0; i<length; i++) {
                values[i] = f32 ? out.getAtIndex(ValueLayout.JAVA_FLOAT,i) : out.getAtIndex(ValueLayout.JAVA_DOUBLE,i);
            }
            values[length] = f32 ? extra.get(ValueLayout.JAVA_FLOAT,0L) : extra.get(ValueLayout.JAVA_DOUBLE,0L);
        }
        return values;
    }

    private static ArchGeomException exception(int code, MemorySegment detail) {
        int kind = (Integer) invoke("rm_archgeom_error_kind", false, code);
        MemorySegment name = (MemorySegment) invoke("rm_archgeom_error_kind_name", true, code);
        return new ArchGeomException(ErrorKind.of(kind), text(name.reinterpret(64L), 0L, 64),
                code / 256 - 1, detail.get(ValueLayout.JAVA_INT, 4L),
                detail.get(ValueLayout.JAVA_LONG, 8L), detail.get(ValueLayout.JAVA_LONG, 16L),
                detail.get(ValueLayout.JAVA_LONG, 24L), detail.get(ValueLayout.JAVA_DOUBLE, 32L),
                detail.get(ValueLayout.JAVA_DOUBLE, 40L), text(detail, FIELD_OFFSET, FIELD_SIZE),
                text(detail, REASON_OFFSET, REASON_SIZE));
    }

    static MemorySegment reals(Arena arena, double[] values) {
        MemorySegment segment = arena.allocate(Math.max(8L, 8L * values.length), 8L);
        for (int i = 0; i < values.length; i++) {
            segment.setAtIndex(ValueLayout.JAVA_DOUBLE, i, values[i]);
        }
        return segment;
    }

    static MemorySegment reals(Arena arena, float[] values) {
        MemorySegment segment = arena.allocate(Math.max(8L, 4L * values.length), 8L);
        for (int i = 0; i < values.length; i++) {
            segment.setAtIndex(ValueLayout.JAVA_FLOAT, i, values[i]);
        }
        return segment;
    }

    static MemorySegment holePointers(Arena arena, double[][] holes) {
        MemorySegment pointers = arena.allocate(Math.max(8L, 8L * holes.length), 8L);
        for (int i = 0; i < holes.length; i++) {
            pointers.setAtIndex(ValueLayout.ADDRESS, i, reals(arena, holes[i]));
        }
        return pointers;
    }

    static MemorySegment holePointers(Arena arena, float[][] holes) {
        MemorySegment pointers = arena.allocate(Math.max(8L, 8L * holes.length), 8L);
        for (int i = 0; i < holes.length; i++) {
            pointers.setAtIndex(ValueLayout.ADDRESS, i, reals(arena, holes[i]));
        }
        return pointers;
    }

    static MemorySegment holeLengths(Arena arena, double[][] holes) {
        MemorySegment lengths = arena.allocate(Math.max(8L, 8L * holes.length), 8L);
        for (int i = 0; i < holes.length; i++) {
            lengths.setAtIndex(ValueLayout.JAVA_LONG, i, pairs(holes[i].length));
        }
        return lengths;
    }

    static MemorySegment holeLengths(Arena arena, float[][] holes) {
        MemorySegment lengths = arena.allocate(Math.max(8L, 8L * holes.length), 8L);
        for (int i = 0; i < holes.length; i++) {
            lengths.setAtIndex(ValueLayout.JAVA_LONG, i, pairs(holes[i].length));
        }
        return lengths;
    }

    static MemorySegment limits(Arena arena, ArchGeom.StairLimits limits, boolean f32) {
        return reals(arena, f32 ? narrow(limits.riserMin(), limits.riserMax(), limits.treadMin(),
                limits.treadMax(), limits.stepSumMin(), limits.stepSumMax())
                : new double[] {limits.riserMin(), limits.riserMax(), limits.treadMin(),
                    limits.treadMax(), limits.stepSumMin(), limits.stepSumMax()});
    }

    static MemorySegment overhang(Arena arena, ArchGeom.FiniteOverhang overhang, boolean f32) {
        return reals(arena, f32 ? narrow(overhang.projection(), overhang.gap(), overhang.left(),
                overhang.right())
                : new double[] {overhang.projection(), overhang.gap(), overhang.left(),
                    overhang.right()});
    }

    private static MemorySegment reals(Arena arena, Object values) {
        return values instanceof float[] f ? reals(arena, f) : reals(arena, (double[]) values);
    }

    private static float[] narrow(double... values) {
        float[] result = new float[values.length];
        for (int i = 0; i < values.length; i++) {
            result[i] = (float) values[i];
        }
        return result;
    }

    static long pairs(int length) {
        if (length % 2 != 0) {
            throw new IllegalArgumentException("a vertex array holds x,y pairs: its length must be even");
        }
        return length / 2;
    }

    static long count(int value) {
        if (value < 0) {
            throw new IllegalArgumentException("a count must not be negative");
        }
        return value;
    }

    static double[] exactly(double[] values, int length, String name) {
        if (values.length != length) {
            throw new IllegalArgumentException(name + " must hold " + length + " numbers");
        }
        return values;
    }

    static float[] exactly(float[] values, int length, String name) {
        if (values.length != length) {
            throw new IllegalArgumentException(name + " must hold " + length + " numbers");
        }
        return values;
    }
}
