# Barangay Relief Ledger

A secure, decentralized disaster relief distribution engine built on the Stellar network using the Soroban Smart Contract SDK. This ledger automates emergency aid distribution (e.g., stablecoins like USDC) directly to whitelisted citizen wallets, ensuring complete financial transparency, eliminating duplicate claims, and preventing unauthorized access.

---

## CONTRACT ID 
Contract ID: CDX6HBGPZBPCWGQ4ESE4FS4DQTU6TMHD2NPNNZZ7K7O32AYNDPJ73T5F
![picture](123.png)

## 🏗️ Core Architecture & Operational Lifecycle

The smart contract decouples the administrative setup from the public distribution engine to protect state values on the ledger.

[ Barangay LGU / Admin ]
              │
              ▼  (1. initialize & 2. add_beneficiaries)
┌──────────────────────────────────────────┐
│          BarangayReliefLedger            │
│  ──────────────────────────────────────  │
│  • Whitelist Registry (Persistent)       │ <─── Prevents Sybil/Unlisted Claims
│  • Claim Registry     (Persistent)       │ <─── Prevents Double-Spending
│  • Emergency Pause Switch (Instance)     │
└──────────────────────────────────────────┘
│
▼  (3. claim_relief)
[ Eligible Citizen ] ───► Receives Instant Payout (e.g., 1500 USDC)


1. **Initialization:** The contract is configured with an Admin authority wallet, the target Stablecoin Token contract address, a fixed household payout amount, and is set to active.
2. **Batch Whitelisting:** The Admin signs a transaction to upload audited batches of displaced citizen wallet addresses into the contract's persistent storage registry.
3. **Instant Claim Verification:** Whitelisted citizens call the contract directly to claim their aid. The contract checks if the campaign is active, verifies the citizen's eligibility, checks for duplicate claims, updates the state to "claimed", and executes an automated token transfer from its vault.

---

## 📂 Project Structure

```text
├── Cargo.toml                  # Root Workspace configuration & release profile
├── README.md                   # System documentation
└── contracts
    └── relief
        ├── Cargo.toml          # Contract package configuration & dependencies
        ├── Makefile
        └── src
            ├── lib.rs          # Core smart contract logic (State & Implementations)
            └── test.rs         # Local simulation & automated edge-case test suite

## License 
MIT License
Copyright (c) 2026 Barangay Relief Ledger Contributors
Licensed under the MIT License. You may use, modify, and distribute this code freely, provided this notice is included.


