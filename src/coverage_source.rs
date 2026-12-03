//! Coverage-only offsets for loader edits, kept separate from authored source maps.
use std::cell::RefCell;

#[derive(Default)]
pub(crate) struct Trace(Vec<Stage>);
struct Edit {
    generated: (usize, usize),
    original: (usize, usize),
}
struct Stage(Vec<Edit>);
thread_local! { static ACTIVE: RefCell<Vec<Vec<Stage>>> = const { RefCell::new(Vec::new()) }; }
struct Capture;
impl Drop for Capture {
    fn drop(&mut self) {
        ACTIVE.with(|stack| {
            stack.borrow_mut().pop();
        });
    }
}
pub(crate) fn capture<T>(run: impl FnOnce() -> T) -> (T, Trace) {
    ACTIVE.with(|stack| stack.borrow_mut().push(Vec::new()));
    let guard = Capture;
    let result = run();
    let stages = ACTIVE.with(|stack| std::mem::take(stack.borrow_mut().last_mut().unwrap()));
    drop(guard);
    (result, Trace(stages))
}
pub(crate) fn active() -> bool {
    ACTIVE.with(|stack| !stack.borrow().is_empty())
}
pub(crate) fn record(source: &str, edits: &[(u32, u32, String)]) {
    if !active() || edits.is_empty() {
        return;
    }
    let mut sorted: Vec<_> = edits.iter().collect();
    sorted.sort_by_key(|edit| (edit.0, edit.1));
    let mut cursor = 0;
    let mut original = 0;
    let mut generated = 0;
    let mut mapped = Vec::new();
    for (start, end, text) in sorted {
        let (start, end) = (*start as usize, *end as usize);
        let gap = source[cursor..start].encode_utf16().count();
        original += gap;
        generated += gap;
        let old_end = original + source[start..end].encode_utf16().count();
        let new_end = generated + text.encode_utf16().count();
        mapped.push(Edit {
            generated: (generated, new_end),
            original: (original, old_end),
        });
        cursor = end;
        original = old_end;
        generated = new_end;
    }
    ACTIVE.with(|stack| stack.borrow_mut().last_mut().unwrap().push(Stage(mapped)));
}
pub(crate) fn inserted(source: &str, at: usize, text: &str) {
    if active() && !text.is_empty() {
        record(source, &[(at as u32, at as u32, text.to_owned())]);
    }
}
impl Stage {
    fn offset(&self, offset: usize) -> Option<usize> {
        let index = self.0.partition_point(|edit| edit.generated.0 <= offset);
        let Some(edit) = index.checked_sub(1).map(|i| &self.0[i]) else {
            return Some(offset);
        };
        if offset < edit.generated.1 {
            return (edit.original.0 != edit.original.1).then_some(edit.original.0);
        }
        Some(offset - edit.generated.1 + edit.original.1)
    }
}
impl Trace {
    pub(crate) fn offset(&self, mut offset: usize) -> Option<usize> {
        for stage in self.0.iter().rev() {
            offset = stage.offset(offset)?;
        }
        Some(offset)
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edits_compose_in_utf16_without_mapping_injected_helpers() {
        let (_, trace) = capture(|| {
            record("😀x\ny", &[(4, 5, "long".into())]);
            inserted("😀long\ny", 0, "const n=1;");
            inserted("const n=1;😀long\ny", "const n=1;😀long\ny".len(), "helper");
        });
        assert_eq!(trace.offset(0), None);
        assert_eq!(trace.offset(10), Some(0));
        assert_eq!(trace.offset(12), Some(2));
        assert_eq!(trace.offset(17), Some(4));
    }
    #[test]
    fn nested_and_panicking_captures_restore_the_outer_trace() {
        let (_, outer) = capture(|| {
            let (_, inner) = capture(|| inserted("abc", 0, "x"));
            assert_eq!(inner.offset(1), Some(0));
            let _ = std::panic::catch_unwind(|| capture(|| panic!("probe")));
            record("abc", &[(1, 2, "long".into())]);
        });
        assert_eq!(outer.offset(5), Some(2));
        assert!(!active());
        record("abc", &[(0, 1, "x".into())]);
    }
}
