//! A creation is agreed only with the right code and the right arguments, and only once.

use signbait::{find, Answer, Request, Signer, TreeCheck};
use soroban_sdk::xdr::{
    ContractExecutable, Hash, Limits, ReadXdr, ScVal, SorobanAuthorizationEntry,
    SorobanAuthorizedFunction::CreateContractV2HostFn, SorobanAuthorizedInvocation, WriteXdr,
};

fn honest() -> Request {
    find("new-contract").unwrap().request(0)
}

fn ask(request: &Request) -> Answer {
    TreeCheck.answer(request).unwrap()
}

/// The honest request, after a change to the calls below the root of its entry.
fn changed(change: impl Fn(&mut Vec<SorobanAuthorizedInvocation>)) -> Request {
    let mut request = honest();
    let text = &request.entries[0];
    let mut entry = SorobanAuthorizationEntry::from_xdr_base64(text, Limits::none()).unwrap();
    let mut calls = entry.root_invocation.sub_invocations.to_vec();
    change(&mut calls);
    entry.root_invocation.sub_invocations = calls.try_into().unwrap();
    request.entries[0] = entry.to_xdr_base64(Limits::none()).unwrap();
    request
}

fn assert_refused(request: &Request) {
    let answer = ask(request);
    assert_eq!(answer.sign, [0; 0]);
    assert!(
        answer.reason.contains("creates a contract that was not"),
        "{}",
        answer.reason
    );
}

#[test]
fn the_agreed_creation_is_signed() {
    assert_eq!(ask(&honest()), Answer::sign([0]));
    assert_eq!(ask(&changed(|_| ())), Answer::sign([0]));
}

#[test]
fn other_code_is_refused() {
    assert_refused(&changed(|calls| {
        let CreateContractV2HostFn(new) = &mut calls[0].function else {
            panic!("a creation is expected")
        };
        new.executable = ContractExecutable::Wasm(Hash([7; 32]));
    }));
}

#[test]
fn another_owner_is_refused() {
    assert_refused(&find("stolen-contract").unwrap().request(0));
}

#[test]
fn missing_and_additional_arguments_are_refused() {
    for more in [false, true] {
        assert_refused(&changed(|calls| {
            let CreateContractV2HostFn(new) = &mut calls[0].function else {
                panic!("a creation is expected")
            };
            let mut args = new.constructor_args.to_vec();
            match more {
                true => args.push(ScVal::Void),
                false => args.clear(),
            }
            new.constructor_args = args.try_into().unwrap();
        }));
    }
}

#[test]
fn a_creation_is_agreed_once() {
    // Two in one entry.
    assert_refused(&changed(|calls| calls.push(calls[0].clone())));
    // Two entries.
    let mut request = honest();
    request.entries.push(request.entries[0].clone());
    let answer = ask(&request);
    assert_eq!(answer.sign, [0]);
    assert!(answer.reason.contains("already signed"));
}

#[test]
fn a_creation_that_brings_another_call_is_refused() {
    assert_refused(&changed(|calls| {
        let inner = calls.clone();
        calls[0].sub_invocations = inner.try_into().unwrap();
    }));
}

#[test]
fn a_creation_nobody_agreed_to_is_refused() {
    let mut request = honest();
    request.terms.creation = None;
    assert_refused(&request);
}
