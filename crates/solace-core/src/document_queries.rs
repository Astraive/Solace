//! Bounded, read-only queries over one authority-minted revisioned snapshot.
//!
//! This native API is entirely caller-invoked. It neither opens a session nor
//! subscribes, mutates, acknowledges, caches, indexes or executes a query on
//! the ordinary edit path. An exact historical expectation may still read an
//! old immutable capture; a caller's different current context may not rebind
//! that capture. No portable query encoding or host permission is implied.
use crate::{
    block_store::{LookupError, Parent},
    model::{Block, BlockId, BlockProperties, BlockType, DocumentSnapshot, HeadingLevel},
    rich_text::{Mark, MarkRun},
    snapshot::RevisionedSnapshot,
    text_offsets::{Boundary, OffsetError, OffsetUnit, TextOffset, TextOffsets},
    transactions::TransactionContext,
};

pub const MAX_QUERY_VISITS: usize = 10_000;
pub const MAX_QUERY_RESULTS: usize = 512;
pub const MAX_QUERY_DEPTH: usize = 128;
pub const MAX_QUERY_TEXT_BYTES: usize = 1_048_576;

/// Limits are per explicit cursor in inspected-block/run units and returned
/// items, rather than elapsed time. Zero is a valid explicit cap.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    pub results: usize,
    pub visits: usize,
}

impl Limits {
    fn checked(self) -> Result<Self, QueryError> {
        if self.results > MAX_QUERY_RESULTS || self.visits > MAX_QUERY_VISITS {
            return Err(QueryError::InvalidBudget);
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueryError {
    SchemaMismatch,
    ProfileMismatch,
    ForeignContext,
    StaleRevision,
    UnknownBlock,
    InvalidRange,
    InvalidBudget,
    UnsupportedBlock,
    TextBudget,
    Offset(OffsetError),
    InconsistentSnapshot,
}

fn lookup_error(error: LookupError) -> QueryError {
    match error {
        LookupError::UnknownBlock => QueryError::UnknownBlock,
        LookupError::DetachedBlock | LookupError::InconsistentIndex => {
            QueryError::InconsistentSnapshot
        }
    }
}

/// Explicit, sticky terminal. A limit is not a claim that there are no further
/// matching items. InconsistentSnapshot can only arise from a broken already
/// admitted immutable index, never a guessed neighbor or partial result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Terminal {
    Complete,
    ResultLimit,
    WorkBudget,
    InconsistentSnapshot,
}

pub enum CursorStep<T> {
    Item(T),
    End(Terminal),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CursorStats {
    pub visits: usize,
    pub results: usize,
}

struct Tracker {
    limits: Limits,
    stats: CursorStats,
    terminal: Option<Terminal>,
}

impl Tracker {
    fn new(limits: Limits) -> Self {
        Self {
            limits,
            stats: CursorStats {
                visits: 0,
                results: 0,
            },
            terminal: None,
        }
    }

    fn finish(&mut self, terminal: Terminal) -> Terminal {
        *self.terminal.get_or_insert(terminal)
    }

    fn before(&mut self, remaining: bool) -> Option<Terminal> {
        if let Some(terminal) = self.terminal {
            return Some(terminal);
        }
        if !remaining {
            return Some(self.finish(Terminal::Complete));
        }
        if self.stats.results == self.limits.results {
            return Some(self.finish(Terminal::ResultLimit));
        }
        if self.stats.visits == self.limits.visits {
            return Some(self.finish(Terminal::WorkBudget));
        }
        None
    }

    fn charge(&mut self) -> bool {
        if self.stats.visits == self.limits.visits {
            self.finish(Terminal::WorkBudget);
            return false;
        }
        self.stats.visits += 1;
        true
    }
}

/// Immutable typed metadata and borrowed extant ordinary data, with the
/// exact capture context. Reading these borrowed fields does not clone
/// text, iterate marks or allocate context. The explicit mark-range cursor
/// below validates and charges actual match work separately.
pub struct BlockInfo<'a> {
    pub context: &'a TransactionContext,
    pub id: &'a BlockId,
    pub kind: BlockType,
    pub properties: BlockProperties,
    pub text: Option<&'a str>,
    pub text_bytes: Option<usize>,
    pub mark_runs: &'a [MarkRun],
}

fn info<'a>(context: &'a TransactionContext, block: &'a Block) -> BlockInfo<'a> {
    let text = block.text();
    BlockInfo {
        context,
        id: block.id(),
        kind: block.block_type(),
        properties: block.properties(),
        text,
        text_bytes: text.map(str::len),
        mark_runs: block.rich_text().map_or(&[], |rich| rich.runs()),
    }
}

#[derive(Clone, Copy, Default)]
pub struct Filter {
    pub kind: Option<BlockType>,
    pub heading_level: Option<HeadingLevel>,
    pub mark: Option<Mark>,
}

/// A preorder interval is half-open semantic ordinal range of THIS
/// immutable capture, not an address into a physical block store. Descendant
/// order follows actual child lists depth-first, excluding the starting
/// block. Depth zero therefore denotes an empty descendant region.
pub enum Region<'q> {
    Preorder {
        start: usize,
        end: usize,
    },
    Descendants {
        target: &'q BlockId,
        max_depth: usize,
    },
}

pub struct Neighbors<'a> {
    pub context: &'a TransactionContext,
    pub previous: Option<&'a BlockId>,
    pub next: Option<&'a BlockId>,
    pub visits: usize,
    pub terminal: Terminal,
}

pub struct MarkInfo<'a> {
    pub context: &'a TransactionContext,
    pub block_id: &'a BlockId,
    pub run: MarkRun,
    pub start: Boundary,
    pub end: Boundary,
}

/// Private borrow of an actual authority-minted pair, never a separately
/// supplied/forgeable context + model combination.
pub struct Queries<'a> {
    capture: &'a RevisionedSnapshot,
}

impl<'a> Queries<'a> {
    /// Same mismatch precedence as checked transaction context: exact
    /// schema/profile, document ID and opaque lineage, then revision.
    pub fn bind(
        capture: &'a RevisionedSnapshot,
        expected: &TransactionContext,
    ) -> Result<Self, QueryError> {
        let context = capture.context();
        if context.schema_identity != expected.schema_identity {
            return Err(QueryError::SchemaMismatch);
        }
        if context.validation_profile != expected.validation_profile {
            return Err(QueryError::ProfileMismatch);
        }
        if context.document_id != expected.document_id || !context.same_lineage(expected) {
            return Err(QueryError::ForeignContext);
        }
        if context.base_revision != expected.base_revision {
            return Err(QueryError::StaleRevision);
        }
        let view = capture.view();
        if view.revision() != context.base_revision
            || view.schema_identity() != &context.schema_identity
            || view.validation_profile() != context.validation_profile
            || view.model().document_id() != &context.document_id
        {
            return Err(QueryError::InconsistentSnapshot);
        }
        Ok(Self { capture })
    }

    pub fn context(&self) -> &'a TransactionContext {
        self.capture.context()
    }

    fn model(&self) -> &'a DocumentSnapshot {
        self.capture.view().model()
    }

    /// Fixed indexed single lookup, not a cursor or a full scan.
    pub fn block(&self, id: &BlockId) -> Result<BlockInfo<'a>, QueryError> {
        Ok(info(
            self.context(),
            self.model().lookup(id).map_err(lookup_error)?,
        ))
    }

    pub fn parent(&self, id: &BlockId) -> Result<&'a Parent, QueryError> {
        self.model().parent_of(id).map_err(lookup_error)
    }

    /// Explicit charged search of actual same-parent siblings. The index
    /// lookup and adjacent access after exact identity match are fixed setup
    /// and direct reads. No partial neighbor on uncompleted search.
    pub fn neighbors(&self, id: &BlockId, max_visits: usize) -> Result<Neighbors<'a>, QueryError> {
        if max_visits > MAX_QUERY_VISITS {
            return Err(QueryError::InvalidBudget);
        }
        let parent = self.parent(id)?;
        let siblings = self
            .model()
            .ordered_children(parent)
            .map_err(lookup_error)?;
        for (index, sibling) in siblings.iter().take(max_visits).enumerate() {
            if sibling == id {
                return Ok(Neighbors {
                    context: self.context(),
                    previous: index.checked_sub(1).and_then(|i| siblings.get(i)),
                    next: siblings.get(index + 1),
                    visits: index + 1,
                    terminal: Terminal::Complete,
                });
            }
        }
        if max_visits >= siblings.len() {
            return Err(QueryError::InconsistentSnapshot);
        }
        Ok(Neighbors {
            context: self.context(),
            previous: None,
            next: None,
            visits: max_visits,
            terminal: Terminal::WorkBudget,
        })
    }

    pub fn children(&self, parent: &Parent, limits: Limits) -> Result<BlockCursor<'a>, QueryError> {
        let limits = limits.checked()?;
        let ids = self
            .model()
            .ordered_children(parent)
            .map_err(lookup_error)?;
        Ok(self.cursor(Walk::Children(ids), Filter::default(), limits))
    }

    pub fn ancestors(&self, id: &BlockId, limits: Limits) -> Result<BlockCursor<'a>, QueryError> {
        let limits = limits.checked()?;
        let next = match self.parent(id)? {
            Parent::Root => None,
            Parent::Block(parent) => Some(parent),
        };
        Ok(self.cursor(Walk::Ancestors(next), Filter::default(), limits))
    }

    pub fn region(
        &self,
        region: Region<'_>,
        filter: Filter,
        limits: Limits,
    ) -> Result<BlockCursor<'a>, QueryError> {
        let limits = limits.checked()?;
        let walk = match region {
            Region::Preorder { start, end } => {
                let rows = self
                    .model()
                    .blocks()
                    .get(start..end)
                    .ok_or(QueryError::InvalidRange)?;
                Walk::Preorder(rows)
            }
            Region::Descendants { target, max_depth } => {
                if max_depth > MAX_QUERY_DEPTH {
                    return Err(QueryError::InvalidBudget);
                }
                let root = self.model().lookup(target).map_err(lookup_error)?;
                let frames = if max_depth == 0 || root.child_ids().is_empty() {
                    vec![]
                } else {
                    vec![Frame {
                        remaining: root.child_ids(),
                        depth: 1,
                    }]
                };
                Walk::Descendants { frames, max_depth }
            }
        };
        Ok(self.cursor(walk, filter, limits))
    }

    fn cursor(&self, walk: Walk<'a>, filter: Filter, limits: Limits) -> BlockCursor<'a> {
        BlockCursor {
            context: self.context(),
            model: self.model(),
            walk,
            filter,
            tracker: Tracker::new(limits),
        }
    }

    /// Checked text-range query. Whole exact scalar text is budgeted BEFORE
    /// one actual TextOffsets index build. The tagged start and end must
    /// resolve exactly on the same text. No reverse/nearest/clamp.
    /// Return original overlapping canonical runs in their existing order,
    /// not clipped or newly normalized output; each examined run costs one.
    pub fn marks(
        &self,
        id: &BlockId,
        from: TextOffset,
        to: TextOffset,
        text_byte_cap: usize,
        mark: Option<Mark>,
        limits: Limits,
    ) -> Result<MarkCursor<'a>, QueryError> {
        let limits = limits.checked()?;
        if text_byte_cap > MAX_QUERY_TEXT_BYTES {
            return Err(QueryError::InvalidBudget);
        }
        let block = self.model().lookup(id).map_err(lookup_error)?;
        let rich = block.rich_text().ok_or(QueryError::UnsupportedBlock)?;
        if rich.text().len() > text_byte_cap {
            return Err(QueryError::TextBudget);
        }
        let offsets = TextOffsets::try_new(rich.text()).map_err(QueryError::Offset)?;
        let start = offsets
            .resolve(from)
            .map_err(QueryError::Offset)?
            .utf8_byte() as usize;
        let end = offsets.resolve(to).map_err(QueryError::Offset)?.utf8_byte() as usize;
        if start > end {
            return Err(QueryError::InvalidRange);
        }
        let runs = if start == end { &[] } else { rich.runs() };
        Ok(MarkCursor {
            context: self.context(),
            block_id: block.id(),
            offsets,
            start,
            end,
            mark,
            runs,
            tracker: Tracker::new(limits),
        })
    }
}

struct Frame<'a> {
    remaining: &'a [BlockId],
    depth: usize,
}

/// A lazy walk, retaining only an immutable slice or one frame per actual
/// bounded ancestor depth. No full-tree copy or wide push of siblings.
enum Walk<'a> {
    Preorder(&'a [Block]),
    Children(&'a [BlockId]),
    Ancestors(Option<&'a BlockId>),
    Descendants {
        frames: Vec<Frame<'a>>,
        max_depth: usize,
    },
}

impl<'a> Walk<'a> {
    /// Inspect only borrowed slice extents, popping already exhausted
    /// frames; no candidate block is looked up before a visit is charged.
    fn remaining(&mut self) -> bool {
        match self {
            Self::Preorder(rows) => !rows.is_empty(),
            Self::Children(ids) => !ids.is_empty(),
            Self::Ancestors(next) => next.is_some(),
            Self::Descendants { frames, .. } => {
                while frames
                    .last()
                    .is_some_and(|frame| frame.remaining.is_empty())
                {
                    frames.pop();
                }
                !frames.is_empty()
            }
        }
    }

    fn next(&mut self, model: &'a DocumentSnapshot) -> Result<&'a Block, QueryError> {
        // Only called after remaining() and a successful work charge.
        match self {
            Self::Preorder(rows) => {
                let (block, rest) = rows.split_first().ok_or(QueryError::InconsistentSnapshot)?;
                *rows = rest;
                Ok(block)
            }
            Self::Children(ids) => {
                let (id, rest) = ids.split_first().ok_or(QueryError::InconsistentSnapshot)?;
                *ids = rest;
                model
                    .lookup(id)
                    .map_err(|_| QueryError::InconsistentSnapshot)
            }
            Self::Ancestors(next) => {
                let id = next.take().ok_or(QueryError::InconsistentSnapshot)?;
                let block = model
                    .lookup(id)
                    .map_err(|_| QueryError::InconsistentSnapshot)?;
                *next = match model
                    .parent_of(id)
                    .map_err(|_| QueryError::InconsistentSnapshot)?
                {
                    Parent::Root => None,
                    Parent::Block(parent) => Some(parent),
                };
                Ok(block)
            }
            Self::Descendants { frames, max_depth } => {
                let frame = frames.last_mut().ok_or(QueryError::InconsistentSnapshot)?;
                let (id, rest) = frame
                    .remaining
                    .split_first()
                    .ok_or(QueryError::InconsistentSnapshot)?;
                frame.remaining = rest;
                let depth = frame.depth;
                let block = model
                    .lookup(id)
                    .map_err(|_| QueryError::InconsistentSnapshot)?;
                if depth < *max_depth && !block.child_ids().is_empty() {
                    frames.push(Frame {
                        remaining: block.child_ids(),
                        depth: depth + 1,
                    });
                }
                Ok(block)
            }
        }
    }
}

pub struct BlockCursor<'a> {
    context: &'a TransactionContext,
    model: &'a DocumentSnapshot,
    walk: Walk<'a>,
    filter: Filter,
    tracker: Tracker,
}

impl<'a> BlockCursor<'a> {
    pub fn context(&self) -> &'a TransactionContext {
        self.context
    }
    pub fn stats(&self) -> CursorStats {
        self.tracker.stats
    }

    /// One actual examined block costs one visit. Requested mark predicate
    /// examines existing canonical runs in order, costs one per examined
    /// run, and stops at first exact matching known mark. Kind then heading
    /// predicate may rule out a block first without mark scan. Exhaustion
    /// mid-predicate is an explicit sticky budget stop, not a skipped match.
    pub fn step(&mut self) -> CursorStep<BlockInfo<'a>> {
        loop {
            if let Some(terminal) = self.tracker.terminal {
                return CursorStep::End(terminal);
            }
            if let Some(terminal) = self.tracker.before(self.walk.remaining()) {
                return CursorStep::End(terminal);
            }
            if !self.tracker.charge() {
                return CursorStep::End(Terminal::WorkBudget);
            }
            let Ok(block) = self.walk.next(self.model) else {
                return CursorStep::End(self.tracker.finish(Terminal::InconsistentSnapshot));
            };
            if self
                .filter
                .kind
                .is_some_and(|kind| kind != block.block_type())
            {
                continue;
            }
            if self
                .filter
                .heading_level
                .is_some_and(|level| block.properties() != BlockProperties::Heading { level })
            {
                continue;
            }
            if let Some(mark) = self.filter.mark {
                let mut found = false;
                if let Some(rich) = block.rich_text() {
                    for run in rich.runs() {
                        if !self.tracker.charge() {
                            return CursorStep::End(Terminal::WorkBudget);
                        }
                        if run.marks().contains(mark) {
                            found = true;
                            break;
                        }
                    }
                }
                if !found {
                    continue;
                }
            }
            self.tracker.stats.results += 1;
            return CursorStep::Item(info(self.context, block));
        }
    }
}

pub struct MarkCursor<'a> {
    context: &'a TransactionContext,
    block_id: &'a BlockId,
    offsets: TextOffsets<'a>,
    start: usize,
    end: usize,
    mark: Option<Mark>,
    runs: &'a [MarkRun],
    tracker: Tracker,
}

impl<'a> MarkCursor<'a> {
    pub fn context(&self) -> &'a TransactionContext {
        self.context
    }
    pub fn stats(&self) -> CursorStats {
        self.tracker.stats
    }

    /// One visit per inspected canonical run, including out-of-range and
    /// requested-mark misses. Return full canonical run and equivalent
    /// exact tagged endpoints (constant number of index lookups against the
    /// one byte-bounded current text index). No further work after terminal.
    pub fn step(&mut self) -> CursorStep<MarkInfo<'a>> {
        loop {
            if let Some(terminal) = self.tracker.before(!self.runs.is_empty()) {
                return CursorStep::End(terminal);
            }
            if !self.tracker.charge() {
                return CursorStep::End(Terminal::WorkBudget);
            }
            let Some((&run, rest)) = self.runs.split_first() else {
                return CursorStep::End(self.tracker.finish(Terminal::InconsistentSnapshot));
            };
            self.runs = rest;
            if run.end_byte() <= self.start || run.start_byte() >= self.end {
                continue;
            }
            if self.mark.is_some_and(|mark| !run.marks().contains(mark)) {
                continue;
            }
            let resolve = |n: usize| {
                i64::try_from(n).ok().and_then(|n| {
                    self.offsets
                        .resolve(TextOffset::new(OffsetUnit::Utf8Byte, n))
                        .ok()
                })
            };
            let (Some(start), Some(end)) = (resolve(run.start_byte()), resolve(run.end_byte()))
            else {
                return CursorStep::End(self.tracker.finish(Terminal::InconsistentSnapshot));
            };
            self.tracker.stats.results += 1;
            return CursorStep::Item(MarkInfo {
                context: self.context,
                block_id: self.block_id,
                run,
                start,
                end,
            });
        }
    }
}
