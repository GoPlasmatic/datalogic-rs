//! Path traversal on `DataValue`. Two pairs:
//! - **By segments** (`PathSegment` slice from compiled vars): preferred,
//!   no string parsing.
//! - **By dot-string**: legacy / dynamic paths.
//!
//! Each pair is dedupe'd via a private `_step` helper that does one
//! traversal step; the `_exists` variants are thin `.is_some()` wrappers
//! over the value-returning core.

use super::DataValue;
use super::lookup::{
    ORDERED_PROBE_MIN_PAIRS, linear_object_lookup_field, object_lookup_field,
    sorted_object_lookup_field,
};
use crate::node::PathSegment;

/// Take one traversal step by `PathSegment`. Tight loop body — must always
/// inline so the cross-module callers in `variable.rs` see a flat walk.
#[inline(always)]
fn step_segment<'a>(cur: &'a DataValue<'a>, seg: &PathSegment) -> Option<&'a DataValue<'a>> {
    match (cur, seg) {
        (&DataValue::Object(pairs), PathSegment::Field(key)) => {
            object_lookup_field(pairs, key.as_ref())
        }
        (&DataValue::Object(pairs), PathSegment::FieldOrIndex(key, _)) => {
            object_lookup_field(pairs, key.as_ref())
        }
        (&DataValue::Array(items), PathSegment::FieldOrIndex(_, idx)) => items.get(*idx),
        _ => None,
    }
}

/// Take one traversal step by string segment (parses numeric segments as
/// array indices on the fly). Tight loop body — `inline(always)` for the
/// same reason as `step_segment`.
#[inline(always)]
fn step_str<'a>(cur: &'a DataValue<'a>, seg: &str) -> Option<&'a DataValue<'a>> {
    match *cur {
        DataValue::Object(pairs) => object_lookup_field(pairs, seg),
        DataValue::Array(items) => {
            let idx = seg.parse::<usize>().ok()?;
            items.get(idx)
        }
        _ => None,
    }
}

/// Walk path segments on an `&'a DataValue<'a>`. Used by variable-arena
/// lookups. Returns `None` if any segment misses or the value isn't
/// traversable.
#[inline(always)]
pub(crate) fn traverse_segments<'a>(
    av: &'a DataValue<'a>,
    segments: &[PathSegment],
) -> Option<&'a DataValue<'a>> {
    // Single-segment fast path: 76% of paths in real workloads are length-1
    // (`{var: "x"}`-style). Avoids the loop's range bookkeeping and lets
    // step_segment + object_lookup_field collapse into the caller.
    match segments.len() {
        0 => Some(av),
        1 => step_segment(av, &segments[0]),
        _ => {
            let mut cur = av;
            for seg in segments {
                cur = step_segment(cur, seg)?;
            }
            Some(cur)
        }
    }
}

/// [`traverse_segments`] for the evaluation root. On a wide root object the
/// first segment is looked up with the ordered probe; a probe miss asks
/// `miss_proves_absence` (`ContextStack::root_miss_proves_absence`: whether
/// the root's keys are sorted, checked at most once per evaluation) whether
/// to skip the scan. If so, misses cost O(log n) like hits. Otherwise the
/// linear scan runs as in [`traverse_segments`]. Hits never pay for the
/// check. Later segments are ordinary.
///
/// `inline(always)` with the wide branch out of line: this sits on the
/// root-scope `var` fast path, where narrow roots (the common case) must
/// cost one width compare and no call.
#[inline(always)]
pub(crate) fn traverse_root_segments<'a>(
    root: &'a DataValue<'a>,
    segments: &[PathSegment],
    miss_proves_absence: impl FnOnce() -> bool,
) -> Option<&'a DataValue<'a>> {
    if let &DataValue::Object(pairs) = root
        && pairs.len() >= ORDERED_PROBE_MIN_PAIRS
        && !segments.is_empty()
    {
        return traverse_wide_root(pairs, segments, miss_proves_absence);
    }
    traverse_segments(root, segments)
}

/// The wide-root branch of [`traverse_root_segments`]; `segments` is
/// non-empty.
#[cold]
#[inline(never)]
fn traverse_wide_root<'a>(
    pairs: &'a [(&'a str, DataValue<'a>)],
    segments: &[PathSegment],
    miss_proves_absence: impl FnOnce() -> bool,
) -> Option<&'a DataValue<'a>> {
    let (first, rest) = segments.split_first()?;
    let (PathSegment::Field(key) | PathSegment::FieldOrIndex(key, _)) = first;
    let key: &str = key.as_ref();
    let cur = match sorted_object_lookup_field(pairs, key) {
        Some(hit) => hit,
        None if miss_proves_absence() => return None,
        None => linear_object_lookup_field(pairs, key)?,
    };
    traverse_segments(cur, rest)
}

/// Allocation-free segments-exists check. Companion of [`traverse_segments`]
/// for compile-time-parsed paths where the leaf value isn't consumed. A thin
/// `.is_some()` wrapper; `traverse_segments` is `#[inline(always)]` so codegen
/// is identical to a hand-rolled walk.
#[inline(always)]
pub(crate) fn path_exists_segments<'a>(av: &'a DataValue<'a>, segments: &[PathSegment]) -> bool {
    traverse_segments(av, segments).is_some()
}

/// Walk a dot-notation `path` on `&'a DataValue<'a>`.
#[inline]
pub(crate) fn access_path_str_ref<'a>(
    av: &'a DataValue<'a>,
    path: &str,
) -> Option<&'a DataValue<'a>> {
    if path.is_empty() {
        return Some(av);
    }
    if !path.contains('.') {
        return step_str(av, path);
    }
    let mut cur = av;
    for seg in path.split('.') {
        cur = step_str(cur, seg)?;
    }
    Some(cur)
}

/// Allocation-free path-exists check on `&DataValue`. Used by `missing` /
/// `missing_some` where the leaf value isn't consumed. A thin `.is_some()`
/// wrapper over [`access_path_str_ref`].
#[inline]
pub(crate) fn path_exists_str<'a>(av: &'a DataValue<'a>, path: &str) -> bool {
    access_path_str_ref(av, path).is_some()
}

/// Apply a single evaluated path element (string field, numeric index) to an
/// arena value. Mirrors the (deleted) value-mode `apply_path_element_ref` for
/// the multi-arg `val` form where each arg is evaluated separately.
pub(crate) fn apply_path_element<'a>(
    cur: &'a DataValue<'a>,
    elem: &DataValue<'_>,
) -> Option<&'a DataValue<'a>> {
    if let Some(s) = elem.as_str() {
        return access_path_str_ref(cur, s);
    }
    if let Some(i) = elem.as_i64()
        && i >= 0
    {
        let idx = i as usize;
        return match *cur {
            DataValue::Array(items) => items.get(idx),
            // itoa renders the numeric key on the stack, skipping the
            // heap `String` that `i.to_string()` paid per lookup.
            DataValue::Object(_) => access_path_str_ref(cur, itoa::Buffer::new().format(i)),
            _ => None,
        };
    }
    None
}
