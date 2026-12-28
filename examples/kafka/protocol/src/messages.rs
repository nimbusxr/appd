//! The messages of Kafka's protocol that this application uses, in the notation of `codec.rs`, with Kafka's own names. They are taken from
//! Kafka's descriptions of them (version 4.4, clients/src/main/resources/common/message), each in one version that brokers of the
//! last years have too.
use crate::codec::{fields, Field};

pub(crate) struct Message { pub name: &'static str, pub key: i16, pub version: i16, pub changes: bool, pub asked: &'static str, pub told: &'static str }
impl Message {
    pub fn of(name: &str) -> Option<&'static Message> { MESSAGES.iter().find(|m| m.name == name) }
    /// Nearly all are written the newer way.
    pub fn compact(&self) -> bool { !matches!(self.name, "OffsetDelete" | "SaslHandshake" | "SaslAuthenticate") }
    pub fn asked(&self) -> Vec<Field> { fields(self.asked) }
    pub fn told(&self) -> Vec<Field> { fields(self.told) }
}

const fn look(name: &'static str, key: i16, version: i16, asked: &'static str, told: &'static str) -> Message { Message { name, key, version, changes: false, asked, told } }
const fn change(name: &'static str, key: i16, version: i16, asked: &'static str, told: &'static str) -> Message { Message { name, key, version, changes: true, asked, told } }

const MESSAGES: &[Message] = &[
    change("Produce", 0, 9,
        "transactionalId:text?=null acks:i16 timeoutMs:i32 topicData:[{name:text partitionData:[{index:i32 records:records?}]}]",
        "responses:[{name:text partitionResponses:[{index:i32 errorCode:i16 baseOffset:i64 logAppendTimeMs:i64=-1 logStartOffset:i64=-1 recordErrors:[{batchIndex:i32 batchIndexErrorMessage:text?=null}] errorMessage:text?=null}]}] throttleTimeMs:i32"),
    look("Fetch", 1, 12,
        "#0 clusterId:text?=null replicaId:i32=-1 maxWaitMs:i32 minBytes:i32 maxBytes:i32=2147483647 isolationLevel:i8 sessionId:i32 sessionEpoch:i32=-1 topics:[{topic:text partitions:[{partition:i32 currentLeaderEpoch:i32=-1 fetchOffset:i64 lastFetchedEpoch:i32=-1 logStartOffset:i64=-1 partitionMaxBytes:i32}]}] forgottenTopicsData:[{topic:text partitions:[i32]}] rackId:text",
        "throttleTimeMs:i32 errorCode:i16 sessionId:i32 responses:[{topic:text partitions:[{partitionIndex:i32 errorCode:i16 highWatermark:i64 lastStableOffset:i64=-1 logStartOffset:i64=-1 #0 divergingEpoch:{epoch:i32=-1 endOffset:i64=-1} #1 currentLeader:{leaderId:i32=-1 leaderEpoch:i32=-1} #2 snapshotId:{endOffset:i64=-1 epoch:i32=-1} abortedTransactions:[{producerId:i64 firstOffset:i64}]? preferredReadReplica:i32=-1 records:records?}]}]"),
    look("ListOffsets", 2, 7,
        "replicaId:i32 isolationLevel:i8 topics:[{name:text partitions:[{partitionIndex:i32 currentLeaderEpoch:i32=-1 timestamp:i64}]}]",
        "throttleTimeMs:i32 topics:[{name:text partitions:[{partitionIndex:i32 errorCode:i16 timestamp:i64=-1 offset:i64=-1 leaderEpoch:i32=-1}]}]"),
    // (Kafka takes `allowAutoTopicCreation` to be true where it is not said, and then whoever asks about a topic that is not there makes it. Nobody here may do that by looking.)
    look("Metadata", 3, 12,
        "topics:[{topicId:uuid name:text?}]? allowAutoTopicCreation:bool=false includeTopicAuthorizedOperations:bool",
        "throttleTimeMs:i32 brokers:[{nodeId:i32 host:text port:i32 rack:text?=null}] clusterId:text?=null controllerId:i32=-1 topics:[{errorCode:i16 name:text? topicId:uuid isInternal:bool partitions:[{errorCode:i16 partitionIndex:i32 leaderId:i32 leaderEpoch:i32=-1 replicaNodes:[i32] isrNodes:[i32] offlineReplicas:[i32]}] topicAuthorizedOperations:i32=-2147483648}]"),
    change("OffsetCommit", 8, 8,
        "groupId:text generationIdOrMemberEpoch:i32=-1 memberId:text groupInstanceId:text?=null topics:[{name:text partitions:[{partitionIndex:i32 committedOffset:i64 committedLeaderEpoch:i32=-1 committedMetadata:text?}]}]",
        "throttleTimeMs:i32 topics:[{name:text partitions:[{partitionIndex:i32 errorCode:i16}]}]"),
    look("OffsetFetch", 9, 8,
        "groups:[{groupId:text topics:[{name:text partitionIndexes:[i32]}]?}] requireStable:bool",
        "throttleTimeMs:i32 groups:[{groupId:text topics:[{name:text partitions:[{partitionIndex:i32 committedOffset:i64 committedLeaderEpoch:i32=-1 metadata:text? errorCode:i16}]}] errorCode:i16}]"),
    look("FindCoordinator", 10, 4,
        "keyType:i8 coordinatorKeys:[text]",
        "throttleTimeMs:i32 coordinators:[{key:text nodeId:i32 host:text port:i32 errorCode:i16 errorMessage:text?}]"),
    look("DescribeGroups", 15, 5,
        "groups:[text] includeAuthorizedOperations:bool",
        "throttleTimeMs:i32 groups:[{errorCode:i16 groupId:text groupState:text protocolType:text protocolData:text members:[{memberId:text groupInstanceId:text?=null clientId:text clientHost:text memberMetadata:<version:i16 topics:[text]> memberAssignment:<version:i16 topics:[{topic:text partitions:[i32]}]>}] authorizedOperations:i32=-2147483648}]"),
    look("ListGroups", 16, 5,
        "statesFilter:[text] typesFilter:[text]",
        "throttleTimeMs:i32 errorCode:i16 groups:[{groupId:text protocolType:text groupState:text groupType:text}]"),
    look("SaslHandshake", 17, 1,
        "mechanism:text",
        "errorCode:i16 mechanisms:[text]"),
    look("ApiVersions", 18, 4,
        "clientSoftwareName:text clientSoftwareVersion:text",
        "errorCode:i16 apiKeys:[{apiKey:i16 minVersion:i16 maxVersion:i16}] throttleTimeMs:i32 #0 supportedFeatures:[{name:text minVersion:i16 maxVersion:i16}] #1 finalizedFeaturesEpoch:i64=-1 #2 finalizedFeatures:[{name:text maxVersionLevel:i16 minVersionLevel:i16}] #3 zkMigrationReady:bool"),
    change("CreateTopics", 19, 7,
        "topics:[{name:text numPartitions:i32 replicationFactor:i16 assignments:[{partitionIndex:i32 brokerIds:[i32]}] configs:[{name:text value:text?}]}] timeoutMs:i32=60000 validateOnly:bool",
        "throttleTimeMs:i32 topics:[{name:text topicId:uuid errorCode:i16 errorMessage:text? #0 topicConfigErrorCode:i16 numPartitions:i32=-1 replicationFactor:i16=-1 configs:[{name:text value:text? readOnly:bool configSource:i8=-1 isSensitive:bool}]?}]"),
    change("DeleteTopics", 20, 6,
        "topics:[{name:text?=null topicId:uuid}] timeoutMs:i32",
        "throttleTimeMs:i32 responses:[{name:text? topicId:uuid errorCode:i16 errorMessage:text?=null}]"),
    change("DeleteRecords", 21, 2,
        "topics:[{name:text partitions:[{partitionIndex:i32 offset:i64}]}] timeoutMs:i32",
        "throttleTimeMs:i32 topics:[{name:text partitions:[{partitionIndex:i32 lowWatermark:i64 errorCode:i16}]}]"),
    // (It changes nothing that anybody sees: the broker hands out a number.)
    look("InitProducerId", 22, 4,
        "transactionalId:text?=null transactionTimeoutMs:i32 producerId:i64=-1 producerEpoch:i16=-1",
        "throttleTimeMs:i32 errorCode:i16 producerId:i64=-1 producerEpoch:i16"),
    look("DescribeAcls", 29, 3,
        "resourceTypeFilter:i8 resourceNameFilter:text? patternTypeFilter:i8=3 principalFilter:text? hostFilter:text? operation:i8 permissionType:i8",
        "throttleTimeMs:i32 errorCode:i16 errorMessage:text? resources:[{resourceType:i8 resourceName:text patternType:i8=3 acls:[{principal:text host:text operation:i8 permissionType:i8}]}]"),
    change("CreateAcls", 30, 3,
        "creations:[{resourceType:i8 resourceName:text resourcePatternType:i8=3 principal:text host:text operation:i8 permissionType:i8}]",
        "throttleTimeMs:i32 results:[{errorCode:i16 errorMessage:text?}]"),
    change("DeleteAcls", 31, 3,
        "filters:[{resourceTypeFilter:i8 resourceNameFilter:text? patternTypeFilter:i8=3 principalFilter:text? hostFilter:text? operation:i8 permissionType:i8}]",
        "throttleTimeMs:i32 filterResults:[{errorCode:i16 errorMessage:text? matchingAcls:[{errorCode:i16 errorMessage:text? resourceType:i8 resourceName:text patternType:i8=3 principal:text host:text operation:i8 permissionType:i8}]}]"),
    look("DescribeConfigs", 32, 4,
        "resources:[{resourceType:i8 resourceName:text configurationKeys:[text]?}] includeSynonyms:bool includeDocumentation:bool",
        "throttleTimeMs:i32 results:[{errorCode:i16 errorMessage:text? resourceType:i8 resourceName:text configs:[{name:text value:text? readOnly:bool configSource:i8=-1 isSensitive:bool synonyms:[{name:text value:text? source:i8}] configType:i8 documentation:text?}]}]"),
    look("DescribeLogDirs", 35, 4,
        "topics:[{topic:text partitions:[i32]}]?",
        "throttleTimeMs:i32 errorCode:i16 results:[{errorCode:i16 logDir:text topics:[{name:text partitions:[{partitionIndex:i32 partitionSize:i64 offsetLag:i64 isFutureKey:bool}]}] totalBytes:i64=-1 usableBytes:i64=-1}]"),
    // (Where the password itself is said, this is what the host writes: `plain` in framework/core/src/passwords.rs.)
    look("SaslAuthenticate", 36, 1,
        "authBytes:bytes",
        "errorCode:i16 errorMessage:text? authBytes:bytes sessionLifetimeMs:i64"),
    change("CreatePartitions", 37, 3,
        "topics:[{name:text count:i32 assignments:[{brokerIds:[i32]}]?}] timeoutMs:i32 validateOnly:bool",
        "throttleTimeMs:i32 results:[{name:text errorCode:i16 errorMessage:text?=null}]"),
    change("DeleteGroups", 42, 2,
        "groupsNames:[text]",
        "throttleTimeMs:i32 results:[{groupId:text errorCode:i16}]"),
    change("IncrementalAlterConfigs", 44, 1,
        "resources:[{resourceType:i8 resourceName:text configs:[{name:text configOperation:i8 value:text?}]}] validateOnly:bool",
        "throttleTimeMs:i32 responses:[{errorCode:i16 errorMessage:text? resourceType:i8 resourceName:text}]"),
    change("OffsetDelete", 47, 0,
        "groupId:text topics:[{name:text partitions:[{partitionIndex:i32}]}]",
        "errorCode:i16 throttleTimeMs:i32 topics:[{name:text partitions:[{partitionIndex:i32 errorCode:i16}]}]"),
    look("DescribeQuorum", 55, 2,
        "topics:[{topicName:text partitions:[{partitionIndex:i32}]}]",
        "errorCode:i16 errorMessage:text? topics:[{topicName:text partitions:[{partitionIndex:i32 errorCode:i16 errorMessage:text? leaderId:i32 leaderEpoch:i32 highWatermark:i64 currentVoters:[{replicaId:i32 replicaDirectoryId:uuid logEndOffset:i64 lastFetchTimestamp:i64=-1 lastCaughtUpTimestamp:i64=-1}] observers:[{replicaId:i32 replicaDirectoryId:uuid logEndOffset:i64 lastFetchTimestamp:i64=-1 lastCaughtUpTimestamp:i64=-1}]}]}] nodes:[{nodeId:i32 listeners:[{name:text host:text port:u16}]}]"),
    look("ConsumerGroupDescribe", 69, 1,
        "groupIds:[text] includeAuthorizedOperations:bool",
        "throttleTimeMs:i32 groups:[{errorCode:i16 errorMessage:text?=null groupId:text groupState:text groupEpoch:i32 assignmentEpoch:i32 assignorName:text members:[{memberId:text instanceId:text?=null rackId:text?=null memberEpoch:i32 clientId:text clientHost:text subscribedTopicNames:[text] subscribedTopicRegex:text?=null assignment:{topicPartitions:[{topicId:uuid topicName:text partitions:[i32]}]} targetAssignment:{topicPartitions:[{topicId:uuid topicName:text partitions:[i32]}]} memberType:i8=-1}] authorizedOperations:i32=-2147483648}]"),
    look("ShareGroupDescribe", 77, 1,
        "groupIds:[text] includeAuthorizedOperations:bool",
        "throttleTimeMs:i32 groups:[{errorCode:i16 errorMessage:text?=null groupId:text groupState:text groupEpoch:i32 assignmentEpoch:i32 assignorName:text members:[{memberId:text rackId:text?=null memberEpoch:i32 clientId:text clientHost:text subscribedTopicNames:[text] assignment:{topicPartitions:[{topicId:uuid topicName:text partitions:[i32]}]}}] authorizedOperations:i32=-2147483648}]"),
    look("DescribeShareGroupOffsets", 90, 1,
        "groups:[{groupId:text topics:[{topicName:text partitions:[i32]}]?}]",
        "throttleTimeMs:i32 groups:[{groupId:text topics:[{topicName:text topicId:uuid partitions:[{partitionIndex:i32 startOffset:i64 leaderEpoch:i32 lag:i64=-1 errorCode:i16 errorMessage:text?=null}]}] errorCode:i16 errorMessage:text?=null}]"),
    change("AlterShareGroupOffsets", 91, 0,
        "groupId:text topics:[{topicName:text partitions:[{partitionIndex:i32 startOffset:i64}]}]",
        "throttleTimeMs:i32 errorCode:i16 errorMessage:text?=null responses:[{topicName:text topicId:uuid partitions:[{partitionIndex:i32 errorCode:i16 errorMessage:text?=null}]}]"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::Writer;

    #[test]
    fn whoever_looks_for_a_topic_does_not_make_it() {
        let mut to = Writer { out: vec![], compact: true };
        to.fields(&Message::of("Metadata").unwrap().asked(), &appd::json!({ "topics": [{ "name": "no" }] }));
        // One topic: without an id, by its name. Then twice no: do not make it, and nothing about who may do what.
        assert_eq!(to.out, [&[2u8][..], &[0; 16], &[3, b'n', b'o', 0], &[0, 0], &[0]].concat());
    }
}
