package appd.events;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Base64;
import java.util.List;
import java.util.NavigableMap;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.IntStream;
import java.util.zip.GZIPInputStream;

/**
 * One of the lists in which appd keeps the changes of its applications, sixteen for each, every one a durable object with a SQLite database of its
 * own. It is followed where workerd writes it down, and never asked.
 *
 * <p>In the bucket there is, for each object:
 * <ul>
 * <li>{@code leader.json}: which term counts ({@code from}). Whoever leads the object has a term, and writes under it.
 * <li>{@code log/<term>/<end>}: the pages of the database that the commits up to {@code end} changed, each as it was after the last of them.
 * <li>{@code snapshot/<term>/<end>}: the whole database after them. What it takes the place of is deleted.
 * </ul>
 * What is there is seen from the names alone, and that somebody else leads from the tag of {@code leader.json}. So one list of the files of all
 * objects says whether there is anything to read, and where.
 */
final class Changes {
    private static final int LISTS = 16;
    private static final int SQLITE_PAGES = 1;
    private static final Pattern FROM = Pattern.compile("\"from\"\\s*:\\s*(\\d+)");

    /** What a component said happened: the columns of `events` (framework/host/src/changes.ts). `kept`: when it was written down, `at`: when it happened. */
    record Event(Changes list, long n, String id, long kept, long at, String application, String by, String kind, String key, String data) {}

    private final Bucket bucket;
    /** Which object it is, and what the names of all its files begin with. */
    final String id;
    private final String place;
    private final FileChannel copy;
    /** Which term, as leader.json with this tag has it, and as far as where in it. */
    private long term, next = -1;
    private String tag;
    /** Was something added to the copy that nobody looked at yet; and is it known that this is the list which was read before? */
    private boolean unread, known;
    /** Which of the object's databases is the one: an object may have several. */
    private int lane = -1;
    private long last;
    private String lastId;
    /** Is there more than was taken last, and when was the last of that written down? */
    private boolean more;
    private long until;

    /** `last` and its id: the event that was handed on last. 0: none was. */
    Changes(Bucket bucket, String all, String id, long last, String lastId) throws IOException {
        this.bucket = bucket;
        this.id = id;
        this.last = last;
        this.lastId = lastId;
        this.place = all + id + "/";
        // The database is copied to this disk, under no name: it is gone when this is, whatever ends it. It has more than the events in it.
        Path file = Files.createTempFile("appd-changes", "");
        copy = FileChannel.open(file, StandardOpenOption.READ, StandardOpenOption.WRITE, StandardOpenOption.DELETE_ON_CLOSE);
        Files.deleteIfExists(file);
    }

    /** The ids of an application's lists. */
    static List<String> of(String application) {
        return IntStream.range(0, LISTS).mapToObj(number -> named("appd-changes", application + "#" + number)).toList();
    }

    /** What the names of the files of all such lists begin with, whichever application they are of. */
    static String all(String prefix) {
        return prefix + "v1/do/" + folder("appd-changes") + "/";
    }

    /** The folder of a class of durable objects, as workerd names it. */
    private static String folder(String unique) {
        ByteBuffer all = ByteBuffer.allocate(200);
        for (String part : List.of("workerd cluster namespace v1", "", unique)) all.putLong(part.length()).put(part.getBytes(StandardCharsets.UTF_8));
        return Base64.getUrlEncoder().withoutPadding().encodeToString(Arrays.copyOf(Bucket.sha256(Arrays.copyOf(all.array(), all.position())), 16));
    }

    /** The id of the object of that class with that name (`idFromName`). */
    private static String named(String unique, String name) {
        byte[] by = Bucket.sha256(unique.getBytes(StandardCharsets.UTF_8)), first = Arrays.copyOf(Bucket.hmac(by, name.getBytes(StandardCharsets.UTF_8)), 16);
        return Bucket.hex(first) + Bucket.hex(Arrays.copyOf(Bucket.hmac(by, first), 16));
    }

    /** Whatever is certain and came after the last, so many at most. Nothing, where that changed hands meanwhile: then the next time. `files`: what
     *  there is in the bucket for all lists. */
    List<Event> read(NavigableMap<String, String> files, int most) throws IOException, InterruptedException {
        List<Event> events = new ArrayList<>();
        if (most <= 0) {
            more = true;
            return events;
        }
        if (!(follow(files) || more)) return events;
        Table table = lane < 0 ? null : Table.of(copy, "events");
        more = unread = false;
        if (table == null) return events;
        table.rows(last, row -> {
            // (Its day is over: only its number is left.)
            if (row.text(1).isEmpty()) return true;
            more = events.size() == most;
            if (!more) events.add(new Event(this, row.n(), row.text(1), row.number(2), row.number(3), row.text(4), row.text(5), row.text(6), row.text(7), row.text(8)));
            return !more;
        });
        if (events.isEmpty()) return events;
        long missing = events.getFirst().n() - last - 1;
        if (last > 0 && missing > 0) EventsTask.LOG.error("{} events of {} were deleted before they were read: this was away for longer than appd keeps them", missing, events.getFirst().application());
        last = events.getLast().n();
        lastId = events.getLast().id();
        until = events.getLast().kept();
        return events;
    }

    /** Up to when all that was written down here has been read. */
    long until() {
        return more ? until : Long.MAX_VALUE;
    }

    /** Brings the copy up to date. Is there something new in it that is certain? */
    private boolean follow(NavigableMap<String, String> files) throws IOException, InterruptedException {
        String leader = files.get(place + "leader.json");
        // Nobody has led it yet.
        if (leader == null) return false;
        if (!leader.equals(tag)) {
            long now = from();
            if (now != term) again();
            term = now;
            tag = leader;
        }
        String log = place + "log/" + falling(term) + "/", snapshots = place + "snapshot/" + falling(term) + "/";
        // (The name of a term, and of a snapshot, is the smaller the newer it is, and that of a piece of the log the greater.)
        List<String> pieces = List.copyOf(files.subMap(log + rising(Math.max(next, 0)), false, log + "~", true).keySet());
        String newest = files.ceilingKey(snapshots);
        long start = newest != null && newest.startsWith(snapshots) ? fallen(newest.substring(snapshots.length())) : -1;
        boolean anew = next < 0 || start > next;
        if (!anew && pieces.isEmpty()) return unread;
        try {
            if (anew) {
                again();
                if (start >= 0) try (InputStream all = open(snapshots + falling(start))) {
                    begin(all);
                }
                else next = 0;
            }
            for (String key : pieces) {
                if (risen(key.substring(log.length())) <= next) continue;
                try (InputStream all = open(key)) {
                    add(ByteBuffer.wrap(all.readAllBytes()));
                }
                unread = true;
            }
        } catch (Gone e) {
            // A snapshot took its place while this was reading.
            again();
            return false;
        }
        // What was read counts if the same term still does, after it was read. A new leader begins with all that was confirmed under the last one, which
        // may be less.
        if (from() != term) {
            again();
            return false;
        }
        if (!known) recognize();
        return unread;
    }

    /** The copy is worth nothing: from the newest snapshot. */
    private void again() {
        next = lane = -1;
        unread = known = false;
    }

    /** Is this the list that was read before? If somebody began with an empty bucket, its numbers begin again too. */
    private void recognize() throws IOException {
        known = true;
        if (last == 0) return;
        // The last number stays for as long as the list is there. So if there is none from that one on, or that one has another id, it is another list.
        Table table = lane < 0 ? null : Table.of(copy, "events");
        boolean[] same = {false};
        if (table != null) table.rows(last - 1, row -> {
            String id = row.text(1);
            same[0] = row.n() > last || id.isEmpty() || id.equals(lastId);
            return false;
        });
        if (same[0]) return;
        EventsTask.LOG.warn("list {} is another one than the one that was read before: it is read from its beginning", id);
        last = 0;
    }

    private long from() throws IOException, InterruptedException {
        byte[] said = bucket.get(place + "leader.json");
        if (said == null) throw new IOException("leader.json of list " + id + " is gone");
        Matcher from = FROM.matcher(new String(said, StandardCharsets.UTF_8));
        if (!from.find()) throw new UnknownForm("leader.json does not say which term counts");
        return Long.parseLong(from.group(1));
    }

    private static final class Gone extends IOException {}

    private InputStream open(String key) throws IOException, InterruptedException {
        byte[] packed = bucket.get(key);
        if (packed == null) throw new Gone();
        return new GZIPInputStream(new ByteArrayInputStream(packed));
    }

    /** A snapshot: which databases there are, then each of them. */
    private void begin(InputStream all) throws IOException {
        Message.Struct head = Message.first(all).root();
        int number = 0;
        for (Message.Struct one : head.list(0)) {
            if (one.u16(0) == SQLITE_PAGES) {
                boolean mine = one.text(0).equals("db");
                if (mine) {
                    lane = number;
                    copy.truncate(0);
                }
                byte[] some = new byte[1 << 16];
                for (long at = 0, size = one.u64(1); at < size; ) {
                    int n = all.readNBytes(some, 0, (int) Math.min(some.length, size - at));
                    if (n == 0) throw new UnknownForm("a snapshot is shorter than it says");
                    if (mine) write(ByteBuffer.wrap(some, 0, n), at);
                    at += n;
                }
            }
            number++;
        }
        if (all.read() >= 0) throw new UnknownForm("a snapshot is longer than it says");
        next = head.u32(1);
        unread = true;
    }

    /** A piece of the log: what each commit did, or several of them together. */
    private void add(ByteBuffer all) throws IOException {
        long first = -1, end = -1;
        for (int at = 0; at < all.limit(); ) {
            Message message = Message.at(all, at);
            at = message.end();
            Message.Struct frame = message.root();
            int kind = frame.u16(6);
            long sequence = frame.u32(1), since = kind == 8 ? frame.u32(4) : sequence;
            if (since != first || sequence + 1 != end) {
                if (sequence < next) continue;
                if (since > next) throw new Gone();
                first = since;
                end = next = sequence + 1;
            }
            boolean mine = frame.u32(2) == lane;
            switch (kind) {
                case 0 -> { // A database begins.
                    if (!frame.struct(0).text(0).equals("db")) break;
                    lane = (int) frame.u32(2);
                    copy.truncate(0);
                }
                case 1 -> { // It is deleted.
                    if (mine) lane = -1;
                }
                case 5 -> { // All of it.
                    if (!mine) break;
                    copy.truncate(0);
                    write(frame.data(0), 0);
                }
                case 8 -> { // Pages of it, and how many there are now.
                    if (!mine) break;
                    int size = 0;
                    for (Message.Struct page : frame.list(0)) {
                        ByteBuffer data = page.data(0);
                        size = data.remaining();
                        write(data, (page.u32(0) - 1) * size);
                    }
                    if (size > 0) copy.truncate(frame.u32(5) * size);
                }
                default -> throw new UnknownForm("the log has something of kind " + kind);
            }
        }
    }

    private void write(ByteBuffer data, long at) throws IOException {
        while (data.hasRemaining()) at += copy.write(data, at);
    }

    /** How workerd writes a number in a name: a letter for how many digits it has, and the digits. */
    private static String rising(long n) {
        String digits = Long.toHexString(n);
        return (char) ('a' + digits.length() - 1) + digits;
    }

    private static long risen(String name) throws UnknownForm {
        return parsed(name, name.isEmpty() ? 0 : name.charAt(0) - 'a' + 1);
    }

    /** And the same the other way round, so that the largest comes first. */
    private static String falling(long n) {
        String digits = Long.toHexString(n);
        return (char) ('z' - digits.length() + 1) + turned(digits);
    }

    private static long fallen(String name) throws UnknownForm {
        return parsed(name.isEmpty() ? name : name.charAt(0) + turned(name.substring(1)), name.isEmpty() ? 0 : 'z' - name.charAt(0) + 1);
    }

    private static String turned(String digits) {
        StringBuilder all = new StringBuilder();
        for (char digit : digits.toCharArray()) all.append(Character.forDigit(15 - Character.digit(digit, 16), 16));
        return all.toString();
    }

    private static long parsed(String name, int digits) throws UnknownForm {
        try {
            if (digits > 0 && name.length() == digits + 1) return Long.parseLong(name.substring(1), 16);
        } catch (NumberFormatException e) {
            // It is said below.
        }
        throw new UnknownForm("a file is named " + name);
    }

    void close() throws IOException {
        copy.close();
    }
}
