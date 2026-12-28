package appd.events;

import java.io.IOException;
import java.net.URI;
import java.net.URLDecoder;
import java.net.URLEncoder;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse.BodyHandlers;
import java.nio.charset.StandardCharsets;
import java.security.GeneralSecurityException;
import java.security.MessageDigest;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneOffset;
import java.time.format.DateTimeFormatter;
import java.util.HexFormat;
import java.util.List;
import java.util.NavigableMap;
import java.util.TreeMap;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.regex.Pattern;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

/** An S3-compatible bucket, as far as it is needed here: what files there are, and what is in one. Nothing is written. */
final class Bucket {
    private static final DateTimeFormatter TIME = DateTimeFormatter.ofPattern("yyyyMMdd'T'HHmmss'Z'").withZone(ZoneOffset.UTC);
    private static final Pattern FILE = Pattern.compile("<Contents>(.*?)</Contents>", Pattern.DOTALL), KEY = Pattern.compile("<Key>([^<]*)</Key>"),
        TAG = Pattern.compile("<ETag>([^<]*)</ETag>"), NEXT = Pattern.compile("<NextContinuationToken>([^<]*)</NextContinuationToken>");
    private static final Duration PATIENCE = Duration.ofSeconds(30);

    private final HttpClient http = HttpClient.newBuilder().version(HttpClient.Version.HTTP_1_1).connectTimeout(Duration.ofSeconds(5)).build();
    private final String endpoint, name, region, id, secret;

    Bucket(String endpoint, String name, String region, String id, String secret) {
        this.endpoint = endpoint.replaceAll("/+$", "");
        this.name = name;
        this.region = region;
        this.id = id;
        this.secret = secret;
    }

    /** What is in a file, or null where there is none. */
    byte[] get(String key) throws IOException, InterruptedException {
        return ask(key, "");
    }

    /** All files whose names begin so, by their names, in the order of these: and for each its tag, which is another where what is in it is. */
    NavigableMap<String, String> list(String prefix) throws IOException, InterruptedException {
        NavigableMap<String, String> files = new TreeMap<>();
        for (String more = ""; more != null; ) {
            // (A signature goes by the names of these, in their order.)
            String query = (more.isEmpty() ? "" : "continuation-token=" + encoded(more) + "&") + "list-type=2&prefix=" + encoded(prefix);
            byte[] said = ask("", query);
            if (said == null) throw new IOException("there is no bucket " + name + " at " + endpoint);
            String text = new String(said, StandardCharsets.UTF_8);
            for (var file = FILE.matcher(text); file.find(); ) {
                var key = KEY.matcher(file.group(1));
                var tag = TAG.matcher(file.group(1));
                if (key.find() && tag.find()) files.put(URLDecoder.decode(key.group(1).replace("+", "%2B"), StandardCharsets.UTF_8), tag.group(1));
            }
            var next = NEXT.matcher(text);
            more = next.find() ? next.group(1) : null;
        }
        return files;
    }

    private byte[] ask(String key, String query) throws IOException, InterruptedException {
        URI at = URI.create(endpoint + "/" + name + (key.isEmpty() ? "" : "/" + encoded(key).replace("%2F", "/")) + (query.isEmpty() ? "" : "?" + query));
        String time = TIME.format(Instant.now()), day = time.substring(0, 8), scope = day + "/" + region + "/s3/aws4_request", body = hex(sha256(new byte[0]));
        String signed = "host;x-amz-content-sha256;x-amz-date";
        String request = String.join("\n", "GET", at.getRawPath(), query, "host:" + at.getRawAuthority(), "x-amz-content-sha256:" + body, "x-amz-date:" + time, "", signed, body);
        byte[] by = ("AWS4" + secret).getBytes(StandardCharsets.UTF_8);
        for (String part : List.of(day, region, "s3", "aws4_request")) by = hmac(by, part.getBytes(StandardCharsets.UTF_8));
        String all = String.join("\n", "AWS4-HMAC-SHA256", time, scope, hex(sha256(request.getBytes(StandardCharsets.UTF_8))));
        String signature = hex(hmac(by, all.getBytes(StandardCharsets.UTF_8)));
        var asked = http.sendAsync(HttpRequest.newBuilder(at).header("x-amz-date", time).header("x-amz-content-sha256", body)
            .header("Authorization", "AWS4-HMAC-SHA256 Credential=" + id + "/" + scope + ", SignedHeaders=" + signed + ", Signature=" + signature).build(), BodyHandlers.ofByteArray());
        try {
            // (With all of what it says: a limit of the request's own would only be for how long it takes to begin.)
            var said = asked.get(PATIENCE.toSeconds(), TimeUnit.SECONDS);
            if (said.statusCode() == 404) return null;
            if (said.statusCode() != 200) throw new IOException("the bucket answered " + said.statusCode() + " to GET " + at.getRawPath());
            return said.body();
        } catch (ExecutionException | TimeoutException e) {
            asked.cancel(true);
            throw new IOException("the bucket did not answer GET " + at.getRawPath(), e);
        }
    }

    private static String encoded(String text) {
        return URLEncoder.encode(text, StandardCharsets.UTF_8).replace("+", "%20").replace("*", "%2A").replace("%7E", "~");
    }

    static String hex(byte[] bytes) {
        return HexFormat.of().formatHex(bytes);
    }

    static byte[] sha256(byte[] text) {
        try {
            return MessageDigest.getInstance("SHA-256").digest(text);
        } catch (GeneralSecurityException e) {
            throw new IllegalStateException(e);
        }
    }

    static byte[] hmac(byte[] key, byte[] text) {
        try {
            Mac mac = Mac.getInstance("HmacSHA256");
            mac.init(new SecretKeySpec(key, "HmacSHA256"));
            return mac.doFinal(text);
        } catch (GeneralSecurityException e) {
            throw new IllegalStateException(e);
        }
    }
}
