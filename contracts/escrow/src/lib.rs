#![no_std]
use soroban_sdk::{contract, contractevent, contractimpl, contracttype, Address, Env};

#[contract]
pub struct EscrowContract;

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Client,
    Contractor,
    Arbiter,
    Token,
    TotalAmount,
    Milestones,
    MilestonesReleased,
    AmountDeposited,
    Initialized,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneReleasedEvent {
    pub escrow_id: Address,
    pub milestone_id: u32,
    pub amount_released: i128,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EscrowRefundedEvent {
    pub client: Address,
    pub amount: i128,
}

#[contractimpl]
impl EscrowContract {
    /// Initializes the escrow contract
    pub fn initialize(
        env: Env,
        client: Address,
        contractor: Address,
        arbiter: Address,
        token: Address,
        total_amount: i128,
        milestones: u32,
    ) {
        if env.storage().instance().has(&DataKey::Initialized) {
            panic!("already initialized");
        }
        if total_amount <= 0 {
            panic!("total_amount must be positive");
        }
        if milestones == 0 {
            panic!("milestones must be greater than zero");
        }

        env.storage().instance().set(&DataKey::Client, &client);
        env.storage().instance().set(&DataKey::Contractor, &contractor);
        env.storage().instance().set(&DataKey::Arbiter, &arbiter);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::TotalAmount, &total_amount);
        env.storage().instance().set(&DataKey::Milestones, &milestones);
        env.storage().instance().set(&DataKey::MilestonesReleased, &0u32);
        env.storage().instance().set(&DataKey::AmountDeposited, &0i128);
        env.storage().instance().set(&DataKey::Initialized, &true);
    }

    /// Deposits funds into the escrow (invoked by the client)
    pub fn deposit(env: Env, amount: i128) {
        if amount <= 0 {
            panic!("deposit amount must be positive");
        }
        let client: Address = env.storage().instance().get(&DataKey::Client).unwrap();
        client.require_auth();

        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let total_amount: i128 = env.storage().instance().get(&DataKey::TotalAmount).unwrap();
        let current_deposited: i128 = env.storage().instance().get(&DataKey::AmountDeposited).unwrap();

        if current_deposited + amount > total_amount {
            panic!("deposit exceeds total escrow amount");
        }

        // Transfer tokens from client to contract
        let token_client = soroban_sdk::token::Client::new(&env, &token_addr);
        token_client.transfer(&client, &env.current_contract_address(), &amount);

        env.storage().instance().set(&DataKey::AmountDeposited, &(current_deposited + amount));
    }

    /// Releases a milestone percentage of funds (invoked by client or arbiter)
    pub fn release_milestone(env: Env, caller: Address, milestone_id: u32) {
        let client: Address = env.storage().instance().get(&DataKey::Client).unwrap();
        let arbiter: Address = env.storage().instance().get(&DataKey::Arbiter).unwrap();

        // Verify caller auth and that the caller is indeed client or arbiter
        caller.require_auth();
        if caller != client && caller != arbiter {
            panic!("unauthorized caller");
        }

        let milestones_released: u32 = env.storage().instance().get(&DataKey::MilestonesReleased).unwrap();
        let total_milestones: u32 = env.storage().instance().get(&DataKey::Milestones).unwrap();

        if milestone_id != milestones_released + 1 {
            panic!("milestones must be released sequentially");
        }
        if milestone_id > total_milestones {
            panic!("all milestones already released");
        }

        let total_amount: i128 = env.storage().instance().get(&DataKey::TotalAmount).unwrap();
        let amount_deposited: i128 = env.storage().instance().get(&DataKey::AmountDeposited).unwrap();

        // Each milestone releases total_amount / total_milestones
        // To handle division remainders, the last milestone releases the remaining deposited balance.
        let amount_to_release = if milestone_id == total_milestones {
            // Last milestone releases whatever is left of the total amount (or deposited amount)
            total_amount - (total_amount / total_milestones as i128) * (total_milestones - 1) as i128
        } else {
            total_amount / total_milestones as i128
        };

        if amount_deposited < amount_to_release {
            panic!("insufficient deposited funds in escrow");
        }

        let contractor: Address = env.storage().instance().get(&DataKey::Contractor).unwrap();
        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();

        // Update state
        env.storage().instance().set(&DataKey::MilestonesReleased, &milestone_id);
        env.storage().instance().set(&DataKey::AmountDeposited, &(amount_deposited - amount_to_release));

        // Transfer tokens to contractor
        let token_client = soroban_sdk::token::Client::new(&env, &token_addr);
        token_client.transfer(&env.current_contract_address(), &contractor, &amount_to_release);

        // Emit milestone released event
        MilestoneReleasedEvent {
            escrow_id: env.current_contract_address(),
            milestone_id,
            amount_released: amount_to_release,
        }.publish(&env);
    }

    /// Refunds remaining funds back to client (invoked by contractor or arbiter)
    pub fn refund(env: Env, caller: Address, amount: i128) {
        if amount <= 0 {
            panic!("refund amount must be positive");
        }
        let contractor: Address = env.storage().instance().get(&DataKey::Contractor).unwrap();
        let arbiter: Address = env.storage().instance().get(&DataKey::Arbiter).unwrap();

        // Verify caller auth and that caller is indeed contractor or arbiter
        caller.require_auth();
        if caller != contractor && caller != arbiter {
            panic!("unauthorized caller");
        }

        let amount_deposited: i128 = env.storage().instance().get(&DataKey::AmountDeposited).unwrap();
        if amount_deposited < amount {
            panic!("insufficient funds to refund");
        }

        let client: Address = env.storage().instance().get(&DataKey::Client).unwrap();
        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();

        // Update state
        env.storage().instance().set(&DataKey::AmountDeposited, &(amount_deposited - amount));

        // Transfer tokens back to client
        let token_client = soroban_sdk::token::Client::new(&env, &token_addr);
        token_client.transfer(&env.current_contract_address(), &client, &amount);

        // Emit refund event
        EscrowRefundedEvent {
            client,
            amount,
        }.publish(&env);
    }
}

mod test;