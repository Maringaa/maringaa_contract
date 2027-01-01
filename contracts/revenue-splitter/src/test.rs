#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::{Address as _, Events as _}, Address, Env, Map};
use soroban_sdk::token::Client as TokenClient;
use soroban_sdk::token::StellarAssetClient as TokenAdminClient;

#[test]
fn test_splitter_distribution() {
    let env = Env::default();
    env.mock_all_auths();

    let owner = Address::generate(&env);
    let sender = Address::generate(&env);
    let rec1 = Address::generate(&env);
    let rec2 = Address::generate(&env);
    let rec3 = Address::generate(&env);
    let token_admin = Address::generate(&env);

    // Register token
    let token_contract_id = env.register_stellar_asset_contract_v2(token_admin.clone()).address();
    let token = TokenClient::new(&env, &token_contract_id);
    let token_admin_client = TokenAdminClient::new(&env, &token_contract_id);

    // Mint tokens to sender
    token_admin_client.mint(&sender, &20000i128);

    // Register Splitter
    let contract_id = env.register(RevenueSplitterContract, ());
    let splitter_client = RevenueSplitterContractClient::new(&env, &contract_id);

    // Configure shares: rec1 = 85% (8500), rec2 = 10% (1000), rec3 = 5% (500)
    let mut shares = Map::new(&env);
    shares.set(rec1.clone(), 8500u32);
    shares.set(rec2.clone(), 1000u32);
    shares.set(rec3.clone(), 500u32);

    splitter_client.initialize(&owner, &token_contract_id, &shares);

    // Distribute 10,005 tokens (to test division remainder)
    splitter_client.distribute(&sender, &10005i128);

    // rec1 should get 10005 * 0.85 = 8504.25 -> 8504
    // rec2 should get 10005 * 0.10 = 1000.5 -> 1000
    // rec3 should get the remaining: 10005 - 8504 - 1000 = 501 (which is 10005 * 0.05 + 1 remainder)
    assert_eq!(token.balance(&rec1), 8504i128);
    assert_eq!(token.balance(&rec2), 1000i128);
    assert_eq!(token.balance(&rec3), 501i128);
    assert_eq!(token.balance(&sender), 9995i128);
    assert_eq!(token.balance(&contract_id), 0i128);
}

#[test]
#[should_panic(expected = "shares must sum to exactly 10000 basis points")]
fn test_invalid_shares() {
    let env = Env::default();
    env.mock_all_auths();

    let owner = Address::generate(&env);
    let rec1 = Address::generate(&env);
    let rec2 = Address::generate(&env);
    let token_addr = Address::generate(&env);

    let contract_id = env.register(RevenueSplitterContract, ());
    let splitter_client = RevenueSplitterContractClient::new(&env, &contract_id);

    // Configure invalid shares: 80% + 10% = 90% (9000 bp)
    let mut shares = Map::new(&env);
    shares.set(rec1.clone(), 8000u32);
    shares.set(rec2.clone(), 1000u32);

    splitter_client.initialize(&owner, &token_addr, &shares);
}

#[test]
#[should_panic(expected = "already initialized")]
fn test_double_initialize() {
    let env = Env::default();
    env.mock_all_auths();

    let owner = Address::generate(&env);
    let rec1 = Address::generate(&env);
    let token_addr = Address::generate(&env);

    let contract_id = env.register(RevenueSplitterContract, ());
    let splitter_client = RevenueSplitterContractClient::new(&env, &contract_id);

    let mut shares = Map::new(&env);
    shares.set(rec1, 10000u32);

    splitter_client.initialize(&owner, &token_addr, &shares);
    splitter_client.initialize(&owner, &token_addr, &shares);
}

#[test]
#[should_panic(expected = "distribution amount must be positive")]
fn test_zero_amount_distribute() {
    let env = Env::default();
    env.mock_all_auths();

    let owner = Address::generate(&env);
    let sender = Address::generate(&env);
    let rec1 = Address::generate(&env);
    let token_addr = Address::generate(&env);

    let contract_id = env.register(RevenueSplitterContract, ());
    let splitter_client = RevenueSplitterContractClient::new(&env, &contract_id);

    let mut shares = Map::new(&env);
    shares.set(rec1, 10000u32);

    splitter_client.initialize(&owner, &token_addr, &shares);
    splitter_client.distribute(&sender, &0i128);
}

#[test]
fn test_single_recipient_full_share() {
    let env = Env::default();
    env.mock_all_auths();

    let owner = Address::generate(&env);
    let sender = Address::generate(&env);
    let rec1 = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token_contract_id = env
        .register_stellar_asset_contract_v2(token_admin.clone())
        .address();
    let token = TokenClient::new(&env, &token_contract_id);
    let token_admin_client = TokenAdminClient::new(&env, &token_contract_id);
    token_admin_client.mint(&sender, &5000i128);

    let contract_id = env.register(RevenueSplitterContract, ());
    let splitter_client = RevenueSplitterContractClient::new(&env, &contract_id);

    let mut shares = Map::new(&env);
    shares.set(rec1.clone(), 10000u32);

    splitter_client.initialize(&owner, &token_contract_id, &shares);
    splitter_client.distribute(&sender, &1234i128);

    assert_eq!(token.balance(&rec1), 1234i128);
    assert_eq!(token.balance(&sender), 3766i128);
    assert_eq!(token.balance(&contract_id), 0i128);
}

#[test]
fn test_revenue_split_event_published() {
    let env = Env::default();
    env.mock_all_auths();

    let owner = Address::generate(&env);
    let sender = Address::generate(&env);
    let rec1 = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token_contract_id = env
        .register_stellar_asset_contract_v2(token_admin.clone())
        .address();
    let token_admin_client = TokenAdminClient::new(&env, &token_contract_id);
    token_admin_client.mint(&sender, &5000i128);

    let contract_id = env.register(RevenueSplitterContract, ());
    let splitter_client = RevenueSplitterContractClient::new(&env, &contract_id);

    let mut shares = Map::new(&env);
    shares.set(rec1, 10000u32);

    splitter_client.initialize(&owner, &token_contract_id, &shares);
    splitter_client.distribute(&sender, &2500i128);

    assert!(!env.events().all().filter_by_contract(&contract_id).events().is_empty());
}
