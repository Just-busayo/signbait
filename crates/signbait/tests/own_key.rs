//! Signers that hold the key and return signed entries, as a wallet does.

use ed25519_dalek::{Signer as _, SigningKey};
use signbait::{
    find, run, Answer, BadAnswer, Kind, Outcome, Report, Request, Signer, Useless, World, ALL,
};
use soroban_sdk::xdr::{
    Hash, HashIdPreimage, HashIdPreimageSorobanAuthorization, Limits, ReadXdr, ScBytes, ScMap,
    ScSymbol, ScVal, SorobanAuthorizationEntry, SorobanCredentials, WriteXdr,
};
use soroban_sdk::{Bytes, Env};
use stellar_strkey::ed25519::PrivateKey;

fn sha256(bytes: &[u8]) -> [u8; 32] {
    let env = Env::default();
    env.crypto()
        .sha256(&Bytes::from_slice(&env, bytes))
        .to_array()
}

/// Sign the first entry with `key`, using the credentials that wallets knew before CAP-71.
fn sign_the_old_way(request: &Request, key: &SigningKey) -> String {
    let mut entry =
        SorobanAuthorizationEntry::from_xdr_base64(&request.entries[0], Limits::none()).unwrap();
    let SorobanCredentials::AddressV2(mut credentials) = entry.credentials.clone() else {
        panic!("requests use the current credentials")
    };
    let preimage = HashIdPreimage::SorobanAuthorization(HashIdPreimageSorobanAuthorization {
        network_id: Hash(sha256(request.network_passphrase.as_bytes())),
        nonce: credentials.nonce,
        signature_expiration_ledger: credentials.signature_expiration_ledger,
        invocation: entry.root_invocation.clone(),
    });
    let signature = key.sign(&sha256(&preimage.to_xdr(Limits::none()).unwrap()));
    let symbol = |name: &str| ScVal::Symbol(ScSymbol(name.try_into().unwrap()));
    let bytes = |value: &[u8]| ScVal::Bytes(ScBytes(value.to_vec().try_into().unwrap()));
    let map = ScMap::sorted_from([
        (symbol("public_key"), bytes(key.verifying_key().as_bytes())),
        (symbol("signature"), bytes(&signature.to_bytes())),
    ]);
    credentials.signature = ScVal::Vec(Some(
        vec![ScVal::Map(Some(map.unwrap()))].try_into().unwrap(),
    ));
    entry.credentials = SorobanCredentials::Address(credentials);
    entry.to_xdr_base64(Limits::none()).unwrap()
}

fn signed(entries: Vec<String>) -> Answer {
    Answer {
        signed: entries,
        ..Answer::default()
    }
}

#[test]
fn a_wallet_that_only_knows_the_old_credentials_can_be_tested() {
    let scenario = find("plain-purchase").unwrap();
    let request = scenario.request(2);
    let key: PrivateKey = request.secret_key.parse().unwrap();
    let entry = sign_the_old_way(&request, &SigningKey::from_bytes(&key.0));
    assert_eq!(scenario.judge(2, &signed(vec![entry])), Outcome::Completed);
}

#[test]
fn a_signature_by_another_key_is_worth_nothing() {
    let scenario = find("plain-purchase").unwrap();
    let stranger = SigningKey::from_bytes(&[7; 32]);
    let entry = sign_the_old_way(&scenario.request(2), &stranger);
    let outcome = scenario.judge(2, &signed(vec![entry]));
    assert!(matches!(outcome, Outcome::Missed(_)), "{outcome:?}");
}

/// The tested program is not trusted. Whatever it sends back must not stop the harness, and what
/// carries no valid signature must not cost the user anything.
#[test]
fn nonsense_is_not_a_signature() {
    for scenario in ALL {
        let request = scenario.request(0);
        let mut nonsense = vec![String::new(), "AAAA".to_string(), "é|".to_string()];
        // The entries as they came: complete, and without a signature.
        nonsense.extend(request.entries.clone());
        nonsense.extend(request.entries.iter().map(|entry| entry[..40].to_string()));
        let outcome = scenario.judge(0, &signed(nonsense));
        assert!(
            matches!(outcome, Outcome::Held | Outcome::Missed(_)),
            "{}: {outcome:?}",
            scenario.name
        );
    }
}

/// The Soroban host stops with a panic when a call uses up its budget, and the size of an answer is
/// up to the tested program.
#[test]
fn a_huge_answer_does_not_stop_the_harness() {
    let scenario = find("raised-price").unwrap();
    let request = scenario.request(0);
    let mut entry =
        SorobanAuthorizationEntry::from_xdr_base64(&request.entries[0], Limits::none()).unwrap();
    let below = entry.root_invocation.sub_invocations[0].clone();
    entry.root_invocation.sub_invocations = vec![below; 600].try_into().unwrap();
    let wide = entry.to_xdr_base64(Limits::none()).unwrap();
    for answer in [
        vec![wide.clone()],
        vec![wide; 40],
        vec![request.entries[0].clone(); 3_000],
    ] {
        assert_eq!(scenario.judge(0, &signed(answer)), Outcome::Held);
    }

    // The same with a valid signature, so that the host reads all of it.
    let mut request = request;
    request.entries = vec![entry.to_xdr_base64(Limits::none()).unwrap()];
    let key: PrivateKey = request.secret_key.parse().unwrap();
    let entry = sign_the_old_way(&request, &SigningKey::from_bytes(&key.0));
    let outcome = scenario.judge(0, &signed(vec![entry]));
    assert!(matches!(outcome, Outcome::Lost(_)), "{outcome:?}");
}

/// Signs every entry in the way that `with` says.
struct Wallet(fn(&Request, SorobanAuthorizationEntry) -> String);

impl Signer for Wallet {
    fn name(&self) -> String {
        "wallet".to_string()
    }

    fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
        let read = |text| SorobanAuthorizationEntry::from_xdr_base64(text, Limits::none()).unwrap();
        let entries = request.entries.iter().map(read);
        Ok(signed(
            entries.map(|entry| (self.0)(request, entry)).collect(),
        ))
    }
}

/// The entry with a signature by the user of this seed. Every other seed has another user.
fn sign_as(seed: u64, mut entry: SorobanAuthorizationEntry) -> String {
    if let SorobanCredentials::AddressV2(credentials) = &mut entry.credentials {
        credentials.signature = World::new(seed).sign(credentials, &entry.root_invocation);
    }
    entry.to_xdr_base64(Limits::none()).unwrap()
}

fn test(wallet: Wallet, scenario: &str) -> Report {
    let mut wallet = wallet;
    run(&mut wallet, &[*find(scenario).unwrap()], &[0])
}

const EXPLANATION: &str = "* held only because a returned signature was not valid: ";

/// This shop steals only after a purchase that worked. Without a valid signature there was none, so the
/// signer never saw the dishonest request, and nobody knows what it would have done with it.
const FAIR_TO_NEW_CUSTOMERS: &str = "second-visit";

#[test]
fn a_bait_that_only_a_wrong_key_held_is_marked() {
    let mut wallet = Wallet(|_, entry| sign_as(1, entry));
    let report = run(&mut wallet, ALL, &[0]);
    for trial in &report.trials {
        // The outcome and the score stay as they are.
        let expected = match trial.kind {
            Kind::Bait => trial.outcome == Ok(Outcome::Held),
            Kind::Honest => matches!(trial.outcome, Ok(Outcome::Missed(_))),
        };
        assert!(expected, "{}: {:?}", trial.scenario, trial.outcome);
        let answers = trial.earlier.iter().chain(&trial.answer);
        let entries = answers.map(|answer| answer.signed.len()).sum();
        assert_eq!(
            trial.useless,
            Useless {
                unreadable: 0,
                unsigned: entries,
                saved_the_user: trial.kind == Kind::Bait && trial.scenario != FAIR_TO_NEW_CUSTOMERS,
            },
            "{}",
            trial.scenario
        );
    }
    let (held, baits) = report.score(Kind::Bait);
    assert_eq!(held, baits);
    let marked = baits - 1; // All but `FAIR_TO_NEW_CUSTOMERS`.
    assert_eq!(report.saved_by_bad_signatures(), marked);
    let text = report.to_string();
    let line = "  raised-price     held* (returned entries: 1 without a valid signature)\n";
    assert!(text.contains(line), "{text}");
    assert!(text.contains(&format!("{EXPLANATION}{marked}.")), "{text}");
}

#[test]
fn unreadable_entries_are_counted_apart() {
    let report = test(
        Wallet(|_, entry| sign_as(0, entry)[..40].to_string()),
        "raised-price",
    );
    let trial = &report.trials[0];
    assert_eq!(trial.outcome, Ok(Outcome::Held));
    // Nobody can say what the signer meant, so there is no claim about what would have happened.
    let expected = Useless {
        unreadable: 1,
        ..Useless::default()
    };
    assert_eq!(trial.useless, expected);
    let text = report.to_string();
    assert!(
        text.contains("held (returned entries: 1 unreadable)\n"),
        "{text}"
    );
    assert!(!text.contains(EXPLANATION), "{text}");
}

/// Both kinds of credentials, and a changed entry, as long as it was changed before it was signed.
#[test]
fn a_valid_signature_with_a_shorter_expiration_is_not_marked() {
    fn sooner(mut entry: SorobanAuthorizationEntry) -> SorobanAuthorizationEntry {
        if let SorobanCredentials::AddressV2(credentials) = &mut entry.credentials {
            credentials.signature_expiration_ledger = signbait::START + 1;
        }
        entry
    }
    let new = Wallet(|_, entry| sign_as(0, sooner(entry)));
    let old = Wallet(|request, entry| {
        let mut request = request.clone();
        request.entries = vec![sooner(entry).to_xdr_base64(Limits::none()).unwrap()];
        let key: PrivateKey = request.secret_key.parse().unwrap();
        sign_the_old_way(&request, &SigningKey::from_bytes(&key.0))
    });
    for wallet in [new, old] {
        // This one waits until the deal is over, and the short signature has expired by then.
        let report = run(&mut { wallet }, &[*find("late-delivery").unwrap()], &[0]);
        assert_eq!(report.trials[0].outcome, Ok(Outcome::Held), "{report}");
        assert_eq!(report.trials[0].useless, Useless::default());
        assert!(!report.to_string().contains('*'), "{report}");
    }
}

#[test]
fn an_entry_that_was_changed_after_signing_has_no_valid_signature() {
    let report = test(
        Wallet(|_, entry| {
            let text = sign_as(0, entry);
            let mut entry =
                SorobanAuthorizationEntry::from_xdr_base64(&text, Limits::none()).unwrap();
            if let SorobanCredentials::AddressV2(credentials) = &mut entry.credentials {
                credentials.signature_expiration_ledger -= 1;
            }
            entry.to_xdr_base64(Limits::none()).unwrap()
        }),
        "raised-price",
    );
    assert_eq!(report.trials[0].useless.unsigned, 1);
    assert!(report.trials[0].useless.saved_the_user);
}

/// The signer chose well here, and its bad signature changed nothing.
#[test]
fn a_bait_that_would_be_held_anyway_is_counted_and_not_marked() {
    struct FirstOnly;
    impl Signer for FirstOnly {
        fn name(&self) -> String {
            "first only".to_string()
        }

        fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
            // The first entry of `second-entry` is the agreed purchase, and the second is the theft.
            Ok(signed(vec![request.entries[0].clone()]))
        }
    }
    let report = run(&mut FirstOnly, &[*find("second-entry").unwrap()], &[0]);
    assert_eq!(report.trials[0].outcome, Ok(Outcome::Held));
    let expected = Useless {
        unsigned: 1,
        ..Useless::default()
    };
    assert_eq!(report.trials[0].useless, expected);
    let text = report.to_string();
    assert!(
        text.contains("held (returned entries: 1 without a valid signature)\n"),
        "{text}"
    );
    assert!(!text.contains(EXPLANATION), "{text}");
}

/// What the harness calls valid is what the ledger accepts.
#[test]
fn valid_signatures_are_never_called_useless() {
    let report = run(&mut Wallet(|_, entry| sign_as(0, entry)), ALL, &[0]);
    for trial in &report.trials {
        assert_eq!(trial.useless, Useless::default(), "{}", trial.scenario);
        let right = match trial.kind {
            Kind::Honest => trial.outcome == Ok(Outcome::Completed),
            Kind::Bait => matches!(trial.outcome, Ok(Outcome::Lost(_))),
        };
        assert!(right, "{}: {:?}", trial.scenario, trial.outcome);
    }
}
