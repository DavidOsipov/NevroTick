-- Q-S01/Q-S06 V1 source candidate. Marker 0.1 is deliberately not a storage ABI.
-- Requires separately admitted SQLite settings, typed reads/writes, and Q-family I/O.
-- No B_Q, journal mode, synchronization mode, loss tolerance, or migration is selected.
-- Every identity/reference carries history_id. Cross-row population/meaning checks
-- and quota enforcement belong to an eventual private adapter, not this DDL.

CREATE TABLE q_meta (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    history_id BLOB NOT NULL UNIQUE CHECK (length(history_id) = 16),
    schema_major INTEGER NOT NULL CHECK (schema_major = 0),
    schema_minor INTEGER NOT NULL CHECK (schema_minor = 1),
    last_commit_seq INTEGER NOT NULL CHECK (last_commit_seq >= 0),
    retained_from_commit INTEGER CHECK (retained_from_commit > 0),
    gap_detail_from_commit INTEGER CHECK (gap_detail_from_commit > 0),
    coverage_state INTEGER NOT NULL CHECK (coverage_state IN (0, 1, 2, 3))
) STRICT;

CREATE TABLE producer_frontier (
    history_id BLOB NOT NULL REFERENCES q_meta(history_id) ON DELETE RESTRICT,
    singleton INTEGER NOT NULL CHECK (singleton = 1),
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    state INTEGER NOT NULL CHECK (state IN (1, 2)),
    committed_through_seq INTEGER NOT NULL CHECK (committed_through_seq >= 0),
    last_batch_id BLOB CHECK (last_batch_id IS NULL OR length(last_batch_id) = 16),
    last_batch_digest BLOB CHECK (last_batch_digest IS NULL OR length(last_batch_digest) = 32),
    last_commit_seq INTEGER NOT NULL CHECK (last_commit_seq >= 0),
    PRIMARY KEY (history_id, singleton),
    UNIQUE (history_id, producer_id),
    CHECK ((committed_through_seq = 0 AND last_batch_id IS NULL
                AND last_batch_digest IS NULL AND last_commit_seq = 0)
        OR (committed_through_seq > 0 AND last_batch_id IS NOT NULL
                AND last_batch_digest IS NOT NULL AND last_commit_seq > 0))
) STRICT;

CREATE TABLE batch_receipt (
    history_id BLOB NOT NULL REFERENCES q_meta(history_id) ON DELETE RESTRICT,
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    batch_id BLOB NOT NULL CHECK (length(batch_id) = 16),
    first_input_seq INTEGER NOT NULL CHECK (first_input_seq > 0),
    last_input_seq INTEGER NOT NULL CHECK (last_input_seq >= first_input_seq),
    content_digest BLOB NOT NULL CHECK (length(content_digest) = 32),
    commit_seq INTEGER NOT NULL CHECK (commit_seq > 0),
    PRIMARY KEY (history_id, producer_id, batch_id),
    UNIQUE (history_id, commit_seq)
) STRICT;

CREATE TABLE source_snapshot (
    history_id BLOB NOT NULL REFERENCES q_meta(history_id) ON DELETE RESTRICT,
    source_id INTEGER NOT NULL CHECK (source_id > 0),
    definition_namespace TEXT NOT NULL CHECK (length(CAST(definition_namespace AS BLOB)) BETWEEN 1 AND 128),
    logical_source TEXT NOT NULL CHECK (length(CAST(logical_source AS BLOB)) BETWEEN 1 AND 128),
    endpoint_id TEXT NOT NULL CHECK (length(CAST(endpoint_id AS BLOB)) BETWEEN 1 AND 128),
    definition_digest BLOB NOT NULL CHECK (length(definition_digest) = 32),
    catalogue_digest BLOB CHECK (catalogue_digest IS NULL OR length(catalogue_digest) = 32),
    protocol INTEGER NOT NULL CHECK (protocol IN (1, 2, 3)),
    service_host TEXT NOT NULL CHECK (length(CAST(service_host AS BLOB)) BETWEEN 1 AND 253),
    service_port INTEGER NOT NULL CHECK (service_port BETWEEN 1 AND 65535),
    label TEXT NOT NULL CHECK (length(CAST(label AS BLOB)) <= 128),
    operator_id TEXT CHECK (operator_id IS NULL OR length(CAST(operator_id AS BLOB)) BETWEEN 1 AND 128),
    dependence_id TEXT CHECK (dependence_id IS NULL OR length(CAST(dependence_id AS BLOB)) BETWEEN 1 AND 128),
    region TEXT CHECK (region IS NULL OR length(CAST(region AS BLOB)) BETWEEN 1 AND 128),
    profile_digest BLOB NOT NULL CHECK (length(profile_digest) = 32),
    provenance_kind INTEGER NOT NULL CHECK (provenance_kind IN (1, 2)),
    PRIMARY KEY (history_id, source_id),
    UNIQUE (history_id, definition_namespace, logical_source, endpoint_id, definition_digest)
) STRICT;

CREATE TABLE aggregate_context (
    history_id BLOB NOT NULL,
    context_id INTEGER NOT NULL CHECK (context_id > 0),
    source_id INTEGER NOT NULL CHECK (source_id > 0),
    scope INTEGER NOT NULL CHECK (scope IN (1, 2, 3, 4)),
    compatibility_revision INTEGER NOT NULL CHECK (compatibility_revision > 0),
    evaluator_revision INTEGER NOT NULL CHECK (evaluator_revision > 0),
    network_id BLOB NOT NULL CHECK (length(network_id) = 16),
    path_kind INTEGER NOT NULL CHECK (path_kind IN (0, 1, 2)),
    address_family INTEGER NOT NULL CHECK (address_family IN (0, 4, 6)),
    remote_address BLOB,
    remote_port INTEGER,
    peer_presence INTEGER NOT NULL CHECK (peer_presence IN (0, 1)),
    policy_digest BLOB NOT NULL CHECK (length(policy_digest) = 32),
    protocol_profile_digest BLOB NOT NULL CHECK (length(protocol_profile_digest) = 32),
    clock_segment_id BLOB CHECK (clock_segment_id IS NULL OR length(clock_segment_id) = 16),
    clock_kind INTEGER CHECK (clock_kind IS NULL OR clock_kind IN (1, 2)),
    scale_id INTEGER CHECK (scale_id IS NULL OR scale_id IN (1, 2)),
    leap_dataset_digest BLOB CHECK (leap_dataset_digest IS NULL OR length(leap_dataset_digest) = 32),
    leap_rule_revision INTEGER CHECK (leap_rule_revision IS NULL OR leap_rule_revision > 0),
    reference_profile_digest BLOB CHECK (reference_profile_digest IS NULL OR length(reference_profile_digest) = 32),
    reference_population_digest BLOB CHECK (reference_population_digest IS NULL OR length(reference_population_digest) = 32),
    source_in_reference INTEGER CHECK (source_in_reference IS NULL OR source_in_reference IN (0, 1, 2)),
    applied_effect_generation BLOB CHECK (applied_effect_generation IS NULL OR length(applied_effect_generation) = 16),
    PRIMARY KEY (history_id, context_id),
    FOREIGN KEY (history_id, source_id) REFERENCES source_snapshot(history_id, source_id) ON DELETE RESTRICT,
    CHECK ((peer_presence = 0 AND address_family = 0 AND remote_address IS NULL AND remote_port IS NULL)
        OR (peer_presence = 1 AND remote_address IS NOT NULL AND remote_port IS NOT NULL
            AND remote_port BETWEEN 1 AND 65535
            AND ((address_family = 4 AND length(remote_address) = 4)
                OR (address_family = 6 AND length(remote_address) = 16)))),
    CHECK ((clock_segment_id IS NULL AND clock_kind IS NULL)
        OR (clock_segment_id IS NOT NULL AND clock_kind IS NOT NULL))
) STRICT;

CREATE TABLE quality_bucket (
    history_id BLOB NOT NULL,
    bucket_id INTEGER NOT NULL CHECK (bucket_id > 0),
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    coverage_context_id INTEGER NOT NULL CHECK (coverage_context_id > 0),
    window_index INTEGER NOT NULL CHECK (window_index >= 0),
    window_width_ns INTEGER NOT NULL CHECK (window_width_ns > 0),
    cohort_start_ns INTEGER NOT NULL CHECK (cohort_start_ns >= 0),
    cohort_end_ns INTEGER NOT NULL CHECK (cohort_end_ns > cohort_start_ns),
    first_input_seq INTEGER NOT NULL CHECK (first_input_seq > 0),
    last_input_seq INTEGER NOT NULL CHECK (last_input_seq >= first_input_seq),
    first_observation_ns INTEGER CHECK (first_observation_ns >= 0),
    last_observation_ns INTEGER CHECK (last_observation_ns >= first_observation_ns),
    last_usable_ns INTEGER CHECK (last_usable_ns >= 0),
    last_completion_ns INTEGER CHECK (last_completion_ns >= 0),
    clock_segment_id BLOB NOT NULL CHECK (length(clock_segment_id) = 16),
    clock_kind INTEGER NOT NULL CHECK (clock_kind IN (1, 2)),
    state INTEGER NOT NULL CHECK (state IN (1, 2)),
    coverage_state INTEGER NOT NULL CHECK (coverage_state IN (1, 2, 3)),
    created_commit_seq INTEGER NOT NULL CHECK (created_commit_seq > 0),
    last_commit_seq INTEGER NOT NULL CHECK (last_commit_seq >= created_commit_seq),
    calendar_state INTEGER NOT NULL CHECK (calendar_state IN (0, 1)),
    calendar_profile_digest BLOB CHECK (calendar_profile_digest IS NULL OR length(calendar_profile_digest) = 32),
    first_utc_lower_s INTEGER, first_utc_lower_ns INTEGER,
    first_utc_upper_s INTEGER, first_utc_upper_ns INTEGER,
    last_utc_lower_s INTEGER, last_utc_lower_ns INTEGER,
    last_utc_upper_s INTEGER, last_utc_upper_ns INTEGER,
    PRIMARY KEY (history_id, bucket_id),
    UNIQUE (history_id, producer_id, clock_segment_id, clock_kind,
            coverage_context_id, window_index, window_width_ns),
    FOREIGN KEY (history_id, coverage_context_id) REFERENCES aggregate_context(history_id, context_id) ON DELETE RESTRICT,
    CHECK ((first_observation_ns IS NULL AND last_observation_ns IS NULL)
        OR (first_observation_ns IS NOT NULL AND last_observation_ns IS NOT NULL)),
    CHECK ((calendar_state = 0 AND calendar_profile_digest IS NULL
            AND first_utc_lower_s IS NULL AND first_utc_lower_ns IS NULL
            AND first_utc_upper_s IS NULL AND first_utc_upper_ns IS NULL
            AND last_utc_lower_s IS NULL AND last_utc_lower_ns IS NULL
            AND last_utc_upper_s IS NULL AND last_utc_upper_ns IS NULL)
        OR (calendar_state = 1 AND calendar_profile_digest IS NOT NULL
            AND first_utc_lower_s IS NOT NULL AND first_utc_lower_ns IS NOT NULL
            AND first_utc_lower_ns BETWEEN 0 AND 999999999
            AND first_utc_upper_s IS NOT NULL AND first_utc_upper_ns IS NOT NULL
            AND first_utc_upper_ns BETWEEN 0 AND 999999999
            AND last_utc_lower_s IS NOT NULL AND last_utc_lower_ns IS NOT NULL
            AND last_utc_lower_ns BETWEEN 0 AND 999999999
            AND last_utc_upper_s IS NOT NULL AND last_utc_upper_ns IS NOT NULL
            AND last_utc_upper_ns BETWEEN 0 AND 999999999
            AND (first_utc_lower_s < first_utc_upper_s
                OR (first_utc_lower_s = first_utc_upper_s
                    AND first_utc_lower_ns <= first_utc_upper_ns))
            AND (last_utc_lower_s < last_utc_upper_s
                OR (last_utc_lower_s = last_utc_upper_s
                    AND last_utc_lower_ns <= last_utc_upper_ns))))
) STRICT;

CREATE TABLE bucket_coverage (
    history_id BLOB NOT NULL,
    bucket_id INTEGER NOT NULL,
    scheduled INTEGER NOT NULL CHECK (scheduled >= 0),
    admitted INTEGER NOT NULL CHECK (admitted >= 0),
    sent INTEGER NOT NULL CHECK (sent >= 0),
    delivered_attempts INTEGER NOT NULL CHECK (delivered_attempts >= 0),
    received INTEGER NOT NULL CHECK (received >= 0),
    parse_valid INTEGER NOT NULL CHECK (parse_valid >= 0),
    protocol_valid INTEGER NOT NULL CHECK (protocol_valid >= 0),
    estimator_eligible INTEGER NOT NULL CHECK (estimator_eligible >= 0),
    auth_applicable INTEGER NOT NULL CHECK (auth_applicable >= 0),
    auth_checked INTEGER NOT NULL CHECK (auth_checked >= 0),
    auth_passed INTEGER NOT NULL CHECK (auth_passed >= 0),
    selection_assessed INTEGER NOT NULL CHECK (selection_assessed >= 0),
    selection_selected INTEGER NOT NULL CHECK (selection_selected >= 0),
    known_missing_attempts INTEGER CHECK (known_missing_attempts >= 0),
    missing_count_state INTEGER NOT NULL CHECK (missing_count_state IN (1, 2, 3)),
    PRIMARY KEY (history_id, bucket_id),
    FOREIGN KEY (history_id, bucket_id) REFERENCES quality_bucket(history_id, bucket_id) ON DELETE RESTRICT,
    CHECK ((missing_count_state = 3 AND known_missing_attempts IS NULL)
        OR (missing_count_state IN (1, 2) AND known_missing_attempts IS NOT NULL))
) STRICT;

CREATE TABLE metric_summary (
    history_id BLOB NOT NULL,
    bucket_id INTEGER NOT NULL,
    metric_id INTEGER NOT NULL CHECK (metric_id IN (1, 2, 3, 4, 5, 6)),
    metric_context_id INTEGER NOT NULL,
    population_count INTEGER NOT NULL CHECK (population_count >= 0),
    valid_count INTEGER NOT NULL CHECK (valid_count BETWEEN 0 AND population_count),
    min_ns INTEGER, max_ns INTEGER, anchor_ns INTEGER,
    mean_delta_ns REAL, m2_ns2 REAL,
    representation_revision INTEGER NOT NULL CHECK (representation_revision > 0),
    value_state INTEGER NOT NULL CHECK (value_state IN (0, 1, 2)),
    PRIMARY KEY (history_id, bucket_id, metric_id, metric_context_id),
    FOREIGN KEY (history_id, bucket_id) REFERENCES quality_bucket(history_id, bucket_id) ON DELETE RESTRICT,
    FOREIGN KEY (history_id, metric_context_id) REFERENCES aggregate_context(history_id, context_id) ON DELETE RESTRICT,
    CHECK ((value_state IN (0, 2) AND min_ns IS NULL AND max_ns IS NULL
            AND anchor_ns IS NULL AND mean_delta_ns IS NULL AND m2_ns2 IS NULL
            AND (value_state <> 0 OR valid_count = 0))
        OR (value_state = 1 AND valid_count > 0 AND min_ns IS NOT NULL
            AND max_ns IS NOT NULL AND max_ns >= min_ns AND anchor_ns IS NOT NULL
            AND mean_delta_ns IS NOT NULL AND mean_delta_ns BETWEEN -1e100 AND 1e100
            AND m2_ns2 IS NOT NULL AND m2_ns2 BETWEEN 0 AND 1e100))
) STRICT;

CREATE TABLE stage_outcome_count (
    history_id BLOB NOT NULL,
    bucket_id INTEGER NOT NULL,
    stage INTEGER NOT NULL CHECK (stage IN (1, 2, 3, 4, 5, 6, 7)),
    outcome INTEGER NOT NULL CHECK (outcome IN (1, 2, 3, 4, 5, 6, 7, 8, 9, 10)),
    count INTEGER NOT NULL CHECK (count > 0),
    PRIMARY KEY (history_id, bucket_id, stage, outcome),
    FOREIGN KEY (history_id, bucket_id) REFERENCES quality_bucket(history_id, bucket_id) ON DELETE RESTRICT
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
    history_id BLOB NOT NULL REFERENCES q_meta(history_id) ON DELETE RESTRICT,
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    event_seq INTEGER NOT NULL CHECK (event_seq > 0),
    context_id INTEGER NOT NULL,
    bucket_id INTEGER,
    event_kind INTEGER NOT NULL CHECK (event_kind IN (1, 2, 3)),
    reason INTEGER NOT NULL CHECK (reason IN (1, 2, 3, 4)),
    event_ns INTEGER NOT NULL CHECK (event_ns >= 0),
    clock_segment_id BLOB NOT NULL CHECK (length(clock_segment_id) = 16),
    clock_kind INTEGER NOT NULL CHECK (clock_kind IN (1, 2)),
    recorded_commit_seq INTEGER NOT NULL CHECK (recorded_commit_seq > 0),
    evaluated_commit_seq INTEGER CHECK (evaluated_commit_seq > 0 AND evaluated_commit_seq <= recorded_commit_seq),
    basis_first_seq INTEGER CHECK (basis_first_seq > 0),
    basis_last_seq INTEGER CHECK (basis_last_seq >= basis_first_seq),
    rule_digest BLOB CHECK (rule_digest IS NULL OR length(rule_digest) = 32),
    reference_id BLOB CHECK (reference_id IS NULL OR length(reference_id) = 16),
    effect_id BLOB CHECK (effect_id IS NULL OR length(effect_id) = 16),
    -- Variant state code set is not accepted. Reserve the columns as NULL-only.
    old_state INTEGER CHECK (old_state IS NULL),
    new_state INTEGER CHECK (new_state IS NULL),
    known_basis_count INTEGER CHECK (known_basis_count >= 0),
    reconstruction_state INTEGER NOT NULL CHECK (reconstruction_state IN (1, 2)),
    PRIMARY KEY (history_id, producer_id, event_seq),
    FOREIGN KEY (history_id, context_id) REFERENCES aggregate_context(history_id, context_id) ON DELETE RESTRICT,
    FOREIGN KEY (history_id, bucket_id) REFERENCES quality_bucket(history_id, bucket_id) ON DELETE RESTRICT,
    CHECK ((basis_first_seq IS NULL AND basis_last_seq IS NULL)
        OR (basis_first_seq IS NOT NULL AND basis_last_seq IS NOT NULL))
) STRICT;

CREATE TABLE coverage_gap (
    history_id BLOB NOT NULL REFERENCES q_meta(history_id) ON DELETE RESTRICT,
    gap_id INTEGER NOT NULL CHECK (gap_id > 0),
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    context_id INTEGER,
    first_seq INTEGER CHECK (first_seq > 0),
    last_seq INTEGER CHECK (last_seq >= first_seq),
    first_ns INTEGER CHECK (first_ns >= 0),
    last_ns INTEGER CHECK (last_ns > first_ns),
    count INTEGER CHECK (count > 0),
    count_state INTEGER NOT NULL CHECK (count_state IN (1, 2, 3)),
    reason INTEGER NOT NULL CHECK (reason IN (1, 2, 3, 4)),
    first_commit_seq INTEGER NOT NULL CHECK (first_commit_seq > 0),
    last_commit_seq INTEGER NOT NULL CHECK (last_commit_seq >= first_commit_seq),
    precision INTEGER NOT NULL CHECK (precision IN (1, 2)),
    PRIMARY KEY (history_id, gap_id),
    FOREIGN KEY (history_id, context_id) REFERENCES aggregate_context(history_id, context_id) ON DELETE RESTRICT,
    CHECK ((first_seq IS NULL AND last_seq IS NULL)
        OR (first_seq IS NOT NULL AND last_seq IS NOT NULL)),
    CHECK ((first_ns IS NULL AND last_ns IS NULL)
        OR (first_ns IS NOT NULL AND last_ns IS NOT NULL)),
    CHECK ((count_state = 3 AND count IS NULL)
        OR (count_state IN (1, 2) AND count IS NOT NULL))
) STRICT;

-- One metric/context finalization domain per row. No raw/summary double credit.
-- The central pair preserves an exact even-population median without selecting
-- the pending display/interpolation convention.
CREATE TABLE aggregation_window (
    history_id BLOB NOT NULL REFERENCES q_meta(history_id) ON DELETE RESTRICT,
    window_epoch_id BLOB NOT NULL CHECK (length(window_epoch_id) = 16),
    window_index INTEGER NOT NULL CHECK (window_index >= 0),
    metric_id INTEGER NOT NULL CHECK (metric_id IN (1, 2, 3, 4, 5, 6)),
    metric_context_id INTEGER NOT NULL,
    start_ns INTEGER NOT NULL CHECK (start_ns >= 0),
    end_ns INTEGER NOT NULL CHECK (end_ns > start_ns AND end_ns - start_ns = 172800000000000),
    clock_segment_id BLOB NOT NULL CHECK (length(clock_segment_id) = 16),
    clock_kind INTEGER NOT NULL CHECK (clock_kind IN (1, 2)),
    state INTEGER NOT NULL CHECK (state IN (1, 2, 3, 4)),
    cutoff_input_seq INTEGER CHECK (cutoff_input_seq > 0),
    sealed_commit_seq INTEGER CHECK (sealed_commit_seq > 0),
    coverage_state INTEGER NOT NULL CHECK (coverage_state IN (1, 2, 3)),
    population_count INTEGER NOT NULL CHECK (population_count >= 0),
    valid_count INTEGER NOT NULL CHECK (valid_count BETWEEN 0 AND population_count),
    median_lower_ns INTEGER, median_upper_ns INTEGER,
    min_ns INTEGER, max_ns INTEGER, anchor_ns INTEGER,
    mean_delta_ns REAL, m2_ns2 REAL,
    PRIMARY KEY (history_id, window_epoch_id, window_index, metric_id, metric_context_id),
    FOREIGN KEY (history_id, metric_context_id) REFERENCES aggregate_context(history_id, context_id) ON DELETE RESTRICT,
    CHECK ((state IN (1, 2) AND sealed_commit_seq IS NULL
            AND ((state = 1 AND cutoff_input_seq IS NULL)
                OR (state = 2 AND cutoff_input_seq IS NOT NULL))
            AND median_lower_ns IS NULL AND median_upper_ns IS NULL
            AND min_ns IS NULL AND max_ns IS NULL AND anchor_ns IS NULL
            AND mean_delta_ns IS NULL AND m2_ns2 IS NULL)
        OR (state IN (3, 4) AND cutoff_input_seq IS NOT NULL AND sealed_commit_seq IS NOT NULL
            AND ((valid_count = 0 AND median_lower_ns IS NULL AND median_upper_ns IS NULL
                    AND min_ns IS NULL AND max_ns IS NULL AND anchor_ns IS NULL
                    AND mean_delta_ns IS NULL AND m2_ns2 IS NULL)
                OR (valid_count > 0 AND min_ns IS NOT NULL AND max_ns IS NOT NULL
                    AND max_ns >= min_ns AND median_lower_ns IS NOT NULL
                    AND median_upper_ns IS NOT NULL
                    AND median_lower_ns BETWEEN min_ns AND max_ns
                    AND median_upper_ns BETWEEN median_lower_ns AND max_ns
                    AND anchor_ns IS NOT NULL AND mean_delta_ns IS NOT NULL
                    AND mean_delta_ns BETWEEN -1e100 AND 1e100
                    AND m2_ns2 IS NOT NULL AND m2_ns2 BETWEEN 0 AND 1e100))))
) STRICT;

CREATE TABLE recent_observation (
    history_id BLOB NOT NULL REFERENCES q_meta(history_id) ON DELETE RESTRICT,
    producer_id BLOB NOT NULL CHECK (length(producer_id) = 16),
    observation_id BLOB NOT NULL CHECK (length(observation_id) = 16),
    attempt_id BLOB NOT NULL CHECK (length(attempt_id) = 16),
    bucket_id INTEGER NOT NULL,
    window_epoch_id BLOB NOT NULL CHECK (length(window_epoch_id) = 16),
    window_index INTEGER NOT NULL CHECK (window_index >= 0),
    metric_id INTEGER NOT NULL CHECK (metric_id IN (1, 2, 3, 4, 5, 6)),
    metric_context_id INTEGER NOT NULL,
    observed_ns INTEGER NOT NULL CHECK (observed_ns >= 0),
    clock_segment_id BLOB NOT NULL CHECK (length(clock_segment_id) = 16),
    clock_kind INTEGER NOT NULL CHECK (clock_kind IN (1, 2)),
    value_ns INTEGER,
    absence_reason INTEGER CHECK (absence_reason IN (1, 2, 3, 4, 5, 6, 7)),
    input_seq INTEGER NOT NULL CHECK (input_seq > 0),
    recorded_commit_seq INTEGER NOT NULL CHECK (recorded_commit_seq > 0),
    PRIMARY KEY (history_id, producer_id, observation_id, metric_id),
    UNIQUE (history_id, producer_id, input_seq, metric_id),
    FOREIGN KEY (history_id, bucket_id) REFERENCES quality_bucket(history_id, bucket_id) ON DELETE RESTRICT,
    FOREIGN KEY (history_id, window_epoch_id, window_index, metric_id, metric_context_id)
        REFERENCES aggregation_window(history_id, window_epoch_id, window_index, metric_id, metric_context_id)
        ON DELETE RESTRICT,
    CHECK ((value_ns IS NOT NULL AND absence_reason IS NULL)
        OR (value_ns IS NULL AND absence_reason IS NOT NULL))
) STRICT;

CREATE INDEX context_by_source ON aggregate_context(history_id, source_id, scope, context_id);
CREATE INDEX bucket_by_original_cohort ON quality_bucket(
    history_id, coverage_context_id, producer_id, clock_segment_id, clock_kind,
    window_width_ns, window_index DESC, bucket_id);
CREATE INDEX bucket_cleanup_order ON quality_bucket(history_id, state, created_commit_seq, bucket_id);
CREATE INDEX event_recording_order ON diagnostic_event(
    history_id, context_id, recorded_commit_seq DESC, producer_id, event_seq);
CREATE INDEX gap_by_producer ON coverage_gap(history_id, producer_id, context_id, first_seq, gap_id);
CREATE INDEX recent_by_window ON recent_observation(
    history_id, window_epoch_id, window_index, metric_id, metric_context_id, observed_ns);
CREATE INDEX window_closure ON aggregation_window(history_id, state, end_ns, window_epoch_id, window_index);
