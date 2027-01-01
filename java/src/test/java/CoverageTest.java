import com.ricemath.spectralest.SpectralEst;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Set;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has neither a Java method nor an entry in the exception list. */
public final class CoverageTest {
    private CoverageTest() { }

    /**
     * Runs the test.
     *
     * @param args the path of the C header
     * @throws Exception when the header cannot be read
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of(args[0]));
        Matcher m = Pattern.compile("rm_spectralest_([a-z0-9_]+)\\(").matcher(header);
        Set<String> methods = new TreeSet<>();
        for (java.lang.reflect.Method meth : SpectralEst.class.getMethods()) {
            methods.add(meth.getName());
        }
        // Exception list: these functions are the methods of the class WelchStream (named in java/README.md).
        Set<String> viaClass = Set.of("welch_new", "welch_push", "welch_finish");
        int seen = 0;
        StringBuilder missing = new StringBuilder();
        while (m.find()) {
            String name = m.group(1).replaceAll("_f32$", "");
            seen++;
            // The forms of this language come with its own task.
            if ((name.endsWith("_ratio") || name.endsWith("_i64"))
                && header.contains("rm_spectralest_" + name.replaceAll("_(ratio|i64)$", "") + "(")) {
                continue;
            }
            if (viaClass.contains(name)) {
                continue;
            }
            StringBuilder camel = new StringBuilder();
            for (String part : name.split("_")) {
                camel.append(camel.length() == 0 ? part : Character.toUpperCase(part.charAt(0)) + part.substring(1));
            }
            String java = camel.toString();
            // Names with _u end in U in Java; the f32 form is an overload or ends in F.
            if (!methods.contains(java) && !methods.contains(java + "F")) {
                missing.append(' ').append(m.group(1));
            }
        }
        if (seen < 50 || missing.length() > 0) {
            throw new AssertionError("header functions seen " + seen + ", without a Java method:" + missing);
        }
        System.out.println("CoverageTest ok: " + seen + " header functions covered");
    }
}
