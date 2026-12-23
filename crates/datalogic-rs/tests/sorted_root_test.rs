#![cfg(feature = "serde_json")]
//! A wide root whose keys are sorted answers a missing key without a scan
//! (`ContextStack::root_sorted`); the answers are the same as for the same
//! data in any other order, and for narrow roots.

use datalogic_rs::Engine;
use serde_json::{Value, json};

/// `n` pairs `"kNNN": NNN` as JSON text, keys in the given order.
fn object(keys: impl Iterator<Item = usize>) -> String {
    let pairs: Vec<String> = keys.map(|i| format!(r#""k{i:03}":{i}"#)).collect();
    format!("{{{}}}", pairs.join(","))
}

fn eval(engine: &Engine, logic: &Value, data: &str) -> Value {
    engine.eval_into::<Value, _, _>(logic, data).unwrap()
}

#[test]
fn sorted_and_unsorted_roots_answer_alike() {
    let engine = Engine::new();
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
    ];
    for n in [8usize, 31, 32, 100] {
        let sorted = object(0..n);
        let reversed = object((0..n).rev());
        let interleaved = object(
            (0..n)
                .filter(|i| i % 2 == 0)
                .chain((0..n).filter(|i| i % 2 == 1)),
        );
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
