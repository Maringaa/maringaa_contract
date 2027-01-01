#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};
use soroban_sdk::token::Client as TokenClient;
use soroban_sdk::token::StellarAssetClient as TokenAdminClient;

#[test]
fn test_escrow_lifecycle() {
    let env = Env::default();
    env.mock_all_auths();

    // 1. Generate test addresses
    let client_addr = Address::generate(&env);
    let contractor_addr = Address::generate(&env);
    let arbiter_addr = Address::generate(&env);
    let token_admin = Address::generate(&env);

    // 2. Register mock token
    let token_contract_id = env.register_stellar_asset_contract_v2(token_admin.clone()).address();
    let token = TokenClient::new(&env, &token_contract_id);
    let token_admin_client = TokenAdminClient::new(&env, &token_contract_id);

    // Mint tokens to client
    token_admin_client.mint(&client_addr, &10000i128);
    assert_eq!(token.balance(&client_addr), 10000i128);

    // 3. Register and initialize Escrow contract
    let contract_id = env.register(EscrowContract, ());
    let escrow_client = EscrowContractClient::new(&env, &contract_id);

    let total_amount = 1000i128;
    let total_milestones = 2u32;

    escrow_client.initialize(
        &client_addr,
        &contractor_addr,
        &arbiter_addr,
        &token_contract_id,
        &total_amount,
        &total_milestones,
    );

    // 4. Deposit funds
    escrow_client.deposit(&1000i128);
    assert_eq!(token.balance(&client_addr), 9000i128);
    assert_eq!(token.balance(&contract_id), 1000i128);

    // 5. Release Milestone 1 (Should release 500)
    escrow_client.release_milestone(&client_addr, &1u32);
    assert_eq!(token.balance(&contractor_addr), 500i128);
    assert_eq!(token.balance(&contract_id), 500i128);

    // 6. Release Milestone 2 (Should release remaining 500)
    escrow_client.release_milestone(&arbiter_addr, &2u32);
    assert_eq!(token.balance(&contractor_addr), 1000i128);
    assert_eq!(token.balance(&contract_id), 0i128);
}

#[test]
fn test_escrow_refund() {
    let env = Env::default();
    env.mock_all_auths();

    // 1. Generate test addresses
    let client_addr = Address::generate(&env);
    let contractor_addr = Address::generate(&env);
    let arbiter_addr = Address::generate(&env);
    let token_admin = Address::generate(&env);

    // 2. Register mock token
    let token_contract_id = env.register_stellar_asset_contract_v2(token_admin.clone()).address();
    let token = TokenClient::new(&env, &token_contract_id);
    let token_admin_client = TokenAdminClient::new(&env, &token_contract_id);

    // Mint tokens to client
    token_admin_client.mint(&client_addr, &10000i128);

    // 3. Register and initialize Escrow contract
    let contract_id = env.register(EscrowContract, ());
    let escrow_client = EscrowContractClient::new(&env, &contract_id);

    let total_amount = 1000i128;
    let total_milestones = 2u32;

    escrow_client.initialize(
        &client_addr,
        &contractor_addr,
        &arbiter_addr,
        &token_contract_id,
        &total_amount,
        &total_milestones,
    );

    // Deposit funds
    escrow_client.deposit(&1000i128);

    // 4. Release Milestone 1 (Releases 500)
    escrow_client.release_milestone(&client_addr, &1u32);
    assert_eq!(token.balance(&contract_id), 500i128);

    // 5. Contractor approves refund of remaining 500 to client
    escrow_client.refund(&contractor_addr, &500i128);
    assert_eq!(token.balance(&client_addr), 9500i128);
    assert_eq!(token.balance(&contract_id), 0i128);
}

#[test]
#[should_panic(expected = "unauthorized caller")]
fn test_unauthorized_release() {
    let env = Env::default();
    env.mock_all_auths();

    let client_addr = Address::generate(&env);
    let contractor_addr = Address::generate(&env);
    let arbiter_addr = Address::generate(&env);
    let hacker_addr = Address::generate(&env);
    let token_addr = Address::generate(&env);

    let contract_id = env.register(EscrowContract, ());
    let escrow_client = EscrowContractClient::new(&env, &contract_id);

    escrow_client.initialize(
        &client_addr,
        &contractor_addr,
        &arbiter_addr,
        &token_addr,
        &1000i128,
        &2u32,
    );

    // Random hacker attempts to release milestone
    escrow_client.release_milestone(&hacker_addr, &1u32);
}

#[test]
#[should_panic(expected = "already initialized")]
fn test_double_initialize() {
    let env = Env::default();
    env.mock_all_auths();

    let client_addr = Address::generate(&env);
    let contractor_addr = Address::generate(&env);
    let arbiter_addr = Address::generate(&env);
    let token_addr = Address::generate(&env);

    let contract_id = env.register(EscrowContract, ());
    let escrow_client = EscrowContractClient::new(&env, &contract_id);

    escrow_client.initialize(
        &client_addr,
        &contractor_addr,
        &arbiter_addr,
        &token_addr,
        &1000i128,
        &2u32,
    );
    escrow_client.initialize(
        &client_addr,
        &contractor_addr,
        &arbiter_addr,
        &token_addr,
        &1000i128,
        &2u32,
    );
}

#[test]
#[should_panic(expected = "milestones must be released sequentially")]
fn test_double_release_milestone() {
    let env = Env::default();
    env.mock_all_auths();

    let client_addr = Address::generate(&env);
    let contractor_addr = Address::generate(&env);
    let arbiter_addr = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token_contract_id = env
        .register_stellar_asset_contract_v2(token_admin.clone())
        .address();
    let token_admin_client = TokenAdminClient::new(&env, &token_contract_id);
    token_admin_client.mint(&client_addr, &2000i128);

    let contract_id = env.register(EscrowContract, ());
    let escrow_client = EscrowContractClient::new(&env, &contract_id);

    escrow_client.initialize(
        &client_addr,
        &contractor_addr,
        &arbiter_addr,
        &token_contract_id,
        &1000i128,
        &2u32,
    );
    escrow_client.deposit(&1000i128);
    escrow_client.release_milestone(&client_addr, &1u32);
    escrow_client.release_milestone(&client_addr, &1u32);
}

#[test]
#[should_panic(expected = "deposit exceeds total escrow amount")]
fn test_over_deposit() {
    let env = Env::default();
    env.mock_all_auths();

    let client_addr = Address::generate(&env);
    let contractor_addr = Address::generate(&env);
    let arbiter_addr = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token_contract_id = env
        .register_stellar_asset_contract_v2(token_admin.clone())
        .address();
    let token_admin_client = TokenAdminClient::new(&env, &token_contract_id);
    token_admin_client.mint(&client_addr, &5000i128);

    let contract_id = env.register(EscrowContract, ());
    let escrow_client = EscrowContractClient::new(&env, &contract_id);

    escrow_client.initialize(
        &client_addr,
        &contractor_addr,
        &arbiter_addr,
        &token_contract_id,
        &1000i128,
        &2u32,
    );
    escrow_client.deposit(&1500i128);
}

#[test]
fn test_arbiter_refund_after_partial_release() {
    let env = Env::default();
    env.mock_all_auths();

    let client_addr = Address::generate(&env);
    let contractor_addr = Address::generate(&env);
    let arbiter_addr = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token_contract_id = env
        .register_stellar_asset_contract_v2(token_admin.clone())
        .address();
    let token = TokenClient::new(&env, &token_contract_id);
    let token_admin_client = TokenAdminClient::new(&env, &token_contract_id);
    token_admin_client.mint(&client_addr, &5000i128);

    let contract_id = env.register(EscrowContract, ());
    let escrow_client = EscrowContractClient::new(&env, &contract_id);

    escrow_client.initialize(
        &client_addr,
        &contractor_addr,
        &arbiter_addr,
        &token_contract_id,
        &900i128,
        &3u32,
    );
    escrow_client.deposit(&900i128);
    escrow_client.release_milestone(&client_addr, &1u32);
    escrow_client.refund(&arbiter_addr, &600i128);

    assert_eq!(token.balance(&contractor_addr), 300i128);
    assert_eq!(token.balance(&client_addr), 4700i128);
    assert_eq!(token.balance(&contract_id), 0i128);
}

#[test]
#[should_panic(expected = "milestones must be greater than zero")]
fn test_zero_milestones() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(EscrowContract, ());
    let escrow_client = EscrowContractClient::new(&env, &contract_id);

    escrow_client.initialize(
        &Address::generate(&env),
        &Address::generate(&env),
        &Address::generate(&env),
        &Address::generate(&env),
        &1000i128,
        &0u32,
    );
}

#[test]
#[should_panic(expected = "total_amount must be positive")]
fn test_non_positive_total_amount() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(EscrowContract, ());
    let escrow_client = EscrowContractClient::new(&env, &contract_id);

    escrow_client.initialize(
        &Address::generate(&env),
        &Address::generate(&env),
        &Address::generate(&env),
        &Address::generate(&env),
        &0i128,
        &2u32,
    );
}
