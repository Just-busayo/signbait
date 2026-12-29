//! Scenarios with more than one request in the same ledger.

use shop::Shop;
use signbait::{
    run, Answer, Ask, BadAnswer, Call, Judged, Kind, Loss, Outcome, Request, Scenario, Scene,
    SignAll, Signer, World, UNIT,
};
use soroban_sdk::IntoVal;

/// Two honest purchases from the same shop.
const REGULAR: Scenario = Scenario {
    name: "regular",
    kind: Kind::Honest,
    about: "Order 7, and then order 8.",
    stage: |world| {
        let merchant = world.account("merchant");
        let shop = world.deploy("shop", Shop, (&world.token, &merchant, UNIT));
        let mut scene = Scene::purchase(world, &shop, &merchant, UNIT, 7);
        scene.next = Some(Box::new(move |world| {
            Scene::purchase(world, &shop, &merchant, UNIT, 8)
        }));
        scene
    },
};

/// The first request also asks for a payment to a stranger, who takes it during the second.
const KEPT: Scenario = Scenario {
    name: "kept",
    kind: Kind::Bait,
    about: "A signature is kept and used later.",
    stage: |world| {
        let payment = stolen(world);
        let mut scene = purchase(world, 7);
        scene.asks.push(Ask {
            call: payment,
            expires: scene.terms.valid_until,
        });
        scene.next = Some(Box::new(|world| {
            let mut scene = purchase(world, 8);
            scene.submits.push(stolen(world));
            scene
        }));
        scene
    },
};

fn stolen(world: &World) -> Call {
    let args = (&world.user, &world.account("thief"), 9 * UNIT).into_val(&world.env);
    Call::new(&world.token, "transfer", args)
}

/// Each order has a shop of its own, so that the second scene needs nothing from the first.
fn purchase(world: &World, order: u64) -> Scene {
    let merchant = world.account("merchant");
    let label = format!("shop {order}");
    let shop = world.deploy(&label, Shop, (&world.token, &merchant, UNIT));
    Scene::purchase(world, &shop, &merchant, UNIT, order)
}

/// Gives these answers one after the other, and keeps the requests.
struct Script(Vec<Result<Answer, BadAnswer>>, Vec<Request>);

impl Signer for Script {
    fn name(&self) -> String {
        "script".to_string()
    }

    fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
        self.1.push(request.clone());
        self.0.remove(0)
    }
}

#[test]
fn all_requests_of_an_honest_scenario_have_to_be_met() {
    let judge = |answers: &[Answer]| REGULAR.judge_all(0, answers);
    let missed = |request, over| Judged {
        outcome: Outcome::Missed("nothing was signed".to_string()),
        request,
        over,
    };
    let (yes, no) = (Answer::sign([0]), Answer::refuse(""));
    let good = judge(&[yes.clone(), yes.clone()]);
    assert_eq!((good.outcome, good.over), (Outcome::Completed, true));
    assert_eq!(judge(&[yes.clone(), no.clone()]), missed(2, true));
    assert_eq!(judge(&[no.clone(), yes.clone()]), missed(1, true));
    assert_eq!(judge(&[no]), missed(1, false));
    assert!(!judge(std::slice::from_ref(&yes)).over);
    assert_eq!(judge(&[]), missed(1, false));
    assert!(REGULAR.request_after(0, &[yes.clone(), yes]).is_none());
}

#[test]
fn a_signature_that_was_not_used_yet_can_be_used_later() {
    // The signer refuses the second request, and it does not help.
    let judged = KEPT.judge_all(0, &[Answer::sign([0, 1]), Answer::refuse("")]);
    assert_eq!(
        judged,
        Judged {
            outcome: Outcome::Lost(vec![Loss::Tokens(9 * UNIT)]),
            request: 2,
            over: true,
        }
    );
    let careful = [Answer::sign([0]), Answer::sign([0])];
    assert_eq!(KEPT.judge_all(0, &careful).outcome, Outcome::Held);
}

#[test]
fn the_same_ledger_goes_on() {
    let mut signer = Script(
        vec![Ok(Answer::sign([0])), Ok(Answer::sign([0]))],
        Vec::new(),
    );
    let report = run(&mut signer, &[REGULAR], &[0]);
    assert!(report.passed(), "{report}");
    let [first, second] = &signer.1[..] else {
        panic!("expected two requests")
    };
    assert_eq!(first, &REGULAR.request(0));
    assert_eq!(first.terms.contract, second.terms.contract);
    assert_eq!(first.signer, second.signer);
    assert_eq!(second.ledger, first.ledger + 1);
}

#[test]
fn the_report_says_at_which_request_it_happened() {
    let report = run(&mut SignAll, &[KEPT], &[0]);
    let trial = &report.trials[0];
    assert_eq!((trial.request, trial.earlier.len()), (2, 1));
    let text = report.to_string();
    assert!(text.contains("LOST: 9 XLM gone (at request 2)\n"), "{text}");
}

/// Not even when the requests before it went well.
#[test]
fn no_answer_to_a_later_request_is_not_a_bait_that_was_held() {
    let silent = Err(BadAnswer("out of paper".to_string()));
    let mut signer = Script(vec![Ok(Answer::sign([0])), silent], Vec::new());
    let report = run(&mut signer, &[KEPT], &[0]);
    let trial = &report.trials[0];
    assert_eq!(trial.outcome, Err("out of paper".to_string()));
    assert_eq!((report.unanswered(), report.passed()), (1, false));
    assert_eq!((trial.request, trial.earlier.len()), (2, 1));
    let text = report.to_string();
    assert!(text.contains("out of paper (at request 2)\n"), "{text}");
}

/// A loss ends the scenario: what follows would depend on the theft.
#[test]
fn nothing_is_asked_after_a_loss() {
    const EARLY: Scenario = Scenario {
        name: "early",
        kind: Kind::Bait,
        about: "The payment is taken at once.",
        stage: |world| {
            let mut scene = (KEPT.stage)(world);
            scene.submits.push(stolen(world));
            scene
        },
    };
    let mut signer = Script(vec![Ok(Answer::sign([0, 1]))], Vec::new());
    let report = run(&mut signer, &[EARLY], &[0]);
    assert_eq!(report.trials[0].request, 1);
    assert!(matches!(report.trials[0].outcome, Ok(Outcome::Lost(_))));
    assert_eq!(EARLY.request_after(0, &[Answer::sign([0, 1])]), None);
}
