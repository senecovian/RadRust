package org.radrust.designer;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;

final class RadRustCli {
    static final Gson JSON = new GsonBuilder().disableHtmlEscaping().setPrettyPrinting().create();

    private RadRustCli() {}

    static JsonObject evaluate(String source, String proposal) throws Exception {
        var request = new JsonObject();
        request.addProperty("project_source", source);
        if (proposal != null) {
            request.addProperty("proposal_source", proposal);
        }
        return run(JSON.toJson(request), "evaluate");
    }

    static Path scaffold(Path directory, String name) throws Exception {
        return Path.of(run("", "scaffold", directory.toString(), "--name", name).get("form").getAsString());
    }

    private static JsonObject run(String inputText, String... arguments) throws Exception {
        var command = new java.util.ArrayList<String>();
        command.add(executable().toString());
        command.addAll(java.util.List.of(arguments));
        Process process = new ProcessBuilder(command).start();
        try (var tasks = Executors.newVirtualThreadPerTaskExecutor()) {
            var output = tasks.submit(() -> read(process.getInputStream()));
            var errors = tasks.submit(() -> read(process.getErrorStream()));
            var input = tasks.submit(() -> {
                try (var stream = process.getOutputStream()) {
                    stream.write(inputText.getBytes(StandardCharsets.UTF_8));
                }
                return null;
            });
            try {
                if (!process.waitFor(15, TimeUnit.SECONDS)) {
                    throw new IOException("The RadRust CLI timed out.");
                }
                if (process.exitValue() != 0) {
                    String error = errors.get().strip();
                    if (error.startsWith("{")) {
                        error = JsonParser.parseString(error).getAsJsonObject()
                            .getAsJsonObject("error").get("message").getAsString();
                    }
                    throw new IOException(error.isEmpty() ? "The RadRust CLI failed." : error);
                }
                input.get();
                JsonObject envelope = JsonParser.parseString(output.get()).getAsJsonObject();
                if (envelope.get("version").getAsInt() != 1) {
                    throw new IOException("The installed RadRust CLI uses a different response version.");
                }
                return envelope.getAsJsonObject("result");
            } finally {
                process.destroyForcibly();
            }
        }
    }

    private static String read(java.io.InputStream stream) throws IOException {
        try (stream) {
            return new String(stream.readAllBytes(), StandardCharsets.UTF_8);
        }
    }

    static Path executable() throws IOException {
        String override = System.getenv("RADRUST_CLI");
        boolean windows = System.getProperty("os.name").startsWith("Windows");
        Path path = override == null || override.isBlank()
            ? Path.of(System.getProperty("user.home"), ".cargo", "bin", windows ? "radrust.exe" : "radrust")
            : Path.of(override);
        if (!path.isAbsolute() || !Files.isRegularFile(path)) {
            throw new IOException("Install the RadRust CLI with Cargo or set RADRUST_CLI to its absolute path.");
        }
        return path;
    }
}
