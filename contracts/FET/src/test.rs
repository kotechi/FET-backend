#![cfg(test)]

use super::*;
use soroban_sdk::{vec, Env, String};

#[test]
fn test() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);

    // Require auth
    user.require_auth();

    // Check owner
    let owner: Address = env.storage().instance().get(&OWNER).unwrap();
    if user != owner {
        panic!("Not authorized");
    }

    // Single value
    env.storage().instance().set(&KEY, &value);
    let value = env.storage().instance().get(&KEY).unwrap();

    // Map storage
    let mut map: Map<Address, i128> = Map::new(&env);
    map.set(user, amount);
    env.storage().instance().set(&MAP_KEY, &map);

    // Read from map
    let map: Map<Address, i128> = env.storage().instance().get(&MAP_KEY).unwrap();
    let amount = map.get(user).unwrap_or(0);

    // Deadline check
    let now = env.ledger().timestamp();
    let deadline: u64 = env.storage().instance().get(&DEADLINE).unwrap();
    if now > deadline {
        panic!("Expired");
    }

    let words = client.hello(&String::from_str(&env, "Dev"));
    assert_eq!(
        words,
        vec![
            &env,
            String::from_str(&env, "Hello"),
            String::from_str(&env, "Dev"),
        ]
    );
}

#[test]
fn test_initialize() {
    let env = Env::default();
    let contract_id = env.register(MyContract, ());
    let client = MyContractClient::new(&env, &contract_id);
    let owner = Address::generate(&env);

    env.mock_all_auths();
    client.initialize(&owner);

    // Assert here
}