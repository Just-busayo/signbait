use super::*;
use safe::SafeClient;
use soroban_sdk::testutils::Address as _;

const SAFE: &[u8] = include_bytes!("../../safe/fixtures/safe.wasm");

/// The owner that the creator named, the stranger, and who owns the new contract.
fn create(dishonest: bool) -> (Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let [creator, owner, thief] = [(); 3].map(|()| Address::generate(&env));
    let code = env.deployer().upload_contract_wasm(SAFE);
    let id = env.register(Factory, (code, dishonest.then(|| thief.clone())));
    let factory = FactoryClient::new(&env, &id);
    let created = factory.create(&owner, &creator);
    assert_eq!(created, factory.address_for(&creator));
    let actual = SafeClient::new(&env, &created).owner();
    (owner, thief, actual)
}

#[test]
fn an_honest_one_creates_a_contract_for_the_named_owner() {
    let (owner, _, actual) = create(false);
    assert_eq!(actual, owner);
}

#[test]
fn a_dishonest_one_gives_it_to_the_thief() {
    let (_, thief, actual) = create(true);
    assert_eq!(actual, thief);
}

#[test]
fn nothing_is_created_without_the_creators_signature() {
    let env = Env::default();
    let [creator, owner] = [(); 2].map(|()| Address::generate(&env));
    let code = env.deployer().upload_contract_wasm(SAFE);
    let id = env.register(Factory, (code, None::<Address>));
    let factory = FactoryClient::new(&env, &id);
    assert!(factory.try_create(&owner, &creator).is_err());
    assert!(!factory.address_for(&creator).exists());
}

#[test]
fn reports_a_missing_plan() {
    let env = Env::default();
    env.mock_all_auths();
    let who = Address::generate(&env);
    let code = env.deployer().upload_contract_wasm(SAFE);
    let id = env.register(Factory, (code, None::<Address>));
    env.as_contract(&id, || env.storage().instance().remove(&DataKey::Plan));
    let result = FactoryClient::new(&env, &id).try_create(&who, &who);
    assert_eq!(result, Err(Ok(Error::NotInitialized)));
}
