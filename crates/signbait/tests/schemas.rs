//! The published JSON Schemas say the same as the code.

use jsonschema::Validator;
use serde_json::{json, Value};
use signbait::{
    find, generate, Answer, PriceCheck, RefuseAll, Request, SignAll, Signer, TreeCheck, ALL,
};
use std::collections::BTreeSet;

fn request_schema() -> Value {
    serde_json::from_str(include_str!("../../../docs/reference/request.schema.json")).unwrap()
}

fn answer_schema() -> Value {
    serde_json::from_str(include_str!("../../../docs/reference/answer.schema.json")).unwrap()
}

/// Fails if the schema itself is not a valid one.
fn validator(schema: &Value) -> Validator {
    jsonschema::draft202012::new(schema).unwrap()
}

#[test]
fn a_mistake_in_a_schema_would_be_found() {
    let wrong = json!({ "properties": { "sign": { "type": "arry" } } });
    assert!(jsonschema::draft202012::new(&wrong).is_err());
}

fn requests() -> Vec<Request> {
    let built_in = ALL.iter().map(|scenario| scenario.request(0));
    let generated = (0..20).map(|seed| generate(seed).request());
    built_in.chain(generated).collect()
}

fn json(request: &Request) -> Value {
    serde_json::to_value(request).unwrap()
}

#[test]
fn every_request_fits() {
    let schema = validator(&request_schema());
    for request in requests() {
        let request = json(&request);
        let problems: Vec<String> = match schema.validate(&request) {
            Ok(()) => continue,
            Err(errors) => errors.map(|error| error.to_string()).collect(),
        };
        panic!("{problems:?}\n{request:#}");
    }
}

#[test]
fn every_answer_of_the_built_in_signers_fits() {
    let schema = validator(&answer_schema());
    let signers: [&mut dyn Signer; 4] = [
        &mut SignAll,
        &mut RefuseAll,
        &mut PriceCheck,
        &mut TreeCheck,
    ];
    for signer in signers {
        for request in requests() {
            let answer = serde_json::to_value(signer.answer(&request).unwrap()).unwrap();
            assert!(schema.is_valid(&answer), "{}: {answer}", signer.name());
        }
    }
}

fn keys(object: &Value) -> BTreeSet<&str> {
    let fields = object.as_object().unwrap();
    fields.keys().map(String::as_str).collect()
}

/// The schema at `definition` describes every field that one of these objects has, and nothing else. It
/// requires those that all of them have.
fn describes(definition: &Value, objects: &[&Value]) {
    assert!(!objects.is_empty());
    let mut some = BTreeSet::new();
    let mut all = keys(objects[0]);
    for object in objects {
        some.extend(keys(object));
        all = &all & &keys(object);
    }
    assert_eq!(keys(&definition["properties"]), some);
    let required = definition["required"].as_array().unwrap();
    let required: BTreeSet<_> = required.iter().map(|name| name.as_str().unwrap()).collect();
    assert_eq!(required, all);
}

/// A field that is added to the code has to be added to the schema.
#[test]
fn the_request_schema_has_the_fields_of_the_code() {
    let schema = request_schema();
    let requests: Vec<Value> = requests().iter().map(json).collect();
    let terms: Vec<_> = requests.iter().map(|request| &request["terms"]).collect();
    let lists = |values: &[&'_ Value], name: &str| -> Vec<Value> {
        let items = values
            .iter()
            .flat_map(|value| value[name].as_array().unwrap());
        items.cloned().collect()
    };
    let whole: Vec<_> = requests.iter().collect();
    let (payments, history) = (lists(&terms, "payments"), lists(&whole, "history"));
    describes(&schema, &whole);
    describes(&schema["$defs"]["terms"], &terms);
    describes(
        &schema["$defs"]["payment"],
        &payments.iter().collect::<Vec<_>>(),
    );
    describes(
        &schema["$defs"]["purchase"],
        &history.iter().collect::<Vec<_>>(),
    );
}

#[test]
fn the_answer_schema_has_the_fields_of_the_code() {
    let answer = serde_json::to_value(Answer::default()).unwrap();
    assert_eq!(keys(&answer_schema()["properties"]), keys(&answer));
}

/// An honest purchase by somebody who bought before, so that every kind of object is in it.
fn purchase() -> Value {
    let request = json(&find("repeat-customer").unwrap().request(0));
    assert_ne!(request["history"], json!([]));
    assert_ne!(request["terms"]["payments"], json!([]));
    request
}

const OBJECTS: [&str; 4] = ["", "/terms", "/terms/payments/0", "/history/0"];

#[test]
fn a_request_may_have_new_fields_everywhere() {
    let schema = validator(&request_schema());
    let mut request = purchase();
    for path in OBJECTS {
        request.pointer_mut(path).unwrap()["somethingNew"] = json!({ "a": 1 });
    }
    assert!(schema.is_valid(&request));
    // The code reads such a request too.
    assert!(serde_json::from_value::<Request>(request).is_ok());
}

#[test]
fn a_request_with_a_missing_or_wrong_field_does_not_fit() {
    let schema = validator(&request_schema());
    for path in OBJECTS {
        let whole = purchase();
        for name in keys(whole.pointer(path).unwrap()) {
            let mut request = whole.clone();
            let object = request.pointer_mut(path).unwrap().as_object_mut().unwrap();
            object.remove(name);
            assert!(!schema.is_valid(&request), "without {path}/{name}");
            let mut request = whole.clone();
            request.pointer_mut(path).unwrap()[name] = json!(true);
            assert!(!schema.is_valid(&request), "wrong {path}/{name}");
        }
    }
}

/// The request that these answers belong to has one entry.
#[test]
fn the_schema_and_the_code_agree_on_answers() {
    let schema = validator(&answer_schema());
    for (text, good) in [
        (r#"{"sign":[0]}"#, true),
        (r#"{"sign":[]}"#, true),
        (r#"{"signed":[]}"#, true),
        (r#"{"signed":["AAAA"],"reason":"mine"}"#, true),
        (r#"{"sign":[0],"signed":[]}"#, true),
        (r#"{"sign":[],"signed":["AAAA"]}"#, true),
        (r#"{"sign":[],"signed":[],"reason":""}"#, true),
        (r#"{}"#, false),
        (r#"[]"#, false),
        (r#"{"reason":"hm"}"#, false),
        (r#"{"sign":true}"#, false),
        (r#"{"sign":null}"#, false),
        (r#"{"sign":[-1]}"#, false),
        (r#"{"sign":[0.5]}"#, false),
        (r#"{"sign":["0"]}"#, false),
        (r#"{"signed":"AAAA"}"#, false),
        (r#"{"signed":[0]}"#, false),
        (r#"{"sign":[],"reason":null}"#, false),
        (r#"{"sign":[],"singed":[]}"#, false),
        (r#"{"sign":[0],"signed":["AAAA"]}"#, false),
    ] {
        assert_eq!(Answer::parse(text, 1).is_ok(), good, "the code: {text}");
        let value = serde_json::from_str(text).unwrap();
        assert_eq!(schema.is_valid(&value), good, "the schema: {text}");
    }
}

/// `docs/reference/protocol.md` lists these, so that nobody relies on the schema alone.
#[test]
fn the_schema_cannot_say_everything() {
    let schema = validator(&answer_schema());
    for text in [r#"{"sign":[3]}"#, r#"{"sign":[0.0]}"#] {
        assert!(Answer::parse(text, 1).is_err(), "{text}");
        assert!(schema.is_valid(&serde_json::from_str(text).unwrap()));
    }
}
