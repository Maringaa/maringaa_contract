#![no_std]
use soroban_sdk::{contract, contractevent, contractimpl, contracttype, Address, Env, Map};

#[contract]
pub struct RevenueSplitterContract;

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Owner,
    Token,
    Shares,
    Initialized,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RevenueSplitEvent {
    pub splitter: Address,
    pub sender: Address,
    pub amount: i128,
}

#[contractimpl]
impl RevenueSplitterContract {
    /// Initializes splitter with array of recipients and shares (basis points, e.g. 500 = 5%)
    pub fn initialize(
        env: Env,
        owner: Address,
        token: Address,
        shares: Map<Address, u32>,
    ) {
        if env.storage().instance().has(&DataKey::Initialized) {
            panic!("already initialized");
        }

        if shares.is_empty() {
            panic!("shares cannot be empty");
        }

        // Validate shares sum to 10000 (100.00%) and no recipient has a 0 share
        let mut total_shares: u32 = 0;
        for item in shares.iter() {
            let (_, share) = item;
            if share == 0 {
                panic!("recipient share must be positive");
            }
            total_shares += share;
        }

        if total_shares != 10000 {
            panic!("shares must sum to exactly 10000 basis points");
        }

        env.storage().instance().set(&DataKey::Owner, &owner);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Shares, &shares);
        env.storage().instance().set(&DataKey::Initialized, &true);
    }

    /// Receives payment and splits it instantly to all recipients
    pub fn distribute(env: Env, sender: Address, amount: i128) {
        if amount <= 0 {
            panic!("distribution amount must be positive");
        }
        sender.require_auth();

        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let shares: Map<Address, u32> = env.storage().instance().get(&DataKey::Shares).unwrap();

        // First transfer the full amount to this contract
        let token_client = soroban_sdk::token::Client::new(&env, &token_addr);
        token_client.transfer(&sender, env.current_contract_address(), &amount);

        let mut distributed_sum: i128 = 0;
        let shares_keys = shares.keys();
        let keys_len = shares_keys.len();

        for i in 0..keys_len {
            let recipient = shares_keys.get(i).unwrap();
            let share = shares.get(recipient.clone()).unwrap();

            let share_amount = if i == keys_len - 1 {
                // Last recipient gets the remaining balance to avoid rounding errors
                amount - distributed_sum
            } else {
                (amount * share as i128) / 10000i128
            };

            if share_amount > 0 {
                token_client.transfer(&env.current_contract_address(), &recipient, &share_amount);
                distributed_sum += share_amount;
            }
        }

        // Emit revenue split event
        RevenueSplitEvent {
            splitter: env.current_contract_address(),
            sender,
            amount,
        }.publish(&env);
    }
}

mod test;
