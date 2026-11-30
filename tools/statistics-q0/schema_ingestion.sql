-- Q-S04/Q-S05 schema 1.6 / representation 2 / evaluator 1: SYNTHETIC INGESTION.
-- New literal DDL for an owned in-memory fixture. No production storage ABI.
CREATE TABLE q_meta (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    history_id BLOB NOT NULL UNIQUE CHECK (length(history_id) = 16),
    schema_major INTEGER NOT NULL CHECK (schema_major = 1),
    schema_minor INTEGER NOT NULL CHECK (schema_minor = 6),
    last_commit_seq INTEGER NOT NULL CHECK (last_commit_seq >= 0)
) STRICT;

CREATE TABLE producer_frontier (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    producer_id BLOB NOT NULL UNIQUE CHECK (length(producer_id) = 16),
    state INTEGER NOT NULL CHECK (state = 1), -- open; rotation is a later slice
    committed_through_seq INTEGER NOT NULL CHECK (committed_through_seq >= 0),
    last_batch_id BLOB CHECK (length(last_batch_id) = 16),
    last_batch_digest BLOB CHECK (length(last_batch_digest) = 32),
    last_commit_seq INTEGER NOT NULL CHECK (last_commit_seq >= 0),
    CHECK ((last_commit_seq = 0 AND committed_through_seq = 0
            AND last_batch_id IS NULL AND last_batch_digest IS NULL)
        OR (last_commit_seq > 0 AND committed_through_seq > 0
            AND last_batch_id IS NOT NULL AND last_batch_digest IS NOT NULL))
) STRICT;

CREATE TABLE batch_receipt (
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    batch_id BLOB NOT NULL CHECK (length(batch_id) = 16),
    first_input_seq INTEGER NOT NULL CHECK (first_input_seq > 0),
    last_input_seq INTEGER NOT NULL CHECK (last_input_seq >= first_input_seq),
    content_digest BLOB NOT NULL CHECK (length(content_digest) = 32),
    commit_seq INTEGER NOT NULL UNIQUE CHECK (commit_seq > 0),
    PRIMARY KEY (producer_id, batch_id)
) STRICT;

CREATE TABLE source_snapshot (
    history_id BLOB NOT NULL REFERENCES q_meta(history_id) ON DELETE RESTRICT,
    source_id INTEGER NOT NULL CHECK (source_id > 0),
    definition_namespace TEXT NOT NULL CHECK (length(CAST(definition_namespace AS BLOB)) BETWEEN 1 AND 128),
    logical_source TEXT NOT NULL CHECK (length(CAST(logical_source AS BLOB)) BETWEEN 1 AND 128),
    endpoint_id TEXT NOT NULL CHECK (length(CAST(endpoint_id AS BLOB)) BETWEEN 1 AND 128),
    definition_digest BLOB NOT NULL CHECK (length(definition_digest) = 32),
    label TEXT NOT NULL CHECK (length(CAST(label AS BLOB)) <= 128),
    PRIMARY KEY (history_id, source_id),
    UNIQUE (history_id, definition_namespace, logical_source, endpoint_id, definition_digest)
) STRICT;

CREATE TABLE aggregate_context (
    history_id BLOB NOT NULL,
    context_id INTEGER NOT NULL CHECK (context_id > 0),
    source_id INTEGER NOT NULL CHECK (source_id > 0),
    scope INTEGER NOT NULL CHECK (scope IN (1, 2)), -- coverage, transport
    evaluator_revision INTEGER NOT NULL CHECK (evaluator_revision = 1),
    network_id BLOB NOT NULL CHECK (length(network_id) = 16),
    path_kind INTEGER NOT NULL CHECK (path_kind IN (0, 1, 2)),
    address_family INTEGER NOT NULL CHECK (address_family IN (0, 4, 6)),
    remote_address BLOB,
    remote_port INTEGER,
    peer_presence INTEGER NOT NULL CHECK (peer_presence IN (0, 1)),
    protocol_profile_digest BLOB NOT NULL CHECK (length(protocol_profile_digest) = 32),
    clock_segment_id BLOB NOT NULL CHECK (length(clock_segment_id) = 16),
    metric_frame BLOB NOT NULL CHECK (length(metric_frame) = 32),
    PRIMARY KEY (history_id, context_id),
    UNIQUE (history_id, source_id, scope, evaluator_revision, network_id,
            path_kind, address_family, remote_address, remote_port, peer_presence,
            protocol_profile_digest, clock_segment_id, metric_frame),
    CHECK ((peer_presence = 0 AND address_family = 0 AND remote_address IS NULL AND remote_port IS NULL)
        OR (peer_presence = 1 AND remote_address IS NOT NULL AND remote_port IS NOT NULL
            AND remote_port BETWEEN 1 AND 65535
            AND ((address_family = 4 AND length(remote_address) = 4)
                OR (address_family = 6 AND length(remote_address) = 16)))),
    FOREIGN KEY (history_id, source_id) REFERENCES source_snapshot(history_id, source_id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE quality_bucket (
    history_id BLOB NOT NULL,
    bucket_id INTEGER NOT NULL CHECK (bucket_id > 0),
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    coverage_context_id INTEGER NOT NULL CHECK (coverage_context_id > 0),
    first_input_seq INTEGER NOT NULL CHECK (first_input_seq > 0),
    last_input_seq INTEGER NOT NULL CHECK (last_input_seq >= first_input_seq),
    cohort_start_ns INTEGER NOT NULL CHECK (cohort_start_ns >= 0),
    cohort_end_ns INTEGER NOT NULL CHECK (cohort_end_ns > cohort_start_ns),
    last_observation_ns INTEGER CHECK (last_observation_ns >= 0),
    coverage_state INTEGER NOT NULL CHECK (coverage_state IN (1, 2, 3)), -- complete, incomplete, unknown
    last_commit_seq INTEGER NOT NULL CHECK (last_commit_seq > 0),
    PRIMARY KEY (history_id, bucket_id),
    UNIQUE (history_id, coverage_context_id, cohort_start_ns, cohort_end_ns),
    UNIQUE (history_id, last_commit_seq),
    FOREIGN KEY (history_id, coverage_context_id) REFERENCES aggregate_context(history_id, context_id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE metric_summary (
    history_id BLOB NOT NULL,
    bucket_id INTEGER NOT NULL,
    metric_id INTEGER NOT NULL CHECK (metric_id = 1), -- fixture RTT ns
    metric_context_id INTEGER NOT NULL,
    population_count INTEGER NOT NULL CHECK (population_count BETWEEN 1 AND 32),
    valid_count INTEGER NOT NULL CHECK (valid_count BETWEEN 0 AND population_count),
    min_ns INTEGER, max_ns INTEGER, anchor_ns INTEGER,
    mean_delta_ns REAL, m2_ns2 REAL,
    representation_revision INTEGER NOT NULL CHECK (representation_revision = 2),
    value_state INTEGER NOT NULL CHECK (value_state IN (0, 1, 2)), -- empty, available, unavailable
    PRIMARY KEY (history_id, bucket_id, metric_id, metric_context_id),
    FOREIGN KEY (history_id, bucket_id) REFERENCES quality_bucket(history_id, bucket_id) ON DELETE RESTRICT,
    FOREIGN KEY (history_id, metric_context_id) REFERENCES aggregate_context(history_id, context_id) ON DELETE RESTRICT,
    CHECK (
        (value_state IN (0, 2) AND min_ns IS NULL AND max_ns IS NULL AND anchor_ns IS NULL
            AND mean_delta_ns IS NULL AND m2_ns2 IS NULL
            AND ((value_state = 2 AND valid_count > 1) OR (value_state = 0 AND valid_count = 0)))
        OR
        (value_state = 1 AND valid_count BETWEEN 1 AND 184 AND min_ns IS NOT NULL AND max_ns IS NOT NULL
            AND anchor_ns IS NOT NULL AND mean_delta_ns IS NOT NULL AND m2_ns2 IS NOT NULL
            AND min_ns >= 0 AND max_ns >= min_ns AND max_ns - min_ns <= 1649
            AND min_ns = anchor_ns
            AND mean_delta_ns BETWEEN 0.0 AND 1649.0
            AND m2_ns2 BETWEEN 0.0 AND 125083246.0
            AND (valid_count > 1 OR (min_ns = max_ns AND mean_delta_ns = 0.0 AND m2_ns2 = 0.0)))
    )
) STRICT;

CREATE TABLE metric_absence_count (
    history_id BLOB NOT NULL,
    bucket_id INTEGER NOT NULL,
    metric_id INTEGER NOT NULL,
    metric_context_id INTEGER NOT NULL,
    reason INTEGER NOT NULL CHECK (reason IN (1, 2, 3, 4, 5, 6, 7)),
    count INTEGER NOT NULL CHECK (count > 0),
    PRIMARY KEY (history_id, bucket_id, metric_id, metric_context_id, reason),
    FOREIGN KEY (history_id, bucket_id, metric_id, metric_context_id)
        REFERENCES metric_summary(history_id, bucket_id, metric_id, metric_context_id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE diagnostic_event (
    history_id BLOB NOT NULL,
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    event_seq INTEGER NOT NULL CHECK (event_seq > 0),
    context_id INTEGER NOT NULL CHECK (context_id > 0),
    event_kind INTEGER NOT NULL CHECK (event_kind = 1), -- assessment summary
    reason INTEGER NOT NULL CHECK (reason = 1), -- insufficient evidence
    event_ns INTEGER NOT NULL CHECK (event_ns >= 0),
    clock_segment_id BLOB NOT NULL CHECK (length(clock_segment_id) = 16),
    clock_kind INTEGER NOT NULL CHECK (clock_kind = 1), -- fixture monotonic
    recorded_commit_seq INTEGER NOT NULL CHECK (recorded_commit_seq > 0),
    evaluated_commit_seq INTEGER CHECK (evaluated_commit_seq > 0 AND evaluated_commit_seq < recorded_commit_seq),
    reconstruction_state INTEGER NOT NULL CHECK (reconstruction_state = 1), -- summary only
    PRIMARY KEY (history_id, producer_id, event_seq),
    FOREIGN KEY (history_id, context_id) REFERENCES aggregate_context(history_id, context_id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE coverage_gap (
    gap_id INTEGER PRIMARY KEY CHECK (gap_id > 0),
    history_id BLOB NOT NULL,
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    context_id INTEGER NOT NULL CHECK (context_id > 0),
    first_seq INTEGER CHECK (first_seq IS NULL OR first_seq > 0),
    last_seq INTEGER CHECK (last_seq IS NULL OR last_seq >= first_seq),
    first_ns INTEGER NOT NULL CHECK (first_ns >= 0),
    last_ns INTEGER NOT NULL CHECK (last_ns > first_ns), -- exclusive bound
    count INTEGER,
    count_state TEXT NOT NULL CHECK (count_state IN ('exact', 'lower-bound', 'unknown')),
    reason TEXT NOT NULL CHECK (reason = 'storage-loss'),
    first_commit_seq INTEGER NOT NULL CHECK (first_commit_seq = gap_id),
    last_commit_seq INTEGER NOT NULL CHECK (last_commit_seq = first_commit_seq),
    precision TEXT NOT NULL CHECK (precision IN ('exact', 'coalesced')),
    is_loss_only INTEGER NOT NULL CHECK (is_loss_only IN (0, 1)),
    CHECK ((count_state = 'unknown' AND count IS NULL)
        OR (count_state IN ('exact', 'lower-bound') AND count IS NOT NULL AND count > 0)),
    CHECK ((first_seq IS NULL AND last_seq IS NULL)
        OR (first_seq IS NOT NULL AND last_seq IS NOT NULL
            AND count_state = 'exact' AND precision = 'exact'
            AND count BETWEEN 1 AND 32 AND last_seq - first_seq = count - 1)),
    CHECK (is_loss_only = 0 OR first_seq IS NOT NULL),
    FOREIGN KEY (history_id, context_id) REFERENCES aggregate_context(history_id, context_id) ON DELETE RESTRICT
) STRICT;

CREATE INDEX event_context_recording ON diagnostic_event(
    history_id, context_id, recorded_commit_seq DESC, producer_id, event_seq);
CREATE INDEX context_source ON aggregate_context(history_id, source_id, scope, context_id);
CREATE INDEX bucket_context ON quality_bucket(history_id, coverage_context_id, last_commit_seq DESC, bucket_id);
CREATE INDEX metric_context ON metric_summary(history_id, metric_context_id);
