package com.ricemath.spectralest;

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
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** One call of the C library: builds the request struct, calls, and reads the buffers back. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.spectral-est.lib";
    static final String ENVIRONMENT = "RICEMATH_SPECTRAL_EST_LIB";
    /** Test hook: names the platform instead of the real one. */
    static final String PLATFORM = "ricemath.spectral-est.platform";
    /** Set to jar-only to forbid the search of the system library path. */
    static final String MODE = "ricemath.spectral-est.mode";
    static final String JAR_ONLY = "jar-only";
    private static final String BASE = "ricemath_spectral_est_capi";
    private static final Linker LINKER = Linker.nativeLinker();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final int DETAIL_BYTES = 324;
    private static volatile SymbolLookup lookup;

    /** One field of the request struct. */
    private record Field(String name, char shape, char kind, double scalar, double[] data, int length) { }

    private final String export;
    private final boolean single;
    private final List<Field> fields = new ArrayList<>();

    Native(String export, boolean single) {
        this.export = export;
        this.single = single;
    }

    // Shapes: s scalar, V view, B buffer. Kinds: f float of the call, F always double, c complex,
    // v complex variance, p polar, t tone result, z size_t, u uint32.
    Native real(String name, double v) {
        fields.add(new Field(name, 's', 'f', v, null, 0));
        return this;
    }

    Native size(String name, long v) {
        fields.add(new Field(name, 's', 'z', (double) v, null, 0));
        return this;
    }

    Native code(String name, int v) {
        fields.add(new Field(name, 's', 'u', v, null, 0));
        return this;
    }

    Native pair(String name, double a, double b) {
        fields.add(new Field(name, 's', 'c', 0, new double[] {a, b}, 0));
        return this;
    }

    Native triple(String name, double a, double b, double c) {
        fields.add(new Field(name, 's', 'v', 0, new double[] {a, b, c}, 0));
        return this;
    }

    Native view(String name, char kind, double[] data) {
        fields.add(new Field(name, 'V', kind, 0, data, data.length / parts(kind)));
        return this;
    }

    Native buffer(String name, char kind, long length) {
        if (length < 0 || length > Integer.MAX_VALUE / 64) {
            throw new SpectralEstException(SpectralEstException.Kind.OVERFLOW, name, "length does not fit");
        }
        fields.add(new Field(name, 'B', kind, 0, null, (int) length));
        return this;
    }

    Native buffer(String name, char kind, double[] initial) {
        fields.add(new Field(name, 'B', kind, 0, initial, initial.length / parts(kind)));
        return this;
    }

    private static int parts(char kind) {
        return switch (kind) {
            case 'c', 't' -> 2;
            case 'v' -> 3;
            case 'p' -> 4;
            default -> 1;
        };
    }

    private int partBytes(char kind) {
        if (kind == 'F' || kind == 'z') {
            return 8;
        }
        if (kind == 'u') {
            return 4;
        }
        return single ? 4 : 8;
    }

    private void put(MemorySegment s, long off, char kind, double v) {
        if (kind == 'z') {
            s.set(ValueLayout.JAVA_LONG_UNALIGNED, off, (long) v);
        } else if (kind == 'u') {
            s.set(ValueLayout.JAVA_INT_UNALIGNED, off, (int) v);
        } else if (partBytes(kind) == 4) {
            s.set(ValueLayout.JAVA_FLOAT_UNALIGNED, off, (float) v);
        } else {
            s.set(ValueLayout.JAVA_DOUBLE_UNALIGNED, off, v);
        }
    }

    private double get(MemorySegment s, long off, char kind) {
        if (kind == 'z') {
            return (double) s.get(ValueLayout.JAVA_LONG_UNALIGNED, off);
        }
        if (partBytes(kind) == 4) {
            return s.get(ValueLayout.JAVA_FLOAT_UNALIGNED, off);
        }
        return s.get(ValueLayout.JAVA_DOUBLE_UNALIGNED, off);
    }

    private MemorySegment array(Arena arena, char kind, double[] data, int count) {
        if (count == 0) {
            return MemorySegment.NULL;
        }
        int p = parts(kind);
        int w = partBytes(kind);
        MemorySegment seg = arena.allocate((long) count * p * w, 8);
        if (data != null) {
            for (int i = 0; i < count * p; i++) {
                put(seg, (long) i * w, kind, data[i]);
            }
        }
        return seg;
    }

    /**
     * Runs the call.
     *
     * @return the buffers by name, as flat arrays of numbers
     */
    Map<String, double[]> run() {
        SymbolLookup symbols = symbols();
        try (Arena arena = Arena.ofConfined()) {
            List<MemoryLayout> members = new ArrayList<>();
            long[] offsets = new long[fields.size()];
            long off = 0;
            for (int i = 0; i < fields.size(); i++) {
                Field f = fields.get(i);
                long size;
                long align;
                MemoryLayout layout;
                if (f.shape() == 's') {
                    int w = partBytes(f.kind());
                    int p = parts(f.kind());
                    size = (long) w * p;
                    align = w;
                    MemoryLayout elem;
                    if (w == 8) {
                        elem = f.kind() == 'z' ? ValueLayout.JAVA_LONG : ValueLayout.JAVA_DOUBLE;
                    } else {
                        elem = f.kind() == 'u' ? ValueLayout.JAVA_INT : ValueLayout.JAVA_FLOAT;
                    }
                    layout = MemoryLayout.sequenceLayout(p, elem);
                } else {
                    size = f.shape() == 'V' ? 16 : 24;
                    align = 8;
                    layout = f.shape() == 'V'
                            ? MemoryLayout.structLayout(ValueLayout.ADDRESS, ValueLayout.JAVA_LONG)
                            : MemoryLayout.structLayout(ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS);
                }
                long pad = (align - off % align) % align;
                if (pad > 0) {
                    members.add(MemoryLayout.paddingLayout(pad));
                    off += pad;
                }
                offsets[i] = off;
                members.add(layout);
                off += size;
            }
            long tail = (8 - off % 8) % 8;
            if (tail > 0) {
                members.add(MemoryLayout.paddingLayout(tail));
                off += tail;
            }
            MemoryLayout struct = MemoryLayout.structLayout(members.toArray(new MemoryLayout[0]));
            MemorySegment request = arena.allocate(Math.max(off, 8), 8);
            MemorySegment[] data = new MemorySegment[fields.size()];
            for (int i = 0; i < fields.size(); i++) {
                Field f = fields.get(i);
                long o = offsets[i];
                if (f.shape() == 's') {
                    int w = partBytes(f.kind());
                    if (f.data() != null) {
                        for (int k = 0; k < f.data().length; k++) {
                            put(request, o + (long) k * w, f.kind(), f.data()[k]);
                        }
                    } else {
                        put(request, o, f.kind(), f.scalar());
                    }
                } else {
                    data[i] = array(arena, f.kind(), f.data(), f.length());
                    request.set(ValueLayout.ADDRESS, o, data[i]);
                    request.set(ValueLayout.JAVA_LONG_UNALIGNED, o + 8, (long) f.length());
                    if (f.shape() == 'B') {
                        request.set(ValueLayout.ADDRESS, o + 16, array(arena, f.kind(), null, f.length()));
                    }
                }
            }
            MemorySegment detail = arena.allocate(DETAIL_BYTES, 4);
            String key = export + "|" + struct;
            MethodHandle handle = HANDLES.computeIfAbsent(key, k -> LINKER.downcallHandle(
                    symbols.find(export).orElseThrow(() -> new SpectralEstException(
                            SpectralEstException.Kind.LIBRARY, "", "the library has no function " + export)),
                    FunctionDescriptor.of(ValueLayout.JAVA_INT, struct, ValueLayout.ADDRESS)));
            int status = (int) handle.invoke(request, detail);
            if (status != 0) {
                throw failure(status, detail);
            }
            Map<String, double[]> out = new HashMap<>();
            for (int i = 0; i < fields.size(); i++) {
                Field f = fields.get(i);
                if (f.shape() != 'B') {
                    continue;
                }
                int w = partBytes(f.kind());
                double[] v = new double[f.length() * parts(f.kind())];
                for (int k = 0; k < v.length; k++) {
                    v[k] = get(data[i], (long) k * w, f.kind());
                }
                out.put(f.name(), v);
            }
            return out;
        } catch (SpectralEstException e) {
            throw e;
        } catch (Throwable t) {
            throw new SpectralEstException(SpectralEstException.Kind.LIBRARY, "", "call failed: " + t);
        }
    }

    private static SpectralEstException failure(int status, MemorySegment detail) {
        SpectralEstException.Kind[] kinds = SpectralEstException.Kind.values();
        SpectralEstException.Kind kind =
                status >= 1 && status <= 5 ? kinds[status - 1] : SpectralEstException.Kind.INTERNAL;
        return new SpectralEstException(kind, text(detail, 4, 64), text(detail, 68, 256));
    }

    private static String text(MemorySegment s, long start, int max) {
        int n = 0;
        while (n < max && s.get(ValueLayout.JAVA_BYTE, start + n) != 0) {
            n++;
        }
        byte[] bytes = new byte[n];
        MemorySegment.copy(s, ValueLayout.JAVA_BYTE, start, bytes, 0, n);
        return new String(bytes, StandardCharsets.UTF_8);
    }

    private static SymbolLookup symbols() {
        SymbolLookup found = lookup;
        if (found == null) {
            synchronized (Native.class) {
                if (lookup == null) {
                    lookup = load();
                }
                found = lookup;
            }
        }
        return found;
    }

    private static SymbolLookup load() {
        String file = System.mapLibraryName(BASE);
        String named = System.getProperty(PROPERTY);
        if (named == null || named.isEmpty()) {
            named = System.getenv(ENVIRONMENT);
        }
        if (named != null && !named.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(named), Arena.global());
            } catch (IllegalArgumentException e) {
                throw missing(file, named);
            }
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + file;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path dir = Files.createTempDirectory("ricemath-spectral-est-");
                Path temp = dir.resolve(file);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> remove(temp, dir)));
                Files.copy(in, temp, StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(temp, Arena.global());
            }
        } catch (IOException | IllegalArgumentException e) {
            throw new SpectralEstException(SpectralEstException.Kind.LIBRARY, "",
                    "cannot load " + resource + " from the jar for the platform " + platform + ": " + e);
        }
        if (JAR_ONLY.equals(System.getProperty(MODE))) {
            throw new SpectralEstException(SpectralEstException.Kind.LIBRARY, "",
                    "the jar holds no library for the platform " + platform + ": set the system property "
                            + PROPERTY + " or the environment variable " + ENVIRONMENT
                            + " to the path of the file " + file);
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            throw missing(file, null);
        }
    }

    /** The platform name of this process: os-arch, for example linux-x86_64. */
    static String platform() {
        String forced = System.getProperty(PLATFORM);
        if (forced != null && !forced.isEmpty()) {
            return forced;
        }
        String os = System.getProperty("os.name", "").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(java.util.Locale.ROOT);
        String osName = os.contains("win") ? "windows" : os.contains("mac") || os.contains("darwin") ? "macos"
                : os.contains("linux") ? "linux" : os.replace(' ', '_');
        String archName = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
                : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : arch;
        return osName + "-" + archName;
    }

    private static void remove(Path file, Path dir) {
        try {
            Files.deleteIfExists(file);
            Files.deleteIfExists(dir);
        } catch (IOException e) {
            // A loaded library cannot be removed on Windows; the temporary folder stays private.
        }
    }

    private static SpectralEstException missing(String file, String tried) {
        return new SpectralEstException(SpectralEstException.Kind.LIBRARY, "",
                "cannot load " + (tried == null ? file : tried) + ": set the system property " + PROPERTY
                        + " or the environment variable " + ENVIRONMENT + " to the path of the file " + file);
    }
}
