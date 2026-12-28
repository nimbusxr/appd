package appd.events;

import java.util.List;
import java.util.Map;
import org.apache.kafka.common.config.ConfigDef;
import org.apache.kafka.common.config.ConfigDef.Importance;
import org.apache.kafka.common.config.ConfigDef.Type;
import org.apache.kafka.connect.connector.Task;
import org.apache.kafka.connect.source.SourceConnector;

/** What the components of appd's applications said happened, read from the log that workerd writes into the bucket. */
public final class EventsConnector extends SourceConnector {
    static final ConfigDef CONFIG = new ConfigDef()
        .define("applications", Type.LIST, List.of(), Importance.HIGH, "The applications whose events these are, by their names in appd. None: all that are in the bucket")
        .define("bucket.endpoint", Type.STRING, Importance.HIGH, "Where the bucket is, as https://s3.eu-west-1.amazonaws.com")
        .define("bucket.name", Type.STRING, Importance.HIGH, "The bucket that appd has")
        .define("bucket.prefix", Type.STRING, "appd/", Importance.LOW, "What the names of appd's files in it begin with")
        .define("bucket.region", Type.STRING, "us-east-1", Importance.MEDIUM, "The region it is in")
        .define("bucket.access.key.id", Type.STRING, Importance.HIGH, "A key that may list the bucket and read it, and nothing else")
        .define("bucket.secret.access.key", Type.PASSWORD, Importance.HIGH, "And its secret")
        .define("poll.interval.ms", Type.LONG, 1000L, ConfigDef.Range.atLeast(100), Importance.LOW, "How often it looks. Each time it asks the bucket for one list, and for more only where something is new");

    private Map<String, String> settings;

    @Override
    public void start(Map<String, String> settings) {
        this.settings = settings;
    }

    @Override
    public Class<? extends Task> taskClass() {
        return EventsTask.class;
    }

    /** One: what happened to one thing may be in any of the lists, and is to be told in its order. */
    @Override
    public List<Map<String, String>> taskConfigs(int most) {
        return List.of(settings);
    }

    @Override
    public void stop() {}

    @Override
    public ConfigDef config() {
        return CONFIG;
    }

    @Override
    public String version() {
        return "1";
    }
}
