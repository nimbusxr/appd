//! What Kafka's error numbers mean, for whoever reads it on a screen.

/// The number, Kafka's own name for it, the status it is answered with here, and a sentence. The others are said by their number.
const ERRORS: &[(i64, &str, u16, &str)] = &[
    (-1, "UNKNOWN_SERVER_ERROR", 502, "The broker ran into an error of its own: its log says which"),
    (1, "OFFSET_OUT_OF_RANGE", 404, "There is nothing at this offset: it was deleted, or not written yet"),
    (3, "UNKNOWN_TOPIC_OR_PARTITION", 404, "There is no such topic or partition"),
    (5, "LEADER_NOT_AVAILABLE", 503, "The partition has no leader right now"),
    (6, "NOT_LEADER_OR_FOLLOWER", 503, "The partition has another leader by now: ask again"),
    (7, "REQUEST_TIMED_OUT", 504, "Kafka did not finish this in time. It may have been done all the same"),
    (10, "MESSAGE_TOO_LARGE", 422, "The message is larger than the topic takes"),
    (14, "COORDINATOR_LOAD_IN_PROGRESS", 503, "The broker that looks after this group is just taking it over: ask again"),
    (15, "COORDINATOR_NOT_AVAILABLE", 503, "Nobody looks after this group right now: ask again"),
    (16, "NOT_COORDINATOR", 503, "Another broker looks after this group by now: ask again"),
    (17, "INVALID_TOPIC_EXCEPTION", 422, "A topic cannot have this name"),
    (19, "NOT_ENOUGH_REPLICAS", 503, "Too few copies are up to date to take this in"),
    (20, "NOT_ENOUGH_REPLICAS_AFTER_APPEND", 503, "It was written, but on too few brokers"),
    (22, "ILLEGAL_GENERATION", 409, "The group has changed meanwhile"),
    (24, "INVALID_GROUP_ID", 422, "A group cannot have this name"),
    (25, "UNKNOWN_MEMBER_ID", 409, "The group has members. Stop them first: Kafka moves only groups that nobody is in"),
    (27, "REBALANCE_IN_PROGRESS", 409, "The group is rebalancing"),
    (29, "TOPIC_AUTHORIZATION_FAILED", 403, "Kafka does not let this application do that with this topic"),
    (30, "GROUP_AUTHORIZATION_FAILED", 403, "Kafka does not let this application do that with this group"),
    (31, "CLUSTER_AUTHORIZATION_FAILED", 403, "Kafka does not let this application do that with the cluster"),
    (35, "UNSUPPORTED_VERSION", 502, "This cluster runs a Kafka that does not know this yet"),
    (36, "TOPIC_ALREADY_EXISTS", 409, "There is a topic with this name"),
    (37, "INVALID_PARTITIONS", 422, "It cannot have this many partitions"),
    (38, "INVALID_REPLICATION_FACTOR", 422, "There cannot be this many copies: the cluster has fewer brokers"),
    (40, "INVALID_CONFIG", 422, "Kafka does not take this setting"),
    (41, "NOT_CONTROLLER", 503, "Another broker is the controller by now: ask again"),
    (42, "INVALID_REQUEST", 422, "Kafka does not take this"),
    (44, "POLICY_VIOLATION", 403, "The cluster has a rule against this"),
    (54, "SECURITY_DISABLED", 409, "The cluster checks nobody: it has no authorizer"),
    (57, "LOG_DIR_NOT_FOUND", 502, "The broker has no such folder"),
    (56, "KAFKA_STORAGE_ERROR", 502, "The broker cannot read or write its disk"),
    (58, "SASL_AUTHENTICATION_FAILED", 502, "Kafka did not accept how this application signs in"),
    (60, "REASSIGNMENT_IN_PROGRESS", 409, "The topic's partitions are being moved to other brokers"),
    (68, "NON_EMPTY_GROUP", 409, "The group has members. Stop them first"),
    (69, "GROUP_ID_NOT_FOUND", 404, "There is no such group"),
    (73, "TOPIC_DELETION_DISABLED", 403, "Nobody can delete topics in this cluster"),
    (86, "GROUP_SUBSCRIBED_TO_TOPIC", 409, "The group reads this topic right now"),
    (87, "INVALID_RECORD", 422, "The topic does not take this message: one that is compacted needs a key"),
    (89, "THROTTLING_QUOTA_EXCEEDED", 503, "The cluster takes no more changes right now: ask again"),
    (100, "UNKNOWN_TOPIC_ID", 404, "There is no such topic"),
];

/// `message`: what Kafka said about it itself, if it did.
pub fn error(code: &appd::Value, message: &appd::Value) -> Option<appd::Error> {
    let code = appd::int(code);
    if code == 0 { return None; }
    let known = ERRORS.iter().find(|e| e.0 == code);
    let said = appd::text(message);
    Some(match known {
        Some((_, name, status, sentence)) => appd::Error::status(*status, if said.is_empty() || said == *sentence { format!("{sentence} ({name})") } else { format!("{sentence}. Kafka says: {said}") }),
        None => appd::Error::status(502, format!("Kafka refused it with its error {code}{}", if said.is_empty() { said } else { format!(": {said}") })),
    })
}

/// An error as one component tells it to another in its answer: a broker that cannot be reached is no reason to say nothing of the others.
pub(crate) fn refusal(no: &appd::Value) -> appd::Error {
    appd::Error { status: no["status"].as_u64().map(|status| status as u16), why: (no["unasked"] == true).then(|| UNASKED.into()), ..appd::Error::new(appd::text(&no["message"])) }
}
/// The other way round: as it is handed on in the place of an answer.
pub fn no(e: &appd::Error) -> appd::Value { appd::json!({ "refused": { "status": e.status, "message": e.message, "unasked": e.why.as_deref() == Some(UNASKED) } }) }
/// The reason of an error where nobody was asked anything: there was no connection. So nothing was done either.
pub const UNASKED: &str = "UNASKED";

/// Everything that went wrong in an answer, wherever it says so: Kafka answers for each topic and each partition by itself. No number: the broker did not answer.
fn wrong(answer: &appd::Value) -> Vec<(Option<i64>, appd::Error)> {
    match answer {
        appd::Value::Array(all) => all.iter().flat_map(wrong).collect(),
        appd::Value::Object(all) => {
            if let Some(no) = all.get("refused") { return vec![(None, refusal(no))]; }
            let code = all.get("errorCode").unwrap_or(&appd::Value::Null);
            match error(code, all.get("errorMessage").unwrap_or(&appd::Value::Null)) { Some(e) => vec![(Some(appd::int(code)), e)], None => all.values().flat_map(wrong).collect() }
        }
        _ => vec![],
    }
}
/// The first thing that went wrong.
pub fn fault(answer: &appd::Value) -> Option<appd::Error> { wrong(answer).into_iter().next().map(|(_, e)| e) }

/// What became of something that was to be changed.
pub enum Went {
    Done,
    /// It was not done, and asking again is of no use.
    Not(appd::Error),
    /// It was not done yet: another broker has to be asked, or the same one in a moment.
    Later(appd::Error),
    /// It may have been done, or not: there was no answer.
    Unsure(appd::Error),
}

/// What Kafka says where the thing it is asked for a second time was done the first time.
const ALREADY: [(&str, i64); 6] = [("CreateTopics", 36), ("CreatePartitions", 37), ("DeleteTopics", 3), ("DeleteTopics", 100), ("DeleteGroups", 69), ("OffsetDelete", 69)];

/// `message`: what was asked. `again`: it was asked before, and nobody knows whether it was done.
pub fn went(message: &str, answer: &appd::Value, again: bool) -> Went {
    let mut went = Went::Done;
    // (What a system answers over HTTP may have any word in it.)
    let wrong = if message.starts_with("HTTP ") { answer.get("refused").map(|no| (None, refusal(no))).into_iter().collect() } else { wrong(answer) };
    for (code, e) in wrong {
        match code {
            Some(46) => {} // the messages are there, from the first time (DUPLICATE_SEQUENCE_NUMBER)
            Some(code) if again && ALREADY.contains(&(message, code)) => {}
            None if again && message == "HTTP DELETE" && e.status == Some(404) => {}
            None if again && message == "HTTP POST" && e.status == Some(409) && e.message.ends_with("already exists") => {}
            Some(-1 | 7 | 20) => went = Went::Unsure(e),
            None if !again && e.why.as_deref() == Some(UNASKED) => if !matches!(went, Went::Unsure(_)) { went = Went::Later(e); },
            None if !matches!(e.status, Some(400..=499 | 503)) => went = Went::Unsure(e),
            Some(5 | 6 | 14 | 15 | 16 | 41 | 89) => if !matches!(went, Went::Unsure(_)) { went = Went::Later(e); },
            None if e.status == Some(503) => if !matches!(went, Went::Unsure(_)) { went = Went::Later(e); },
            _ => return Went::Not(e),
        }
    }
    went
}
