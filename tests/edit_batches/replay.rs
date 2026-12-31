//! Failure-only replay support for the generated edit-batch test. No production wire format.
use super::{
    asked_number, validate_case, Anchor, AnchorId, Boundary, Cell, Dimensions, Dungeon, Edit,
    EditError, EditOutcome, Elevation, FailedCase, Finish, LayoutEdit, MapEditError, MapRecords,
    NodeId, Reference, Side, Surface, SurfaceId, Transition, TransitionId,
};
use serde::{Deserialize, Serialize};
use std::{
    fmt::Debug,
    io::Read,
    panic::{catch_unwind, AssertUnwindSafe},
};

const VERSION: u32 = 1;
const MAX_BYTES: usize = 64 * 1024;
const MAX_REPLAYS: usize = 128;

#[derive(Serialize, Deserialize)]
#[serde(remote = "LayoutEdit")]
enum LayoutEditDef {
    SetSubdivisions(u16),
    AddSurface(SurfaceId, Surface),
    RemoveSurface(SurfaceId),
    AddAnchor(AnchorId, Anchor),
    RemoveAnchor(AnchorId),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Edit")]
enum EditDef {
    Paint(NodeId, Cell),
    Erase(NodeId),
    Move(NodeId, Cell),
    MoveFloorElevations(Vec<NodeId>, Elevation),
    SetBoundary(NodeId, Side, Boundary),
    Open(NodeId, Side),
    ClearBoundary(NodeId, Side),
    SetExteriorWalls(bool),
    SetDimensions(Dimensions),
    SetSmoothUphill(NodeId, bool),
    SetFinish(NodeId, NodeId, Finish),
    PaintFinish(NodeId, Finish),
    Layout(#[serde(with = "LayoutEditDef")] LayoutEdit),
    AddTransition(Transition),
    RemoveTransition(TransitionId),
    SetStart(Option<NodeId>),
    SetStartFacing(NodeId, Side),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) enum Outcome {
    Changed,
    Unchanged,
    // Exact typed error's Debug representation, including an ID/edge if present.
    // It is only compared as data, never parsed as code or matched against panic text.
    Refused(String),
    ProjectError(String),
}

impl Outcome {
    pub(super) fn edit(before: &Dungeon, result: &Result<Dungeon, EditError>) -> Self {
        match result {
            Ok(after) if after == before => Self::Unchanged,
            Ok(_) => Self::Changed,
            Err(error) => Self::Refused(format!("{error:?}")),
        }
    }

    pub(super) fn project(result: &Result<EditOutcome, MapEditError>) -> Self {
        match result {
            Ok(EditOutcome::Changed) => Self::Changed,
            Ok(EditOutcome::Unchanged) => Self::Unchanged,
            Err(MapEditError::Edit(error)) => Self::Refused(format!("{error:?}")),
            Err(error) => Self::ProjectError(format!("{error:?}")),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) enum NumberUse {
    Ordinary,
    Late,
    LatePresent,
    LateGone,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Admission {
    pub number_use: NumberUse,
    pub outcome: Outcome,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Step {
    #[serde(with = "EditDef")]
    pub edit: Edit,
    // None only if execution stopped before the command's reference result was known.
    pub admission: Option<Admission>,
    // Only enriched from the executed reference on failure. Bootstrap is held fixed.
    effect: Option<CommandEffect>,
}

impl Step {
    pub(super) fn pending(edit: Edit) -> Self {
        Self {
            edit,
            admission: None,
            effect: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) enum Property {
    BatchRecords,
    BatchState,
    SeedMap,
    SeedEdit,
    SeedUndo,
    ChangedOutcome,
    ChangedState,
    ChangedHistory,
    Undo,
    UndoRecords,
    Redo,
    RedoState,
    NoChangeOutcome,
    NoChangeState,
    NoChangeHistory,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) enum RecordField {
    Dimensions,
    ExteriorWalls,
    NodeWatermark,
    BoundaryWatermark,
    TransitionWatermark,
    Floors,
    SmoothUphill,
    Boundaries,
    Transitions,
    Start,
    Finishes,
    Subdivisions,
    SurfaceWatermark,
    AnchorWatermark,
    Surfaces,
    Anchors,
}

/// Exact mismatched values, not an arbitrary panic or whole-map Debug string.
/// For ID-bearing rows include only unmatched rows, preserving their full values
/// and direction. Pure ordering changes retain both entire ordered sequences.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct RecordDelta {
    field: RecordField,
    actual: String,
    expected: String,
}

impl RecordDelta {
    fn new(
        field: RecordField,
        actual: &(impl Debug + ?Sized),
        expected: &(impl Debug + ?Sized),
    ) -> Self {
        Self {
            field,
            actual: format!("{actual:?}"),
            expected: format!("{expected:?}"),
        }
    }

    fn rows<T: Eq + Debug>(field: RecordField, actual: &[T], expected: &[T]) -> Option<Self> {
        if actual == expected {
            return None;
        }
        let mut missing: Vec<_> = expected.iter().enumerate().collect();
        let mut previous = None;
        let mut reordered = false;
        let extra: Vec<_> = actual
            .iter()
            .filter(
                |row| match missing.iter().position(|(_, other)| *other == *row) {
                    Some(index) => {
                        let (original_index, _) = missing.remove(index);
                        reordered |= previous.is_some_and(|before| before > original_index);
                        previous = Some(original_index);
                        false
                    }
                    None => true,
                },
            )
            .collect();
        Some(if reordered {
            Self::new(field, actual, expected)
        } else {
            let missing: Vec<_> = missing.into_iter().map(|(_, row)| row).collect();
            Self::new(field, &extra, &missing)
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) enum Discrepancy {
    Outcomes {
        actual: Outcome,
        expected: Outcome,
    },
    Records(Vec<RecordDelta>),
    HiddenState,
    History {
        actual: (usize, bool),
        expected: (usize, bool),
    },
    False,
    SetupError(String),
}

impl Discrepancy {
    pub(super) fn records(actual: &MapRecords, expected: &MapRecords) -> Self {
        let mut fields = Vec::new();
        macro_rules! scalar {
            ($($field:ident: $($part:ident).+),+ $(,)?) => {
                $(if actual.$($part).+ != expected.$($part).+ {
                    fields.push(RecordDelta::new(RecordField::$field, &actual.$($part).+, &expected.$($part).+));
                })+
            };
        }
        macro_rules! rows {
            ($($field:ident: $($part:ident).+),+ $(,)?) => {
                $(fields.extend(RecordDelta::rows(RecordField::$field, &actual.$($part).+, &expected.$($part).+));)+
            };
        }
        scalar! {
            Dimensions: dimensions, ExteriorWalls: exterior_walls,
            NodeWatermark: allocations.nodes, BoundaryWatermark: allocations.boundaries,
            TransitionWatermark: allocations.transitions, Start: start,
            Subdivisions: layout.subdivisions, SurfaceWatermark: layout.last_surface_id,
            AnchorWatermark: layout.last_anchor_id,
        }
        rows! {
            Floors: floors, SmoothUphill: smooth_uphill, Boundaries: boundaries,
            Transitions: transitions, Finishes: finishes,
            Surfaces: layout.surfaces, Anchors: layout.anchors,
        }
        if fields.is_empty() {
            Self::HiddenState
        } else {
            Self::Records(fields)
        }
    }

    pub(super) fn state(actual: &Dungeon, expected: &Dungeon) -> Self {
        Self::records(&actual.records(), &expected.records())
    }

    pub(super) fn project(
        actual: &Result<EditOutcome, MapEditError>,
        expected: &Result<EditOutcome, MapEditError>,
    ) -> Self {
        Self::Outcomes {
            actual: Outcome::project(actual),
            expected: Outcome::project(expected),
        }
    }

    pub(super) fn history(actual: &(usize, bool), expected: &(usize, bool)) -> Self {
        Self::History {
            actual: *actual,
            expected: *expected,
        }
    }
}

/// Command effects are inspected only for an original failing case and its replay.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CommandEffect {
    context: String,
    changed: Vec<RecordDelta>,
}

/// Capture related resolved records before the command, including no-op targets.
/// The typed command itself is already frozen. Debug values here are exact
/// comparison data from model getters, never interpreted as commands.
fn resolved_context(map: &Dungeon, edit: &Edit) -> String {
    let floor = |id| (id, map.floors().get(&id).copied());
    let pair = |a, b| (floor(a), floor(b), map.finish(a, b));
    let layout = map.layout();
    let surface = |owner| layout.surface(owner, map.floors());
    let portal = |id| {
        map.transitions()
            .get(&id)
            .map(|t| (t, floor(t.from), floor(t.to)))
    };
    let start = || (map.start().map(floor), map.start_facing());
    match *edit {
        Edit::Paint(id, at) | Edit::Move(id, at) => format!("{:?}", (floor(id), map.at(at))),
        Edit::Erase(id) | Edit::SetSmoothUphill(id, _) => format!("{:?}", floor(id)),
        Edit::MoveFloorElevations(ref ids, level) => format!(
            "{:?}",
            ids.iter()
                .map(|&id| (
                    floor(id),
                    map.floors()
                        .get(&id)
                        .map(|at| map.at(Cell { level, ..*at }))
                ))
                .collect::<Vec<_>>()
        ),
        Edit::Open(id, side) | Edit::ClearBoundary(id, side) | Edit::SetBoundary(id, side, _) => {
            let target = map.floors().get(&id).map(|cell| {
                let edge = cell.edge(side);
                (edge, map.boundaries().get(&edge).copied())
            });
            format!("{:?}", (floor(id), target))
        }
        Edit::SetFinish(a, b, _) => format!("{:?}", pair(a, b)),
        Edit::PaintFinish(id, _) => format!(
            "{:?}",
            (
                floor(id),
                Side::ALL.map(|side| map.finish_neighbor(id, side).map(|other| pair(id, other)))
            )
        ),
        Edit::Layout(command) => {
            let records = layout.records();
            let anchor = |id| {
                records
                    .anchors
                    .iter()
                    .find(|row| row.0 == id)
                    .map(|row| (row, surface(row.1.owner)))
            };
            match command {
                LayoutEdit::SetSubdivisions(_) => format!(
                    "{:?}",
                    (records.subdivisions, &records.surfaces, &records.anchors)
                ),
                LayoutEdit::AddSurface(id, _) | LayoutEdit::RemoveSurface(id) => format!(
                    "{:?}",
                    (records.subdivisions, layout.custom_surfaces().get(&id))
                ),
                LayoutEdit::AddAnchor(id, target) => format!(
                    "{:?}",
                    (records.subdivisions, anchor(id), surface(target.owner))
                ),
                LayoutEdit::RemoveAnchor(id) => format!("{:?}", (records.subdivisions, anchor(id))),
            }
        }
        Edit::AddTransition(t) => format!("{:?}", (portal(t.id), floor(t.from), floor(t.to))),
        Edit::RemoveTransition(id) => format!("{:?}", portal(id)),
        Edit::SetStart(id) => format!("{:?}", (start(), id.map(floor))),
        Edit::SetStartFacing(id, _) => format!("{:?}", (start(), floor(id))),
        Edit::SetDimensions(_) | Edit::SetExteriorWalls(_) => String::new(),
    }
}

fn watermark(field: RecordField) -> bool {
    matches!(
        field,
        RecordField::NodeWatermark
            | RecordField::BoundaryWatermark
            | RecordField::TransitionWatermark
            | RecordField::SurfaceWatermark
            | RecordField::AnchorWatermark
    )
}

fn command_effect(
    before: &Dungeon,
    after: Option<&Dungeon>,
    edit: &Edit,
    admission: &Admission,
) -> Result<CommandEffect, Probe> {
    let context = resolved_context(before, edit);
    let changed = match after {
        Some(after) => match Discrepancy::records(&after.records(), &before.records()) {
            Discrepancy::Records(mut fields) if admission.outcome == Outcome::Changed => {
                // A deleted, unrelated explicit create may change the command's starting
                // cursor. The exact changed records still freeze the IDs (including Open's
                // implicit ID). Preserve cursor-only effects rather than dropping them.
                if fields.iter().any(|delta| !watermark(delta.field)) {
                    fields.retain(|delta| !watermark(delta.field));
                }
                fields
            }
            Discrepancy::HiddenState if admission.outcome == Outcome::Unchanged => Vec::new(),
            Discrepancy::HiddenState | Discrepancy::Records(_) => {
                return Err(Probe::UnclassifiedState)
            }
            _ => unreachable!(),
        },
        None if matches!(admission.outcome, Outcome::Refused(_)) => Vec::new(),
        None => return Err(Probe::UnclassifiedState),
    };
    Ok(CommandEffect { context, changed })
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FailureIdentity {
    property: Property,
    reference: Outcome,
    discrepancy: Discrepancy,
}

#[derive(Debug)]
pub(super) struct CaseFailure {
    identity: Box<FailureIdentity>,
    observation: String,
}

impl CaseFailure {
    pub(super) fn new(
        property: Property,
        reference: Outcome,
        discrepancy: Discrepancy,
        actual: &impl Debug,
        expected: &impl Debug,
    ) -> Self {
        Self {
            identity: Box::new(FailureIdentity {
                property,
                reference,
                discrepancy,
            }),
            observation: format!("actual {actual:?}\nexpected {expected:?}"),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Trace {
    version: u32,
    seed: u64,
    case: usize,
    pub bootstrap: Vec<Step>,
    pub batch: Vec<Step>,
    // Captured on typed failure, not on every successful sample.
    start: Option<MapRecords>,
    failure: Option<FailureIdentity>,
}

impl Trace {
    pub(super) fn new(case: usize) -> Self {
        Self {
            version: VERSION,
            seed: 161,
            case,
            bootstrap: Vec::new(),
            batch: Vec::new(),
            start: None,
            failure: None,
        }
    }

    fn validate(&self) -> Result<(), &'static str> {
        if self.version != VERSION {
            return Err("unsupported edit batch trace version");
        }
        if self.seed != 161 || self.case >= 8_000 {
            return Err("outside the generated edit batch seed/case range");
        }
        if self.bootstrap.len() > 19 || self.batch.len() > 8 {
            return Err("too many commands for the generated batch suite");
        }
        // No generated create command can reach this number (27 commands, increments <= 4).
        // Avoid materializing enormous skipped-ID ranges from an arbitrary replay file.
        if self
            .bootstrap
            .iter()
            .chain(&self.batch)
            .filter_map(|step| asked_number(&step.edit))
            .any(|(_, id)| id > 256)
        {
            return Err("requested allocation ID outside replay bounds");
        }
        if self.failure.is_some()
            && (self.start.is_none()
                || self
                    .bootstrap
                    .iter()
                    .chain(&self.batch)
                    .any(|step| step.admission.is_none())
                || self.batch.iter().any(|step| step.effect.is_none()))
        {
            return Err("typed failure requires complete starting state, admissions and effects");
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Probe {
    SameFailure(String),
    NoRepro,
    OtherFailure(Box<FailureIdentity>),
    Invalid(&'static str),
    UnclassifiedPanic,
    UnclassifiedState,
}

fn probe(trace: &Trace, batch: &[Step], initial: Option<&Dungeon>) -> Probe {
    // Panic hooks still print their diagnostics, but an arbitrary panic is NEVER a match.
    catch_unwind(AssertUnwindSafe(|| {
        let mut start = Dungeon::default();
        for step in &trace.bootstrap {
            let result = start.edited(std::slice::from_ref(&step.edit));
            let admission = Admission {
                number_use: NumberUse::Ordinary,
                outcome: Outcome::edit(&start, &result),
            };
            if step.admission.as_ref() != Some(&admission) {
                return Probe::Invalid("bootstrap admission changed");
            }
            start = result.unwrap_or(start);
        }
        if trace
            .start
            .as_ref()
            .is_some_and(|records| start.records() != *records)
            || initial.is_some_and(|initial| initial != &start)
        {
            return Probe::Invalid("starting state changed");
        }

        let mut reference = Reference::new(&start);
        for step in batch {
            let Some((admission, before)) = reference.step(&step.edit, None) else {
                return Probe::Invalid("retained command became unreachable");
            };
            if step.admission.as_ref() != Some(&admission) {
                return Probe::Invalid("retained command admission changed");
            }
            let effect = match command_effect(
                &before,
                reference.expected.as_ref().ok(),
                &step.edit,
                &admission,
            ) {
                Ok(effect) => effect,
                Err(probe) => return probe,
            };
            if step.effect.as_ref() != Some(&effect) {
                return Probe::Invalid("retained command target/effect changed");
            }
        }
        let edits: Vec<_> = batch.iter().map(|step| step.edit.clone()).collect();
        let actual = start.edited(&edits);
        classify(
            validate_case(&start, &edits, &reference.expected, &actual),
            trace.failure.as_ref(),
        )
    }))
    .unwrap_or(Probe::UnclassifiedPanic)
}

fn classify(result: Result<(), CaseFailure>, expected: Option<&FailureIdentity>) -> Probe {
    match result {
        Ok(()) => Probe::NoRepro,
        Err(failure) if failure.identity.discrepancy == Discrepancy::HiddenState => {
            Probe::UnclassifiedState
        }
        Err(failure) if expected == Some(failure.identity.as_ref()) => {
            Probe::SameFailure(failure.observation)
        }
        Err(failure) => Probe::OtherFailure(failure.identity),
    }
}

#[derive(Debug, Eq, PartialEq)]
enum Stop {
    OneMinimal,
    BudgetExhausted,
    OriginalNotReproduced(Probe),
    Nondeterministic,
    UnclassifiedPanic,
    UnclassifiedState,
}

#[derive(Debug)]
struct Reduction<T> {
    steps: Vec<T>,
    replays: usize,
    stop: Stop,
    observation: Option<String>,
}

/// Try deleting contiguous ranges, longest first. Keep only repeated exact typed matches.
/// Every probe (including rechecks) consumes budget. Restart after any accepted deletion.
fn reduce<T: Clone>(
    original: &[T],
    limit: usize,
    verified_original: Option<String>,
    mut evaluate: impl FnMut(&[T]) -> Probe,
) -> Reduction<T> {
    let mut steps = original.to_vec();
    // When supplied, report_failure already verified the exact enriched original twice.
    let mut replays = if verified_original.is_some() { 2 } else { 0 };
    let mut twice = |candidate: &[T]| -> Result<Probe, Stop> {
        if limit.saturating_sub(replays) < 2 {
            return Err(Stop::BudgetExhausted);
        }
        let first = evaluate(candidate);
        let second = evaluate(candidate);
        replays += 2;
        if first != second {
            return Err(Stop::Nondeterministic);
        }
        match first {
            Probe::UnclassifiedPanic => return Err(Stop::UnclassifiedPanic),
            Probe::UnclassifiedState => return Err(Stop::UnclassifiedState),
            _ => {}
        }
        Ok(first)
    };
    let mut observation = verified_original;
    let stop = 'search: {
        if observation.is_none() {
            match twice(&steps) {
                Ok(Probe::SameFailure(detail)) => observation = Some(detail),
                Ok(other) => break 'search Stop::OriginalNotReproduced(other),
                Err(stop) => break 'search stop,
            }
        }
        'restart: loop {
            for count in (1..=steps.len()).rev() {
                for begin in 0..=steps.len() - count {
                    let candidate: Vec<_> = steps[..begin]
                        .iter()
                        .chain(&steps[begin + count..])
                        .cloned()
                        .collect();
                    match twice(&candidate) {
                        Ok(Probe::SameFailure(detail)) => {
                            observation = Some(detail);
                            steps = candidate;
                            continue 'restart;
                        }
                        Ok(_) => {}
                        Err(stop) => break 'search stop,
                    }
                }
            }
            // The final known reproducer was checked twice; every single deletion was
            // rejected twice during this pass (vacuously true for an empty batch).
            break 'search Stop::OneMinimal;
        }
    };
    Reduction {
        steps,
        replays,
        stop,
        observation,
    }
}

fn emit(label: &str, trace: &Trace) {
    match serde_json::to_string(trace) {
        Ok(json) => eprintln!("{label}={json}"),
        Err(error) => eprintln!("{label} serialization failed: {error}; {trace:?}"),
    }
}

pub(super) fn report_panic(trace: &Trace) {
    eprintln!(
        "case {} stopped at an unclassified panic; no typed shrink attempted",
        trace.case
    );
    emit("BDRPG_EDIT_BATCH_INCOMPLETE", trace);
}

pub(super) fn report_failure(mut trace: Trace, start: &Dungeon, witness: FailedCase) -> ! {
    let FailedCase {
        failure,
        before,
        final_reference,
    } = witness;
    eprintln!(
        "case {}: {:?}\n{}",
        trace.case, failure.identity, failure.observation
    );
    trace.failure = Some(*failure.identity);
    match catch_unwind(AssertUnwindSafe(|| start.records())) {
        Ok(records) => trace.start = Some(records),
        Err(_) => {
            emit("BDRPG_EDIT_BATCH_INCOMPLETE", &trace);
            panic!("could not inspect original starting state");
        }
    }
    let raw = trace.clone();
    // Enrich from the original executed reference snapshots, not regenerated commands.
    let enrich = catch_unwind(AssertUnwindSafe(|| -> Result<(), &'static str> {
        if before.len() != trace.batch.len() {
            return Err("reference snapshots incomplete");
        }
        for (index, step) in trace.batch.iter_mut().enumerate() {
            let after = before
                .get(index + 1)
                .or_else(|| final_reference.as_ref().ok());
            step.effect = Some(
                command_effect(
                    &before[index],
                    after,
                    &step.edit,
                    step.admission.as_ref().ok_or("admission missing")?,
                )
                .map_err(|_| "unclassified reference effect")?,
            );
        }
        trace.validate()
    }))
    .unwrap_or(Err("reference effect inspection panicked"));
    if let Err(reason) = enrich {
        emit("BDRPG_EDIT_BATCH_INCOMPLETE", &raw);
        panic!("typed edit batch trace unavailable for reduction: {reason}");
    }

    // Certify the enriched original twice against the *observed* failure, not just
    // another failure at that property. This also checks original per-command effects.
    let first = probe(&trace, &trace.batch, Some(start));
    let second = probe(&trace, &trace.batch, Some(start));
    if first != Probe::SameFailure(failure.observation.clone()) || second != first {
        emit("BDRPG_EDIT_BATCH_INCOMPLETE", &raw);
        panic!("original effect/failure replay was not exact and stable: {first:?}; {second:?}");
    }
    let encoded = match serde_json::to_string(&trace) {
        Ok(encoded) if encoded.len() <= MAX_BYTES => encoded,
        _ => {
            emit("BDRPG_EDIT_BATCH_INCOMPLETE", &raw);
            panic!("enriched edit batch trace exceeds encoding bounds");
        }
    };
    eprintln!("BDRPG_EDIT_BATCH_ORIGINAL={encoded}");
    let reduction = reduce(
        &trace.batch,
        MAX_REPLAYS,
        Some(failure.observation),
        |batch| probe(&trace, batch, Some(start)),
    );
    eprintln!(
        "edit batch shrink: {} -> {} edits, {} replays, {:?}",
        trace.batch.len(),
        reduction.steps.len(),
        reduction.replays,
        reduction.stop
    );
    if reduction.steps.len() < trace.batch.len() {
        trace.batch = reduction.steps;
        if let Some(observation) = reduction.observation {
            eprintln!("reduced witness:\n{observation}");
        }
        emit("BDRPG_EDIT_BATCH_REDUCED", &trace);
    }
    panic!("typed edit batch failure (case {})", trace.case);
}

fn decode(input: &[u8]) -> Result<Trace, String> {
    if input.len() > MAX_BYTES {
        return Err("edit batch trace exceeds 64 KiB".into());
    }
    let trace: Trace = serde_json::from_slice(input).map_err(|error| error.to_string())?;
    trace.validate().map_err(str::to_owned)?;
    Ok(trace)
}

#[test]
#[ignore = "explicit replay of a captured edit-batch JSON trace"]
fn replay_generated_batch() {
    let path = std::env::var_os("BDRPG_EDIT_BATCH_REPLAY").expect("set BDRPG_EDIT_BATCH_REPLAY");
    let file = std::fs::File::open(path).expect("open edit batch trace");
    let mut input = Vec::new();
    file.take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut input)
        .expect("read edit batch trace");
    let trace = decode(&input).expect("valid edit batch trace");
    assert!(
        trace.failure.is_some(),
        "trace has no classified typed failure to reproduce"
    );
    let result = probe(&trace, &trace.batch, None);
    let repeated = probe(&trace, &trace.batch, None);
    println!("edit batch replay: {result:?}");
    assert_eq!(result, repeated, "nondeterministic replay");
    assert!(
        matches!(result, Probe::SameFailure(_)),
        "recorded typed failure was not exactly reproduced"
    );
}

#[test]
fn codec_preserves_every_edit_and_rejects_out_of_scope_traces() {
    use super::{BoundaryId, BoundaryKind, SurfaceRef, TransitionKind};
    let at = Cell::new(1, 2, 3);
    let floor = NodeId(7);
    let other = NodeId(8);
    let surface = SurfaceId(11);
    let anchor = AnchorId(12);
    let edits = [
        Edit::Paint(floor, at),
        Edit::Erase(floor),
        Edit::Move(floor, Cell::new(-2, 0, -1)),
        Edit::MoveFloorElevations(vec![floor, other], at.level),
        Edit::SetBoundary(
            floor,
            Side::East,
            Boundary {
                id: BoundaryId(9),
                kind: BoundaryKind::Door,
            },
        ),
        Edit::Open(floor, Side::North),
        Edit::ClearBoundary(floor, Side::South),
        Edit::SetExteriorWalls(false),
        Edit::SetDimensions(Dimensions {
            wall_height_mm: 3375,
            ..Dimensions::default()
        }),
        Edit::SetSmoothUphill(floor, true),
        Edit::SetFinish(floor, other, Finish::Step),
        Edit::PaintFinish(other, Finish::Ramp),
        Edit::Layout(LayoutEdit::SetSubdivisions(8)),
        Edit::Layout(LayoutEdit::AddSurface(
            surface,
            Surface {
                min: [-3, 2],
                max: [6, 9],
                level: at.level,
            },
        )),
        Edit::Layout(LayoutEdit::RemoveSurface(surface)),
        Edit::Layout(LayoutEdit::AddAnchor(
            anchor,
            Anchor {
                owner: SurfaceRef::Custom(surface),
                offset: [2, 3],
            },
        )),
        Edit::Layout(LayoutEdit::RemoveAnchor(anchor)),
        Edit::AddTransition(Transition {
            id: TransitionId(13),
            from: floor,
            to: other,
            kind: TransitionKind::Portal,
        }),
        Edit::RemoveTransition(TransitionId(13)),
        Edit::SetStart(Some(floor)),
        Edit::SetStart(None),
        Edit::SetStartFacing(floor, Side::West),
    ];
    let mut trace = Trace::new(6);
    trace.bootstrap = edits[..14].iter().cloned().map(Step::pending).collect();
    trace.batch = edits[14..].iter().cloned().map(Step::pending).collect();
    let json = serde_json::to_vec(&trace).unwrap();
    assert_eq!(decode(&json).unwrap(), trace);
    let value: serde_json::Value = serde_json::from_slice(&json).unwrap();
    assert_eq!(
        value["bootstrap"][0]["edit"],
        serde_json::json!({"Paint": [7, {"x": 1, "z": 2, "level_tenths": 30}]})
    );
    assert_eq!(
        value["batch"][1]["edit"],
        serde_json::json!({"Layout": {"AddAnchor": [12, {"owner": {"custom": 11}, "offset": [2, 3]}]}})
    );

    let mut invalid = trace.clone();
    invalid.version += 1;
    assert!(decode(&serde_json::to_vec(&invalid).unwrap()).is_err());
    let mut invalid = trace.clone();
    invalid.batch.push(Step::pending(Edit::Erase(other)));
    assert!(decode(&serde_json::to_vec(&invalid).unwrap()).is_err());
    let mut invalid = trace.clone();
    invalid.failure = Some(FailureIdentity {
        property: Property::SeedUndo,
        reference: Outcome::Unchanged,
        discrepancy: Discrepancy::False,
    });
    assert!(decode(&serde_json::to_vec(&invalid).unwrap()).is_err());
    let mut invalid = trace;
    invalid.bootstrap[0].edit = Edit::Paint(NodeId(u64::MAX), at);
    assert!(decode(&serde_json::to_vec(&invalid).unwrap()).is_err());
    assert!(decode(&vec![b' '; MAX_BYTES + 1]).is_err());
}

fn captured_trace(bootstrap: &[Edit], batch: &[Edit]) -> (Trace, Dungeon) {
    let mut trace = Trace::new(0);
    let mut start = Dungeon::default();
    for edit in bootstrap.iter().cloned() {
        let result = start.edited(std::slice::from_ref(&edit));
        trace.bootstrap.push(Step {
            edit,
            admission: Some(Admission {
                number_use: NumberUse::Ordinary,
                outcome: Outcome::edit(&start, &result),
            }),
            effect: None,
        });
        start = result.unwrap_or(start);
    }
    trace.start = Some(start.records());
    let mut reference = Reference::new(&start);
    for edit in batch.iter().cloned() {
        let (admission, before) = reference.step(&edit, None).unwrap();
        let effect =
            command_effect(&before, reference.expected.as_ref().ok(), &edit, &admission).unwrap();
        trace.batch.push(Step {
            edit,
            admission: Some(admission),
            effect: Some(effect),
        });
    }
    (trace, start)
}

#[test]
fn concrete_replay_requires_original_admissions_and_starting_state() {
    let paint = |id, x| Edit::Paint(NodeId(id), Cell::new(x, 0, 0));
    let (mut trace, start) = captured_trace(
        &[paint(1, 0), Edit::Erase(NodeId(99))],
        &[paint(3, 1), paint(2, 2), Edit::SetStart(Some(NodeId(2)))],
    );
    assert_eq!(
        trace.batch[1].admission.as_ref().unwrap().number_use,
        NumberUse::Late
    );
    trace.failure = Some(FailureIdentity {
        property: Property::SeedUndo,
        reference: Outcome::Changed,
        discrepancy: Discrepancy::False,
    });
    assert_eq!(decode(&serde_json::to_vec(&trace).unwrap()).unwrap(), trace);
    assert_eq!(probe(&trace, &trace.batch, Some(&start)), Probe::NoRepro);
    assert_eq!(
        probe(&trace, &trace.batch[..2], Some(&start)),
        Probe::NoRepro
    );
    // Removing the first command changes the late-number rule even though Paint(2) still works.
    assert!(matches!(
        probe(&trace, &trace.batch[1..], Some(&start)),
        Probe::Invalid(_)
    ));
    // Removing the second command leaves SetStart referring to a nonexistent floor.
    let stale = [trace.batch[0].clone(), trace.batch[2].clone()];
    assert!(matches!(
        probe(&trace, &stale, Some(&start)),
        Probe::Invalid(_)
    ));

    let original = trace.bootstrap[0].edit.clone();
    trace.bootstrap[0].edit = paint(1, -1);
    assert!(matches!(
        probe(&trace, &trace.batch, None),
        Probe::Invalid("starting state changed")
    ));
    trace.bootstrap[0].edit = original;
    trace.bootstrap[1].edit = Edit::Erase(NodeId(98));
    assert!(matches!(
        probe(&trace, &trace.batch, None),
        Probe::Invalid("bootstrap admission changed")
    ));
}

#[test]
fn replay_rejects_reallocated_or_retargeted_commands_but_keeps_independent_paints() {
    let paint = |id, x| Edit::Paint(NodeId(id), Cell::new(x, 0, 0));
    let one = NodeId(1);
    let (trace, start) = captured_trace(
        &[paint(1, 0)],
        &[Edit::Open(one, Side::North), Edit::Open(one, Side::East)],
    );
    assert_eq!(probe(&trace, &trace.batch, Some(&start)), Probe::NoRepro);
    // Open allocates the next BoundaryId. Dropping the first Open used to leave
    // the same Changed admission even though East inherited the old North ID.
    assert_eq!(
        probe(&trace, &trace.batch[1..], Some(&start)),
        Probe::Invalid("retained command target/effect changed")
    );

    // With the Move removed, the relative floor/side record and boundary ID
    // are unchanged, but Open resolves to a different absolute edge. Even a
    // no-op Clear must retain the original resolved target.
    for command in [
        Edit::Open(one, Side::East),
        Edit::ClearBoundary(one, Side::East),
    ] {
        let (trace, start) = captured_trace(
            &[paint(1, 0)],
            &[Edit::Move(one, Cell::new(1, 0, 0)), command],
        );
        assert_eq!(probe(&trace, &trace.batch, Some(&start)), Probe::NoRepro);
        assert_eq!(
            probe(&trace, &trace.batch[1..], Some(&start)),
            Probe::Invalid("retained command target/effect changed")
        );
    }

    let (trace, start) = captured_trace(
        &[paint(1, 0)],
        &[
            paint(2, 1),
            paint(3, -1),
            Edit::PaintFinish(one, Finish::Ramp),
        ],
    );
    assert_eq!(probe(&trace, &trace.batch, Some(&start)), Probe::NoRepro);
    // Removing one neighbor leaves PaintFinish Changed, but the mutually
    // unique resolved connection set and authored effect are different.
    assert_eq!(
        probe(&trace, &trace.batch[1..], Some(&start)),
        Probe::Invalid("retained command target/effect changed")
    );

    let (trace, start) = captured_trace(&[], &[paint(1, 0), paint(2, 1)]);
    assert_eq!(probe(&trace, &trace.batch, Some(&start)), Probe::NoRepro);
    // The second paint still makes exactly floor 2, regardless of the earlier
    // cursor. Do not mistake the irrelevant watermark difference for retargeting.
    assert_eq!(
        probe(&trace, &trace.batch[1..], Some(&start)),
        Probe::NoRepro
    );
}

#[test]
fn failure_matching_uses_property_reference_and_discrepancy() {
    let start = Dungeon::default();
    let edits = [Edit::Paint(NodeId(1), Cell::new(0, 0, 0))];
    let expected = start.edited(&edits);
    // A concrete result that loses a requested floor; the normal validator names that
    // specific mismatch. The independent real product mutation is an additional control.
    let wrong = Ok(start.clone());
    let result = || validate_case(&start, &edits, &expected, &wrong);
    let identity = *result().unwrap_err().identity;
    assert_eq!(identity.property, Property::BatchRecords);
    assert_eq!(identity.reference, Outcome::Changed);
    let Discrepancy::Records(deltas) = &identity.discrepancy else {
        panic!("expected record delta");
    };
    assert_eq!(
        deltas.iter().map(|delta| delta.field).collect::<Vec<_>>(),
        [RecordField::NodeWatermark, RecordField::Floors]
    );
    assert_eq!(deltas[0].actual, "None");
    assert_eq!(deltas[0].expected, "Some(1)");
    assert_eq!(deltas[1].actual, "[]");
    assert_eq!(
        deltas[1].expected,
        format!("{:?}", expected.as_ref().unwrap().records().floors)
    );
    assert!(matches!(
        classify(result(), Some(&identity)),
        Probe::SameFailure(_)
    ));
    let mut other = identity.clone();
    other.property = Property::BatchState;
    assert!(matches!(
        classify(result(), Some(&other)),
        Probe::OtherFailure(_)
    ));
    let mut other = identity.clone();
    other.reference = Outcome::Unchanged;
    assert!(matches!(
        classify(result(), Some(&other)),
        Probe::OtherFailure(_)
    ));
    let another_edit = [Edit::Paint(NodeId(2), Cell::new(0, 0, 0))];
    let another_expected = start.edited(&another_edit);
    let other = *validate_case(&start, &another_edit, &another_expected, &wrong)
        .unwrap_err()
        .identity;
    assert_eq!(other.property, identity.property);
    assert_eq!(other.reference, identity.reference);
    assert!(matches!(
        classify(result(), Some(&other)),
        Probe::OtherFailure(_)
    ));
    let reordered = [
        (NodeId(1), Cell::new(0, 0, 0)),
        (NodeId(2), Cell::new(1, 0, 0)),
    ];
    let reversed = [reordered[1], reordered[0]];
    let delta = RecordDelta::rows(RecordField::Floors, &reordered, &reversed).unwrap();
    assert_eq!(delta.actual, format!("{reordered:?}"));
    assert_eq!(delta.expected, format!("{reversed:?}"));
    let hidden = CaseFailure::new(
        Property::BatchState,
        Outcome::Changed,
        Discrepancy::HiddenState,
        &true,
        &false,
    );
    let hidden_identity = hidden.identity.as_ref().clone();
    assert_eq!(
        classify(Err(hidden), Some(&hidden_identity)),
        Probe::UnclassifiedState
    );
    assert_eq!(
        classify(
            validate_case(&start, &edits, &expected, &expected),
            Some(&identity)
        ),
        Probe::NoRepro
    );
}

#[test]
fn shrink_preserves_order_and_can_delete_nonmonotone_groups() {
    let mut attempted = Vec::new();
    let original = [1, 2, 3, 4];
    let other = FailureIdentity {
        property: Property::SeedUndo,
        reference: Outcome::Changed,
        discrepancy: Discrepancy::False,
    };
    let result = reduce(&original, 128, None, |steps| {
        attempted.push(steps.to_vec());
        match steps {
            [1, 2, 3, 4] | [1, 4] => Probe::SameFailure("same".into()),
            [1] => Probe::OtherFailure(Box::new(other.clone())),
            [4] => Probe::Invalid("stale ID"),
            _ => Probe::NoRepro,
        }
    });
    // No single deletion from the original reproduces, but deleting [2,3] does.
    assert_eq!(original, [1, 2, 3, 4]);
    assert_eq!(result.steps, [1, 4]);
    assert_eq!(result.stop, Stop::OneMinimal);
    assert_eq!(result.replays, attempted.len());
    let (pairs, remainder) = attempted.as_chunks::<2>();
    assert!(remainder.is_empty());
    assert!(pairs.iter().all(|pair| pair[0] == pair[1]));
    assert!(attempted
        .iter()
        .all(|candidate| candidate.windows(2).all(|w| w[0] < w[1])));
    assert!(attempted.ends_with(&[vec![], vec![], vec![4], vec![4], vec![1], vec![1]]));
}

#[test]
fn shrink_reports_budget_nonreproduction_and_unclassified_or_unstable_probes() {
    let original = [1, 2];
    let result = reduce(&original, 3, None, |_| Probe::SameFailure("same".into()));
    assert_eq!(result.replays, 2);
    assert_eq!(result.steps, original);
    assert_eq!(result.stop, Stop::BudgetExhausted);

    let mut attempted = Vec::new();
    let result = reduce(&original, 4, Some("same".into()), |steps| {
        attempted.push(steps.to_vec());
        Probe::SameFailure("same".into())
    });
    assert_eq!(attempted, [Vec::<i32>::new(), Vec::new()]);
    assert_eq!(result.replays, 4); // includes the two already-sealed original replays
    assert!(result.steps.is_empty());
    assert_eq!(result.stop, Stop::OneMinimal);

    let result = reduce(&original, 128, None, |_| Probe::NoRepro);
    assert_eq!(result.replays, 2);
    assert_eq!(result.steps, original);
    assert_eq!(result.stop, Stop::OriginalNotReproduced(Probe::NoRepro));

    let mut calls = 0;
    let result = reduce(&original, 128, None, |_| {
        calls += 1;
        if calls < 4 {
            Probe::SameFailure("same".into())
        } else {
            Probe::NoRepro
        }
    });
    assert_eq!(result.replays, 4);
    assert_eq!(result.steps, original);
    assert_eq!(result.stop, Stop::Nondeterministic);

    let result = reduce(&original, 128, None, |steps| {
        if steps == original {
            Probe::SameFailure("same".into())
        } else {
            Probe::UnclassifiedPanic
        }
    });
    assert_eq!(result.replays, 4);
    assert_eq!(result.steps, original);
    assert_eq!(result.stop, Stop::UnclassifiedPanic);
}
