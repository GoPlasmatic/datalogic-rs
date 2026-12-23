//! Path traversal on `DataValue`. Two pairs:
//! - **By segments** (`PathSegment` slice from compiled vars): preferred,
//!   no string parsing.
//! - **By dot-string**: legacy / dynamic paths.
//!
//! Each pair is dedupe'd via a private `_step` helper that does one
//! traversal step; the `_in` variants take the evaluation context
//! and skip the scan for keys missing from a wide, sorted root.

use super::DataValue;
use super::lookup::{
    ORDERED_PROBE_MIN_PAIRS, linear_object_lookup_field, object_lookup_field,
    sorted_object_lookup_field,
};
use crate::arena::ContextStack;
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

/// The pairs of `av` when it is the evaluation root and wide enough for the
/// ordered probe: the one object whose misses
/// [`ContextStack::root_miss_proves_absence`] can answer without a scan.
/// Narrow objects, the common case, cost one width compare.
#[inline(always)]
fn wide_root_pairs<'a>(
    ctx: &ContextStack<'a>,
    av: &'a DataValue<'a>,
) -> Option<&'a [(&'a str, DataValue<'a>)]> {
    match *av {
        DataValue::Object(pairs)
            if pairs.len() >= ORDERED_PROBE_MIN_PAIRS && std::ptr::eq(av, ctx.root_input()) =>
        {
            Some(pairs)
        }
        _ => None,
    }
}

/// `key` in the wide root object, by the ordered probe. On a miss,
/// `root_miss_proves_absence` says whether the root's keys are sorted
/// (checked at most once per evaluation). If so, misses cost O(log n) like
/// hits; otherwise the linear scan runs. Hits never pay for the check.
#[cold]
#[inline(never)]
fn wide_root_field<'a>(
    ctx: &mut ContextStack<'a>,
    pairs: &'a [(&'a str, DataValue<'a>)],
    key: &str,
) -> Option<&'a DataValue<'a>> {
    match sorted_object_lookup_field(pairs, key) {
        Some(hit) => Some(hit),
        None if ctx.root_miss_proves_absence() => None,
        None => linear_object_lookup_field(pairs, key),
    }
}

/// [`object_lookup_field`] on `av`, which may be the evaluation root (see
/// [`wide_root_field`]). `None` for anything but an object.
#[inline]
pub(crate) fn field_in<'a>(
    ctx: &mut ContextStack<'a>,
    av: &'a DataValue<'a>,
    key: &str,
) -> Option<&'a DataValue<'a>> {
    if let Some(pairs) = wide_root_pairs(ctx, av) {
        return wide_root_field(ctx, pairs, key);
    }
    match *av {
        DataValue::Object(pairs) => object_lookup_field(pairs, key),
        _ => None,
    }
}

/// [`traverse_segments`] on `av`, which may be the evaluation root: the
/// first segment is then looked up by [`wide_root_field`]. Later segments
/// are ordinary.
///
/// `inline(always)` with the wide branch out of line: this sits on the
/// root-scope `var` fast path, where narrow roots (the common case) must
/// cost one width compare and no call.
#[inline(always)]
pub(crate) fn traverse_segments_in<'a>(
    ctx: &mut ContextStack<'a>,
    av: &'a DataValue<'a>,
    segments: &[PathSegment],
) -> Option<&'a DataValue<'a>> {
    if let Some(pairs) = wide_root_pairs(ctx, av)
        && !segments.is_empty()
    {
        return traverse_wide_root(ctx, pairs, segments);
    }
    traverse_segments(av, segments)
}

/// The wide-root branch of [`traverse_segments_in`]; `segments` is
/// non-empty.
#[cold]
#[inline(never)]
fn traverse_wide_root<'a>(
    ctx: &mut ContextStack<'a>,
    pairs: &'a [(&'a str, DataValue<'a>)],
    segments: &[PathSegment],
) -> Option<&'a DataValue<'a>> {
    let (first, rest) = segments.split_first()?;
    let (PathSegment::Field(key) | PathSegment::FieldOrIndex(key, _)) = first;
    let cur = wide_root_field(ctx, pairs, key.as_ref())?;
    traverse_segments(cur, rest)
}

/// [`access_path_str_ref`] on `av`, which may be the evaluation root: the
/// first segment is then looked up by [`wide_root_field`].
#[inline]
pub(crate) fn access_path_str_in<'a>(
    ctx: &mut ContextStack<'a>,
    av: &'a DataValue<'a>,
    path: &str,
) -> Option<&'a DataValue<'a>> {
    if let Some(pairs) = wide_root_pairs(ctx, av)
        && !path.is_empty()
    {
        let mut segments = path.split('.');
        let cur = wide_root_field(ctx, pairs, segments.next()?)?;
        return segments.try_fold(cur, step_str);
    }
    access_path_str_ref(av, path)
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

/// Apply a single evaluated path element (string field, numeric index) to an
/// arena value. Mirrors the (deleted) value-mode `apply_path_element_ref` for
/// the multi-arg `val` form where each arg is evaluated separately. `cur` may
/// be the evaluation root (see [`wide_root_field`]).
pub(crate) fn apply_path_element<'a>(
    ctx: &mut ContextStack<'a>,
    cur: &'a DataValue<'a>,
    elem: &DataValue<'_>,
) -> Option<&'a DataValue<'a>> {
    if let Some(s) = elem.as_str() {
        return access_path_str_in(ctx, cur, s);
    }
    if let Some(i) = elem.as_i64()
        && i >= 0
    {
        let idx = i as usize;
        return match *cur {
            DataValue::Array(items) => items.get(idx),
            // itoa renders the numeric key on the stack, skipping the
            // heap `String` that `i.to_string()` paid per lookup.
            DataValue::Object(_) => access_path_str_in(ctx, cur, itoa::Buffer::new().format(i)),
            _ => None,
        };
    }
    None
}
