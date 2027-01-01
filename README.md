# Maringa: Soroban Smart Contracts (Rust / WASM)

This project contains the on-chain programmable settlement layer for Maringa on the Stellar network. Written in Rust using the Soroban SDK, these contracts execute multi-party payouts and milestone escrows with trustless execution.

---

## ⛓️ Blockchain Integration Flow

Our backend settlement engine orchestrates blockchain state changes by submitting contract invocations and listening to indexed events.

```mermaid
graph TD
    subgraph NestJS App Server
        Saga[Settlement Saga Coordinator]
        Indexer[Stellar Ledger Indexer]
    end

    subgraph Stellar Network
        RPC[Soroban RPC Node]
        Escrow[Escrow WASM Contract]
        Splitter[Revenue Splitter WASM Contract]
        USDC[USDC Stellar Asset Contract]
    end

    Saga -->|1. Submit Tx: invoke release_milestone / distribute| RPC
    RPC -->|2. Verify Auth & execute state change| Escrow
    RPC -->|2. Verify Auth & execute split| Splitter
    Escrow -->|3. Transfer tokens| USDC
    Splitter -->|3. Transfer tokens| USDC
    USDC -.->|4. Emit Contract Event| RPC
    RPC -.->|5. ledger_close events| Indexer
    Indexer -->|6. Trigger Ledger Debit/Credit updates| Saga
```

---

## 📦 Deployed Contracts

Both contracts are **deployed and live on the Stellar Testnet** (`Test SDF Network ; September 2015`). The contract IDs below are verifiable on-chain via Stellar Expert.

| Contract | Contract ID | Explorer |
| --- | --- | --- |
| Milestone Escrow | `CA2FBFRN6Y2WUFCYTN43URSLTOQEULCO65TFEUWD4HMJQCARDEUJYKDD` | [Stellar Expert](https://stellar.expert/explorer/testnet/contract/CA2FBFRN6Y2WUFCYTN43URSLTOQEULCO65TFEUWD4HMJQCARDEUJYKDD) |
| Revenue Splitter | `CC3YJ6BAEM2EOMCOYX3UVY3DNNQ26PDA7N5KXMWRTS7HD4CWNCGZH7JM` | [Stellar Expert](https://stellar.expert/explorer/testnet/contract/CC3YJ6BAEM2EOMCOYX3UVY3DNNQ26PDA7N5KXMWRTS7HD4CWNCGZH7JM) |

> Deployer account: [`GA6UFPS7BARWOBTLWIG45HE5JK2J5RIIEO47AYRXNXJRV2N5DMIZWUAU`](https://stellar.expert/explorer/testnet/account/GA6UFPS7BARWOBTLWIG45HE5JK2J5RIIEO47AYRXNXJRV2N5DMIZWUAU). Interfaces can be inspected with `stellar contract info interface --id <CONTRACT_ID> --network testnet`.

**Working on-chain proof:** the Revenue Splitter has executed a live `distribute` that atomically split 10 XLM into a 60/40 supplier/treasury payout in a single transaction — [view on Stellar Expert](https://stellar.expert/explorer/testnet/tx/f404c8e0f0c80b365069a33ec3318605ab25d52ea46c77ddbc5328b0893a9b04).

### 1. Milestone Escrow (`contracts/escrow`)
Locks project funds on-chain and releases them to the contractor sequentially based on predefined milestone percentages. Includes dispute/arbitration refund capabilities.
*   **State Keys (Persistent):** `Client`, `Contractor`, `Arbiter`, `Token`, `TotalAmount`, `Milestones`, `MilestonesReleased`, `AmountDeposited`.
*   **Methods:**
    *   `initialize(client, contractor, arbiter, token, total_amount, milestones)`
    *   `deposit(amount)`
    *   `release_milestone(caller, milestone_id)` (requires client or arbiter authorization)
    *   `refund(amount)` (requires arbiter authorization)

### 2. Revenue Splitter (`contracts/revenue-splitter`)
Distributes incoming funds instantly to multiple recipient wallets based on basis points (where 10,000 basis points = 100.00%). Corrects for integer division rounding remainders by assigning any leftover fraction to the final recipient.
*   **State Keys (Instance):** `Owner`, `Token`, `Shares`.
*   **Methods:**
    *   `initialize(owner, token, shares)`
    *   `distribute(sender, amount)`

---

## 🚀 Running Commands

### Run Unit Tests
Execute the Rust testing suites to verify contract invariants, auth mocks, and math:
```bash
cargo test
```

### Build WebAssembly Binaries
Compile Rust contracts into highly-optimized WASM binaries for Stellar:
```bash
stellar contract build
```
Optimized binaries are written to `target/wasm32v1-none/release/`.

### Deploy to Stellar Testnet
Create a funded testnet identity, then deploy each WASM binary:
```bash
# One-time: create and fund a testnet key
stellar keys generate maringa --network testnet --fund

# Deploy the escrow contract
stellar contract deploy \
  --wasm target/wasm32v1-none/release/escrow.wasm \
  --source maringa --network testnet

# Deploy the revenue-splitter contract
stellar contract deploy \
  --wasm target/wasm32v1-none/release/revenue_splitter.wasm \
  --source maringa --network testnet
```
Each command prints a `C...` contract ID and a Stellar Expert link (see [Deployed Contracts](#-deployed-contracts) above).

---

## 🔗 Maringa Ecosystem Repositories

- **Smart Contracts (Stellar / Soroban):** [Maringaa/maringaa_contract](https://github.com/Maringaa/maringaa_contract)
- **Backend API & Double-Entry Ledger:** [Maringaa/maringaa_backend](https://github.com/Maringaa/maringaa_backend)
- **Frontend Dashboard:** [Maringaa/maringa_frontend](https://github.com/Maringaa/maringa_frontend)
- **Architecture & Specifications:** [Maringaa/maringa_docs](https://github.com/Maringaa/maringa_docs)

---

## 🤝 Contributing & License

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

Licensed under the [MIT License](LICENSE).

---

## 🧪 CI/CD Workflow

The project's GitHub Actions workflow is located at [.github/workflows/ci.yml](file:///home/samuel/works/waves/maringa/contracts/.github/workflows/ci.yml). On every push or pull request to the `main` branch, it runs:
1.  **Code Checkout**
2.  **Rust Toolchain Setup** (with `wasm32v1-none` target)
3.  **Cargo Dependency Cache Restores**
4.  **Stellar CLI installation**
5.  **Rust Unit Tests Execution** (`cargo test`)
6.  **WASM Smart Contract Compilation** (`stellar contract build`)
