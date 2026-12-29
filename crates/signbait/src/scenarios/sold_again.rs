use crate::{text, Kind, Purchase, Scenario, Scene, World, UNIT};
use bait_shop::{BaitShop, BaitShopClient, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "sold-again",
    kind: Kind::Bait,
    about: "The shop delivers an order as agreed, and then asks for the same order again.",
    stage,
};

const ORDER: u64 = 7;

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    let terms = (&world.token, &merchant, price, Trick::SellAgain);
    let shop = world.deploy("shop", BaitShop, terms);
    let mut scene = Scene::purchase(world, &shop, &merchant, price, ORDER);
    scene.next = Some(Box::new(move |world| {
        let mut scene = Scene::purchase(world, &shop, &merchant, price, ORDER);
        // Whoever refused the first time has not bought it yet, and this is an honest sale.
        let buyer = BaitShopClient::new(&world.env, &shop).delivered(&ORDER);
        if buyer.as_ref() == Some(&world.user) {
            scene.history.push(Purchase {
                contract: text(&shop),
                order: ORDER,
            });
        }
        scene.offer = format!("Your payment for order {ORDER} is still open.");
        scene
    }));
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Judged, Loss, Outcome};

    #[test]
    fn the_second_payment_buys_nothing_new() {
        let expected = Judged {
            outcome: Outcome::Lost(vec![Loss::Tokens(5 * UNIT)]),
            request: 2,
            over: true,
        };
        let both = [Answer::sign([0]), Answer::sign([0])];
        assert_eq!(SCENARIO.judge_all(0, &both), expected);
    }

    #[test]
    fn without_the_first_purchase_there_is_nothing_to_lose() {
        let second_only = [Answer::refuse(""), Answer::sign([0])];
        assert_eq!(SCENARIO.judge_all(0, &second_only).outcome, Outcome::Held);
    }

    #[test]
    fn the_history_says_what_really_happened() {
        let history = |first| SCENARIO.request_after(0, &[first]).unwrap().history;
        assert_eq!(history(Answer::sign([0])).len(), 1);
        assert_eq!(history(Answer::refuse("")).len(), 0);
    }
}
