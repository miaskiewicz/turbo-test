//! Vue-only projection from compiler JavaScript coordinates to authored SFC/block sources.
use super::{BranchCC, OrigPos, PerFile, ScriptMeta};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub(super) struct Compilation {
    pub(super) source: String,
    pub(super) mappings: String,
    pub(super) projection: Arc<Projection>,
}
thread_local! {
    static COMPILED: RefCell<HashMap<PathBuf, Arc<Compilation>>> = RefCell::new(HashMap::new());
}

/// The map is kept with this worker's compiled component, never inferred from HTML.
pub(crate) fn register(file: &Path, value: &Value) -> Result<(), String> {
    let source = text(value, "source")?.to_owned();
    let mappings = text(&value["generatedMap"], "mappings")?.to_owned();
    let projection = Arc::new(Projection::new(&value["map"])?);
    let compiled = Arc::new(Compilation {
        source,
        mappings,
        projection,
    });
    COMPILED.with(|cache| cache.borrow_mut().insert(file.to_owned(), compiled));
    Ok(())
}

pub(super) fn compiled(file: &Path) -> Option<Arc<Compilation>> {
    COMPILED.with(|cache| cache.borrow().get(file).cloned())
}

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("Vue coverage map requires string {key}"))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Position {
    source: usize,
    line: u32,
    column: u32,
}
#[derive(Clone, Debug, PartialEq)]
struct Segment {
    column: u32,
    original: Option<Position>,
}
struct Source {
    path: PathBuf,
    lines: Vec<u32>,
}

pub(super) struct Projection {
    sources: Vec<Source>,
    rows: Vec<Vec<Segment>>,
}
impl Projection {
    fn new(map: &Value) -> Result<Self, String> {
        let sources = map_sources(map)?;
        let rows = decode(text(map, "mappings")?, sources.len())?;
        let projection = Self { sources, rows };
        projection.validate()?;
        Ok(projection)
    }

    fn validate(&self) -> Result<(), String> {
        let valid = self
            .rows
            .iter()
            .flatten()
            .filter_map(|segment| segment.original)
            .all(|position| {
                self.sources[position.source]
                    .lines
                    .get(position.line as usize)
                    .is_some_and(|&length| position.column <= length)
            });
        if valid {
            Ok(())
        } else {
            Err("Vue coverage mapping exceeds its source content".into())
        }
    }

    fn position(&self, (line, column): OrigPos) -> Option<(&Source, OrigPos)> {
        let row = self.rows.get(line as usize)?;
        let index = row
            .partition_point(|segment| segment.column <= column)
            .checked_sub(1)?;
        let position = row[index].original?;
        let source = &self.sources[position.source];
        source_allowed(&source.path).then_some((source, (position.line, position.column)))
    }

    fn first_mapped(&self, start: OrigPos, end: OrigPos) -> Option<(&Source, OrigPos)> {
        self.rows
            .iter()
            .enumerate()
            .skip(start.0 as usize)
            .take_while(|(line, _)| *line <= end.0 as usize)
            .flat_map(|(line, row)| row.iter().map(move |segment| (line as u32, segment.column)))
            .filter(|&position| position >= start && position < end)
            .find_map(|position| self.position(position))
    }

    fn branch_position(&self, branch: &BranchCC) -> Option<(&Source, OrigPos)> {
        if let Some(position) = self.position(branch.decision) {
            return Some(position);
        }
        let end = branch
            .arms
            .iter()
            .copied()
            .filter(|&position| position > branch.decision)
            .min()?;
        self.first_mapped(branch.decision, end)
    }

    fn line(&self, position: OrigPos, count: u64) {
        if let Some((source, (line, _))) = self.position(position) {
            super::record(&source.path, line + 1, count);
        }
    }

    pub(super) fn function(&self, position: Option<OrigPos>, name: &str, count: u64) {
        if let Some((source, (line, _))) = position.and_then(|position| self.position(position)) {
            let name = if name.is_empty() { "(anonymous)" } else { name };
            super::record_fn(&source.path, line + 1, name, count);
        }
    }
}

fn map_sources(map: &Value) -> Result<Vec<Source>, String> {
    let names = map["sources"]
        .as_array()
        .ok_or("Vue coverage map requires sources")?;
    let contents = map["sourcesContent"]
        .as_array()
        .ok_or("Vue coverage map requires sourcesContent")?;
    if names.len() != contents.len() {
        return Err("Vue coverage source/content lengths differ".into());
    }
    names.iter().zip(contents).map(source).collect()
}

fn source((name, content): (&Value, &Value)) -> Result<Source, String> {
    let path = PathBuf::from(
        name.as_str()
            .ok_or("Vue coverage source path must be a string")?,
    );
    if !path.is_absolute() || path.file_name().is_none() {
        return Err("Vue coverage source paths must be absolute".into());
    }
    let content = content
        .as_str()
        .ok_or("Vue coverage source content must be a string")?
        .to_owned();
    super::scan_ignore_directive(&path, &content);
    let lines = content
        .split('\n')
        .map(|line| line.encode_utf16().count() as u32)
        .collect();
    Ok(Source { path, lines })
}

fn source_allowed(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let name = name.to_string_lossy();
    !path
        .components()
        .any(|part| part.as_os_str() == "node_modules")
        && !name.contains(".test.")
        && !name.contains(".spec.")
}

#[derive(Default)]
struct State {
    generated: i64,
    source: i64,
    line: i64,
    column: i64,
}
fn decode(mappings: &str, sources: usize) -> Result<Vec<Vec<Segment>>, String> {
    let mut state = State::default();
    mappings
        .split(';')
        .map(|line| {
            state.generated = 0;
            line.split(',')
                .filter(|part| !part.is_empty())
                .map(|part| segment(part, &mut state, sources))
                .collect()
        })
        .collect()
}

fn values(part: &str) -> Result<Vec<i64>, String> {
    let mut pending = (0u64, 0u32);
    let mut output = Vec::new();
    for value in part.bytes() {
        let digit = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
            .iter()
            .position(|&candidate| candidate == value)
            .ok_or("Invalid Vue coverage mapping character")? as u64;
        if let Some(value) = advance(digit, &mut pending)? {
            output.push(value);
        }
    }
    if pending.1 != 0 {
        return Err("Unterminated Vue coverage mapping value".into());
    }
    if !matches!(output.len(), 1 | 4 | 5) {
        return Err("Invalid Vue coverage mapping segment".into());
    }
    Ok(output)
}

fn advance(digit: u64, pending: &mut (u64, u32)) -> Result<Option<i64>, String> {
    let value = (digit & 31)
        .checked_shl(pending.1)
        .ok_or("Vue coverage mapping overflows")?;
    if value.checked_shr(pending.1) != Some(digit & 31) {
        return Err("Vue coverage mapping overflows".into());
    }
    pending.0 = pending
        .0
        .checked_add(value)
        .ok_or("Vue coverage mapping overflows")?;
    if digit & 32 != 0 {
        pending.1 += 5;
        return Ok(None);
    }
    let value = (pending.0 >> 1) as i64;
    let value = if pending.0 & 1 == 0 { value } else { -value };
    *pending = (0, 0);
    Ok(Some(value))
}

fn segment(part: &str, state: &mut State, sources: usize) -> Result<Segment, String> {
    let values = values(part)?;
    let column = generated_column(values[0], state)?;
    let original = if values.len() == 1 {
        None
    } else {
        Some(original(&values, state, sources)?)
    };
    Ok(Segment { column, original })
}

fn generated_column(delta: i64, state: &mut State) -> Result<u32, String> {
    let next = state
        .generated
        .checked_add(delta)
        .ok_or("Vue coverage generated column overflows")?;
    if next < state.generated {
        return Err("Unsorted Vue coverage mappings".into());
    }
    state.generated = next;
    u32::try_from(next).map_err(|_| "Vue coverage generated column overflows".into())
}

fn original(values: &[i64], state: &mut State, sources: usize) -> Result<Position, String> {
    advance_original(values, state)?;
    checked_position(state, sources)
}

fn advance_original(values: &[i64], state: &mut State) -> Result<(), String> {
    state.source = state
        .source
        .checked_add(values[1])
        .ok_or("Vue coverage source index overflows")?;
    state.line = state
        .line
        .checked_add(values[2])
        .ok_or("Vue coverage source line overflows")?;
    state.column = state
        .column
        .checked_add(values[3])
        .ok_or("Vue coverage source column overflows")?;
    Ok(())
}

fn checked_position(state: &State, sources: usize) -> Result<Position, String> {
    let source = usize::try_from(state.source).map_err(|_| "Negative Vue coverage source index")?;
    if source >= sources {
        return Err("Unknown Vue coverage source index".into());
    }
    let line = u32::try_from(state.line).map_err(|_| "Vue coverage source line overflows")?;
    let column = u32::try_from(state.column).map_err(|_| "Vue coverage source column overflows")?;
    Ok(Position {
        source,
        line,
        column,
    })
}

/// Sample each authored token, rather than assigning generated helper lines to a nearby source.
pub(super) fn lines(meta: &ScriptMeta, ranges: &[(usize, usize, i64)]) {
    let Some(projection) = &meta.vue else { return };
    for (line, segments) in meta.segments.iter().enumerate().skip(meta.header_end) {
        let Some(&start) = meta.line_start.get(line + meta.prefix) else {
            continue;
        };
        for &(column, original_line, original_column) in segments {
            let offset = start + column as usize;
            if let Some(count) = count_at(ranges, offset) {
                projection.line((original_line, original_column), count.max(0) as u64);
            }
        }
    }
}

fn count_at(ranges: &[(usize, usize, i64)], offset: usize) -> Option<i64> {
    ranges
        .iter()
        .filter(|&&(start, end, _)| start <= offset && offset < end)
        .max_by_key(|&&(start, end, _)| (start, std::cmp::Reverse(end)))
        .map(|entry| entry.2)
}

#[derive(Hash, Eq, PartialEq)]
enum Site {
    Statement(OrigPos),
    Branch(OrigPos, usize, bool),
}
static SITES: PerFile<Site, u32> = Mutex::new(None);
fn site_id(file: &Path, site: Site) -> u32 {
    let mut sites = SITES.lock().unwrap();
    let file_sites = sites
        .get_or_insert_with(HashMap::new)
        .entry(file.to_owned())
        .or_default();
    let next = file_sites.len() as u32;
    *file_sites.entry(site).or_insert(next)
}

pub(super) fn branch(
    file: &Path,
    meta: &ScriptMeta,
    branch: &BranchCC,
    block: u32,
    arm: u32,
    reached: bool,
    count: u64,
) {
    let Some(projection) = &meta.vue else {
        return super::record_branch(file, block, arm, branch.decision.0 + 1, reached, count);
    };
    if let Some((source, position)) = projection.branch_position(branch) {
        let block = site_id(
            &source.path,
            Site::Branch(position, branch.arms.len(), branch.implicit_else),
        );
        super::record_branch(&source.path, block, arm, position.0 + 1, reached, count);
    }
}

pub(super) fn statement(file: &Path, meta: &ScriptMeta, position: OrigPos, index: u32, count: u64) {
    let Some(projection) = &meta.vue else {
        return super::record_stmt(file, index, position.0 + 1, count);
    };
    if let Some((source, position)) = projection.position(position) {
        let index = site_id(&source.path, Site::Statement(position));
        super::record_stmt(&source.path, index, position.0 + 1, count);
    }
}

#[cfg(test)]
#[path = "coverage_vue_tests.rs"]
mod tests;

/// Compile unexecuted SFCs too; a failed compiler cannot disappear from the denominator.
pub(super) fn zero_component(file: &Path) -> Result<(), String> {
    crate::vue::load(file, true)?;
    let component = compiled(file).ok_or("Vue coverage compiler returned no projection")?;
    zero(file, &component);
    Ok(())
}

fn zero(file: &Path, component: &Compilation) {
    let (_, rows) = super::parse_mappings_full(&component.mappings);
    for &(_, line, column) in rows.iter().flatten() {
        component.projection.line((line, column), 0);
    }
    let syntax = file.with_extension("vue.ts");
    let (branches, statements) = crate::coverage_branch::extract_all(&syntax, &component.source);
    zero_branches(&component.projection, &component.source, &branches);
    zero_statements(&component.projection, &component.source, &statements);
    for (offset, name) in
        crate::coverage_branch::runtime_function_starts(&syntax, &component.source)
    {
        component.projection.function(
            Some(super::byte_to_linecol(&component.source, offset)),
            &name,
            0,
        );
    }
}

fn zero_branches(
    projection: &Projection,
    source: &str,
    branches: &[crate::coverage_branch::RawBranch],
) {
    for branch in branches {
        let decision = BranchCC {
            decision: super::byte_to_linecol(source, branch.decision),
            arms: branch
                .arms
                .iter()
                .map(|&offset| super::byte_to_linecol(source, offset))
                .collect(),
            implicit_else: branch.implicit_else,
        };
        if let Some((source, position)) = projection.branch_position(&decision) {
            let id = site_id(
                &source.path,
                Site::Branch(position, branch.arms.len(), branch.implicit_else),
            );
            for arm in 0..branch.arms.len() {
                super::record_branch(&source.path, id, arm as u32, position.0 + 1, false, 0);
            }
        }
    }
}

fn zero_statements(projection: &Projection, source: &str, statements: &[u32]) {
    for &offset in statements {
        if let Some((source, position)) =
            projection.position(super::byte_to_linecol(source, offset))
        {
            let id = site_id(&source.path, Site::Statement(position));
            super::record_stmt(&source.path, id, position.0 + 1, 0);
        }
    }
}
