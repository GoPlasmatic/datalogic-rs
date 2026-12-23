#![cfg(all(
    feature = "serde_json",
    feature = "templating",
    feature = "ext-control"
))]
//! A wide root whose keys are sorted answers a missing key without a scan
//! (`ContextStack::root_sorted`); the answers are the same as for the same
//! data in any other order, and for narrow roots.

use datalogic_rs::Engine;
use serde_json::{Value, json};

/// Paths that hit and miss, more than 8 misses among them.
const MIXED: [&str; 16] = [
    "m1", "k001", "m2", "m3.x", "nested.a", "m4", "nested.z", "m5", "m6", "m7", "m8", "m9", "k002",
    "zz", "", "k003.x",
];

/// An object of `n` pairs `"kNNN": NNN` and a few others as JSON text, in the
/// order `arrange` puts the sorted pairs.
fn object(n: usize, arrange: impl Fn(Vec<String>) -> Vec<String>) -> String {
    let mut pairs = vec![
        r#""345":"number""#.to_string(),
        r#""7":"seven""#.to_string(),
        r#""dotted.key":"dotted""#.to_string(),
    ];
    pairs.extend((0..n).map(|i| format!(r#""k{i:03}":{i}"#)));
    pairs.push(r#""nested":{"a":null}"#.to_string());
    pairs.push(format!(r#""paths":{}"#, json!(MIXED)));
    let pairs = arrange(pairs);
    format!("{{{}}}", pairs.join(","))
}

fn eval(engine: &Engine, logic: &Value, data: &str) -> Value {
    engine.eval_into::<Value, _, _>(logic, data).unwrap()
}

#[test]
fn sorted_and_unsorted_roots_answer_alike() {
    let engine = Engine::builder().with_templating(true).build();
    let rules = [
        json!({"var": "k007"}),
        json!({"var": "k099"}),
        json!({"var": "k100"}),           // absent, sorts last
        json!({"var": "a"}),              // absent, sorts first
        json!({"var": "k050x"}),          // absent, between two keys
        json!({"var": ["k123", "dflt"]}), // absent, default
        json!({"var": ["k042", "dflt"]}), // present
        json!({"var": "k010.nested"}),    // present, not an object
        json!({"missing": ["k001", "k500"]}),
        // A hit, then misses, in one evaluation. Too few misses to reach
        // the sortedness check, so each one is scanned.
        json!({"if": [{"var": "k007"}, {"cat": [{"var": "k500"}, {"var": "k003"}, {"var": "zz"}]}, "no"]}),
        // More misses than ROOT_MISSES_BEFORE_CHECK (8) in one evaluation:
        // later misses and hits are answered after the sortedness check.
        json!({"cat": [
            {"var": "m1"}, {"var": "m2"}, {"var": "m3"}, {"var": "m4"}, {"var": "m5"},
            {"var": "m6"}, {"var": "m7"}, {"var": "m8"}, {"var": "m9"}, {"var": "k031"},
            {"var": "m10"}, {"var": ["k700", "dflt"]}, {"var": "k000"}, {"var": "k099"},
            {"var": "a"}, {"var": "l"}
        ]}),
        // The same, more than 8 misses each, through the other lookups:
        // compiled and computed `missing` / `missing_some`, `exists`, and
        // `val` with computed, dotted, numeric and several-segment paths.
        json!({"missing": MIXED}),
        json!({"missing": {"var": "paths"}}),
        json!({"missing_some": [3, MIXED]}),
        json!({"missing_some": [99, {"var": "paths"}]}),
        json!({"map": [{"var": "paths"}, {"exists": "k003"}]}),
        json!([
            {"exists": "m1"}, {"exists": ["m2", "x"]}, {"exists": "m3"}, {"exists": "m4"},
            {"exists": "m5"}, {"exists": "m6"}, {"exists": "m7"}, {"exists": "m8"},
            {"exists": "m9"}, {"exists": "k007"}, {"exists": ["nested", "b"]},
            {"exists": {"cat": ["k0", "07"]}}, {"exists": {"cat": ["m", "1"]}},
            {"exists": [{"cat": ["nes", "ted"]}, "a"]}, {"exists": [{"cat": ["nes", "ted"]}, "z"]}
        ]),
        json!({"map": [{"var": "paths"}, {"val": [[1], {"var": ""}]}]}),
        json!({"map": [{"var": "paths"}, {"val": [[1], {"var": ""}, "a"]}]}),
        json!([
            {"val": {"cat": ["m", "1"]}}, {"val": {"cat": ["m", "2"]}}, {"val": {"cat": ["m.", "3"]}},
            {"val": {"cat": ["m", "4"]}}, {"val": {"cat": ["m", "5"]}}, {"val": {"cat": ["m", "6"]}},
            {"val": {"cat": ["m", "7"]}}, {"val": {"cat": ["m", "8"]}}, {"val": {"cat": ["m", "9"]}},
            {"val": {"cat": ["k0", "07"]}}, {"val": {"cat": ["nested", ".a"]}},
            {"val": {"cat": ["nested", ".a."]}}, {"val": {"cat": ["dotted", ".key"]}},
            {"val": {"+": [3, 4]}}, {"val": {"+": [3, 5]}}, {"val": {"+": [300, 45]}},
            {"val": [{"cat": ["nes", "ted"]}, "a"]}, {"val": [{"cat": ["m", "1"]}, "a"]},
            {"var": [{"cat": ["m", "1"]}, "dflt"]}
        ]),
    ];
    for n in [3usize, 26, 27, 100] {
        let sorted = object(n, |pairs| pairs);
        let reversed = object(n, |mut pairs| {
            pairs.reverse();
            pairs
        });
        let interleaved = object(n, |pairs| {
            let (even, odd): (Vec<_>, Vec<_>) =
                pairs.into_iter().enumerate().partition(|(i, _)| i % 2 == 0);
            even.into_iter().chain(odd).map(|(_, pair)| pair).collect()
        });
        for rule in &rules {
            let want = eval(&engine, rule, &sorted);
            assert_eq!(
                eval(&engine, rule, &reversed),
                want,
                "{rule} n={n} reversed"
            );
            assert_eq!(
                eval(&engine, rule, &interleaved),
                want,
                "{rule} n={n} interleaved"
            );
        }
    }
}

#[test]
fn sorted_root_with_repeated_keys_finds_the_first() {
    let engine = Engine::new();
    // Sorted, `k005` three times: the first occurrence wins, as in a scan.
    let mut pairs: Vec<String> = (0..40).map(|i| format!(r#""k{i:03}":{i}"#)).collect();
    pairs.insert(6, r#""k005":"second""#.to_string());
    pairs.insert(7, r#""k005":"third""#.to_string());
    let data = format!("{{{}}}", pairs.join(","));
    assert_eq!(eval(&engine, &json!({"var": "k005"}), &data), json!(5));
    assert_eq!(eval(&engine, &json!({"var": "k041"}), &data), Value::Null);
}
