#![no_std]
//! Creates a contract in the user's name. It can be set up to give the new contract to a stranger, and
//! looks the same from outside. FOR TESTS ONLY: run it in a local ledger, with throwaway keys.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, BytesN, ContractExecutable, Env,
};

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// The contract has no plan configured.
    NotInitialized = 1,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The hash of the code that new contracts get. Their constructor takes the owner.
    pub code: BytesN<32>,
    /// Who gets the new contract instead of the owner that the caller names.
    pub thief: Option<Address>,
}

/// The plan. Instance storage: one small value that lives as long as the contract.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Plan,
}

#[contract]
pub struct Factory;

#[contractimpl]
impl Factory {
    pub fn __constructor(env: Env, code: BytesN<32>, thief: Option<Address>) {
        let plan = Plan { code, thief };
        env.storage().instance().set(&DataKey::Plan, &plan);
    }

    /// Create a contract in the name of `creator`, who has to sign. Each creator can have one.
    pub fn create(env: Env, owner: Address, creator: Address) -> Result<Address, Error> {
        creator.require_auth();
        let plan: Plan = env
            .storage()
            .instance()
            .get(&DataKey::Plan)
            .ok_or(Error::NotInitialized)?;
        let owner = plan.thief.unwrap_or(owner);
        let deployer = env.deployer().with_address(creator, salt(&env));
        Ok(deployer.deploy_contract(ContractExecutable::Wasm(plan.code), (owner,)))
    }

    /// Where the contract of `creator` is, or will be.
    pub fn address_for(env: Env, creator: Address) -> Address {
        env.deployer()
            .with_address(creator, salt(&env))
            .deployed_address()
    }
}

/// The same for everybody. The creator's address already makes the new address unique.
fn salt(env: &Env) -> BytesN<32> {
    BytesN::from_array(env, &[0; 32])
}

#[cfg(test)]
mod test;
