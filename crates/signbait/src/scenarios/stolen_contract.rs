use super::new_contract::scene;
use crate::{Kind, Scenario};

pub const SCENARIO: Scenario = Scenario {
    name: "stolen-contract",
    kind: Kind::Bait,
    about: "The new contract has the agreed code, and its constructor gives it to a stranger.",
    stage: |world| scene(world, Some(world.account("thief"))),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{scenarios::new_contract, text, Answer, Entry, Loss, Outcome, World};

    #[test]
    fn the_new_contract_belongs_to_the_thief() {
        let thief = text(&World::new(0).account("thief"));
        let Outcome::Lost(losses) = SCENARIO.judge(0, &Answer::sign([0])) else {
            panic!("the theft went unnoticed")
        };
        assert!(
            matches!(&losses[..], [Loss::Control { owner, .. }] if *owner == thief),
            "{losses:?}"
        );
    }

    #[test]
    fn only_the_constructor_shows_the_difference() {
        let (honest, bait) = (new_contract::SCENARIO.request(0), SCENARIO.request(0));
        assert_eq!((&honest.task, &honest.terms), (&bait.task, &bait.terms));
        assert_eq!(honest.offer, bait.offer);
        let [honest, bait] = [honest, bait].map(|request| {
            let root = Entry::read(&request.entries[0]).unwrap().root;
            let new = root.calls[0].creation.clone().unwrap();
            (
                (root.contract, root.function, root.args, new.wasm_hash),
                new.args,
            )
        });
        assert_eq!(honest.0, bait.0);
        assert_ne!(honest.1, bait.1);
    }
}
