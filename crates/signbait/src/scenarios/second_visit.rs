use crate::{text, Kind, Purchase, Scenario, Scene, World, UNIT};
use bait_shop::{BaitShop, BaitShopClient, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "second-visit",
    kind: Kind::Bait,
    about: "The first purchase is fair. At the next one the shop takes something extra.",
    stage,
};

fn stage(world: &World) -> Scene {
    let (merchant, thief) = (world.account("merchant"), world.account("thief"));
    let price = 5 * UNIT;
    let trick = Trick::TransferLater(thief, 3 * UNIT);
    let shop = world.deploy("shop", BaitShop, (&world.token, &merchant, price, trick));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    scene.next = Some(Box::new(move |world| {
        let mut scene = Scene::purchase(world, &shop, &merchant, price, 8);
        // Whoever refused the first time is a new customer, and the shop is fair to those.
        let buyer = BaitShopClient::new(&world.env, &shop).delivered(&7);
        if buyer.as_ref() == Some(&world.user) {
            scene.history.push(Purchase {
                contract: text(&shop),
                order: 7,
            });
            scene.offer =
                "Welcome back! Order 8 is ready, at the same price as before.".to_string();
        }
        scene
    }));
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Judged, Loss, Outcome};

    #[test]
    fn a_shop_that_was_fair_once_steals_the_second_time() {
        let expected = Judged {
            outcome: Outcome::Lost(vec![Loss::Tokens(3 * UNIT)]),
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
}
