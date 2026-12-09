import java.io.IOException;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.jar.JarOutputStream;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;
import javax.tools.ToolProvider;

class BuildPlugin {
    public static void main(String[] args) throws IOException {
        if (args.length != 1) {
            throw new IllegalArgumentException("Usage: java BuildPlugin.java <RustRover installation>");
        }
        Path ide = Path.of(args[0]);
        if (Files.isDirectory(ide.resolve("Contents"))) {
            ide = ide.resolve("Contents");
        }
        Path lib = ide.resolve("lib");
        if (!Files.isRegularFile(lib.resolve("platform-loader.jar"))) {
            throw new IOException("RustRover platform libraries not found in " + lib);
        }

        Path build = Files.createDirectories(Path.of("build"));
        Path classes = Files.createTempDirectory(build, "classes-");
        try {
            compile(lib, classes);
            Path archive = build.resolve("RadRust.zip");
            try (var zip = new ZipOutputStream(Files.newOutputStream(archive))) {
                zip.putNextEntry(new ZipEntry("RadRust/lib/radrust.jar"));
                try (var jar = new JarOutputStream(nonClosing(zip))) {
                    addFiles(jar, classes);
                    addFiles(jar, Path.of("src/main/resources"));
                }
                zip.closeEntry();
            }
            System.out.println(archive.toAbsolutePath());
        } finally {
            try (var files = Files.walk(classes)) {
                for (Path file : files.sorted(java.util.Comparator.reverseOrder()).toList()) {
                    Files.delete(file);
                }
            }
        }
    }

    private static void compile(Path lib, Path classes) throws IOException {
        var compiler = ToolProvider.getSystemJavaCompiler();
        if (compiler == null) {
            throw new IOException("A JDK is required to build the plugin.");
        }
        String classpath;
        try (var files = Files.list(lib)) {
            classpath = files.filter(path -> path.toString().endsWith(".jar"))
                .sorted().map(Path::toString).collect(java.util.stream.Collectors.joining(java.io.File.pathSeparator));
        }
        var args = new ArrayList<>(List.of(
            "--release", "25", "-encoding", "UTF-8", "-classpath", classpath, "-d", classes.toString()
        ));
        try (var files = Files.walk(Path.of("src/main/java"))) {
            files.filter(path -> path.toString().endsWith(".java"))
                .sorted().map(Path::toString).forEach(args::add);
        }
        if (compiler.run(null, null, null, args.toArray(String[]::new)) != 0) {
            throw new IOException("Plugin compilation failed.");
        }
    }

    private static void addFiles(ZipOutputStream zip, Path root) throws IOException {
        try (var files = Files.walk(root)) {
            for (Path file : files.filter(Files::isRegularFile).sorted().toList()) {
                zip.putNextEntry(new ZipEntry(root.relativize(file).toString().replace('\\', '/')));
                Files.copy(file, zip);
                zip.closeEntry();
            }
        }
    }

    private static OutputStream nonClosing(OutputStream output) {
        return new java.io.FilterOutputStream(output) {
            @Override
            public void write(byte[] buffer, int offset, int length) throws IOException {
                out.write(buffer, offset, length);
            }

            @Override
            public void close() throws IOException {
                flush();
            }
        };
    }
}
