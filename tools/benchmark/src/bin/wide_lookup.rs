//! Root-scope lookups in wide objects (`var`, `missing`, `missing_some`,
//! `exists`, computed paths): hits and misses, sorted and unsorted roots, plus narrow roots and few-read rules (the cost of the
//! one-time sortedness check).
//!
//! Usage: `wide_lookup [keys]` (default 1000). Prints the best of 7
//! batches in ns per evaluation; compare a build before and after a change
//! by running both alternately.

use std::env;
use std::hint::black_box;
use std::time::Instant;

use bumpalo::Bump;
use datalogic_rs::{DataValue, Engine, Logic};

/// An `if` chain reading `Key-1 .. Key-reads`, every branch false for data
/// whose values are all `false`: every read runs.
fn chain(reads: usize) -> String {
    let mut c = String::from(r#"{"if":["#);
    for i in 1..=reads {
        c.push_str(&format!(r#"{{"==":[{{"var":"Key-{i}"}},true]}},"hit","#));
    }
    c.push_str(r#""none"]}"#);
    c
}

/// An object of `Key-1 .. Key-keys`, all `false`, keys byte-sorted or in
/// reverse byte order.
fn data(keys: usize, sorted: bool) -> String {
    let mut names: Vec<String> = (1..=keys).map(|i| format!("Key-{i}")).collect();
    names.sort();
    if !sorted {
        names.reverse();
    }
    let pairs: Vec<String> = names.iter().map(|k| format!(r#""{k}":false"#)).collect();
    format!("{{{}}}", pairs.join(","))
}

fn time(label: &str, engine: &Engine, rule: &Logic, data: &DataValue<'_>) {
    let mut session = engine.session();
    let mut run = |n: usize| {
        let start = Instant::now();
        for _ in 0..n {
            black_box(session.eval_borrowed(rule, data).ok());
            session.reset();
        }
        start.elapsed().as_secs_f64() * 1e9 / n as f64
    };
    run(50);
    let best = (0..7).map(|_| run(200)).fold(f64::MAX, f64::min);
    println!("{label:48} {best:12.1} ns");
}

fn main() {
    let keys: usize = env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1000);
    let engine = Engine::new();
    let arena = Bump::new();
    let parse = |text: String| -> &DataValue<'_> {
        let text = arena.alloc_str(&text);
        arena.alloc(DataValue::from_str(text, &arena).expect("data parses"))
    };
    let sorted = parse(data(keys, true));
    let unsorted = parse(data(keys, false));
    let narrow = parse(data(8, true));
    let all_hits = engine.compile(&*chain(keys)).expect("compiles");
    let half_misses = engine.compile(&*chain(2 * keys)).expect("compiles");
    let few = engine.compile(&*chain(3)).expect("compiles");
    // Three reads of keys no data object holds: too few misses to
    // reach the sortedness check, so each one pays the probe and a scan.
    let few_misses = engine
        .compile(r#"{"if":[{"var":"absent-1"},1,{"var":"absent-2"},2,{"var":"absent-3"},3,0]}"#)
        .expect("compiles");

    time(
        &format!("{} reads, all hits, sorted root", keys),
        &engine,
        &all_hits,
        sorted,
    );
    time(
        &format!("{} reads, half misses, sorted root", 2 * keys),
        &engine,
        &half_misses,
        sorted,
    );
    time(
        &format!("{} reads, half misses, unsorted root", 2 * keys),
        &engine,
        &half_misses,
        unsorted,
    );
    // The other operators that look keys up in the root, half misses.
    let names: Vec<String> = (1..=2 * keys).map(|i| format!(r#""Key-{i}""#)).collect();
    let names = names.join(",");
    let every = |op: &str, item: &str| {
        let items: Vec<String> = (1..=2 * keys)
            .map(|i| item.replace("{i}", &i.to_string()))
            .collect();
        format!(r#"{{"{op}":[{}]}}"#, items.join(","))
    };
    for (label, rule) in [
        ("missing", format!(r#"{{"missing":[{names}]}}"#)),
        (
            "missing_some",
            format!(r#"{{"missing_some":[{},[{names}]]}}"#, 2 * keys),
        ),
        ("exists", every("cat", r#"{"exists":"Key-{i}"}"#)),
        (
            "computed var",
            every("or", r#"{"var":{"cat":["Key-",{i}]}}"#),
        ),
    ] {
        let rule = engine.compile(&*rule).expect("compiles");
        for (order, data) in [("sorted", sorted), ("unsorted", unsorted)] {
            time(
                &format!("{label}: {} reads, half misses, {order}", 2 * keys),
                &engine,
                &rule,
                data,
            );
        }
    }
    time("3 reads, sorted wide root", &engine, &few, sorted);
    time("3 reads, unsorted wide root", &engine, &few, unsorted);
    time("3 reads, narrow root (8 keys)", &engine, &few, narrow);
    time("3 misses, sorted wide root", &engine, &few_misses, sorted);
    time(
        "3 misses, unsorted wide root",
        &engine,
        &few_misses,
        unsorted,
    );
    time(
        "3 misses, narrow root (8 keys)",
        &engine,
        &few_misses,
        narrow,
    );
}
