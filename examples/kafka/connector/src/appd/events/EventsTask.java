package appd.events;

import java.io.IOException;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.NavigableMap;
import java.util.Set;
import java.util.TreeMap;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import org.apache.kafka.common.config.AbstractConfig;
import org.apache.kafka.connect.data.Schema;
import org.apache.kafka.connect.data.SchemaBuilder;
import org.apache.kafka.connect.data.Struct;
import org.apache.kafka.connect.errors.ConnectException;
import org.apache.kafka.connect.errors.RetriableException;
import org.apache.kafka.connect.source.SourceRecord;
import org.apache.kafka.connect.source.SourceTask;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Looks at the lists of changes again and again, and hands on what is new as Debezium hands on the rows of an outbox table: its own outbox event
 * router (`io.debezium.transforms.outbox.EventRouter`) makes the message.
 */
public final class EventsTask extends SourceTask {
    static final Logger LOG = LoggerFactory.getLogger(EventsConnector.class);
    /** So many of one list at once. */
    private static final int MOST = 1000;
    /** A row of the outbox, as the router wants it, and what else is known of an event. */
    private static final Schema ROW = SchemaBuilder.struct().name("appd.events.Value").optional()
        .field("id", Schema.STRING_SCHEMA).field("aggregatetype", Schema.STRING_SCHEMA).field("aggregateid", Schema.STRING_SCHEMA).field("type", Schema.STRING_SCHEMA)
        .field("payload", Schema.STRING_SCHEMA).field("component", Schema.STRING_SCHEMA).build();
    private static final Schema CHANGE = SchemaBuilder.struct().name("appd.events.Envelope")
        .field("before", ROW).field("after", ROW).field("op", Schema.STRING_SCHEMA).field("ts_ms", Schema.OPTIONAL_INT64_SCHEMA).build();

    private final ExecutorService readers = Executors.newVirtualThreadPerTaskExecutor();
    /** By their ids, those that there are by now. */
    private final Map<String, Changes> lists = new TreeMap<>();
    /** The ids of those that are asked for; none: all that are in the bucket. */
    private final Set<String> only = new HashSet<>();
    /** What was read and is not handed on yet. */
    private List<Changes.Event> waiting = new ArrayList<>();
    private Bucket bucket;
    private String place;
    private long interval;

    @Override
    public void start(Map<String, String> settings) {
        AbstractConfig is = new AbstractConfig(EventsConnector.CONFIG, settings);
        for (String application : is.getList("applications")) only.addAll(Changes.of(application));
        interval = is.getLong("poll.interval.ms");
        place = Changes.all(is.getString("bucket.prefix"));
        bucket = new Bucket(is.getString("bucket.endpoint"), is.getString("bucket.name"), is.getString("bucket.region"), is.getString("bucket.access.key.id"), is.getPassword("bucket.secret.access.key").value());
    }

    /** Lists that are new in the bucket are read from now on. Kafka Connect remembers how far each was handed on. */
    private void meet(NavigableMap<String, String> files) throws IOException {
        for (String key : files.keySet()) {
            String id = key.substring(place.length()).split("/", 2)[0];
            if (lists.containsKey(id) || !(only.isEmpty() || only.contains(id))) continue;
            Map<String, Object> at = context.offsetStorageReader().offset(Map.of("list", id));
            lists.put(id, new Changes(bucket, place, id, at == null ? 0 : (Long) at.get("n"), at == null ? "" : (String) at.get("id")));
        }
    }

    /**
     * What happened to one thing may stand in two lists. If the second was looked at a little later than the first, there may be news in it that
     * came after something which this has not seen. So what was found is handed on after all lists were looked at once more, sorted by when it was
     * kept. That is mostly the order in which things happened, and no promise: where followers confirm a change, each list is in the bucket at
     * another moment, up to 13 seconds later. Which of two is newer only the record knows, and an event can say it (README.md).
     */
    @Override
    public List<SourceRecord> poll() throws InterruptedException {
        if (waiting.isEmpty()) Thread.sleep(interval);
        long until = waiting.stream().mapToLong(Changes.Event::kept).max().orElse(Long.MIN_VALUE);
        // One question for all of them. Only where there is something new are there more.
        NavigableMap<String, String> files;
        try {
            files = bucket.list(place);
            meet(files);
        } catch (IOException e) {
            throw away(e);
        }
        List<Future<List<Changes.Event>>> reads = new ArrayList<>();
        for (Changes list : lists.values()) {
            int had = (int) waiting.stream().filter(event -> event.list() == list).count();
            reads.add(readers.submit(() -> list.read(files, MOST - had)));
        }
        IOException away = null;
        for (var read : reads) {
            try {
                waiting.addAll(read.get());
            } catch (ExecutionException e) {
                // What this does not understand it does not pass over: it has failed, until somebody looks.
                if (!(e.getCause() instanceof IOException why) || why instanceof UnknownForm) throw new ConnectException(e.getCause());
                away = why;
            }
        }
        if (away != null) throw away(away);
        // (Of a list with more to come only so much is known, and nothing later is handed on before the rest of it.)
        long known = Math.min(until, lists.values().stream().mapToLong(Changes::until).min().orElse(until));
        List<Changes.Event> ready = waiting.stream().filter(event -> event.kept() <= known)
            .sorted(Comparator.comparingLong(Changes.Event::kept).thenComparing(event -> event.list().id).thenComparingLong(Changes.Event::n)).toList();
        waiting = new ArrayList<>(waiting.stream().filter(event -> event.kept() > known).toList());
        return ready.isEmpty() ? null : ready.stream().map(this::record).toList();
    }

    /** It is asked again in a while, for as long as it takes. */
    private RetriableException away(IOException why) throws InterruptedException {
        Thread.sleep(interval);
        return new RetriableException("the bucket cannot be read", why);
    }

    /** `loan.returned` in the application `library` is told of a `library.loan`: the router names the topic after that. The time of the message is when
     *  it happened. */
    private SourceRecord record(Changes.Event event) {
        Struct row = new Struct(ROW).put("id", event.id()).put("aggregatetype", event.application() + "." + event.kind().split("\\.", 2)[0]).put("aggregateid", event.key()).put("type", event.kind())
            .put("payload", event.data()).put("component", event.by());
        Struct change = new Struct(CHANGE).put("after", row).put("op", "c").put("ts_ms", event.at());
        return new SourceRecord(Map.of("list", event.list().id), Map.of("n", event.n(), "id", event.id()), "appd.events", null, null, null, CHANGE, change);
    }

    @Override
    public void stop() {
        readers.shutdownNow();
        for (Changes list : lists.values()) {
            try {
                list.close();
            } catch (IOException e) {
                LOG.debug("a copy could not be closed", e);
            }
        }
    }

    @Override
    public String version() {
        return "1";
    }
}
