#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,             // Barangay LGU authority
    Token,             // Stablecoin asset address (USDC)
    PayoutAmount,      // Amount disbursed per family (e.g., 1500)
    IsActive,          // Emergency switch to pause/unpause claims
    Eligible(Address), // Registry to check if a citizen is whitelisted
    Claimed(Address),  // Registry to check if a citizen already got paid
}

#[contract]
pub struct BarangayReliefLedger;

#[contractimpl]
impl BarangayReliefLedger {
    /// Establishes the admin authority, stablecoin type, and standard payout allocation size
    pub fn initialize(env: Env, admin: Address, token: Address, payout_amount: i128) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Campaign already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::PayoutAmount, &payout_amount);
        env.storage().instance().set(&DataKey::IsActive, &true);
    }

    /// Admin-only function to batch upload pre-verified disaster victims into persistent storage
    pub fn add_beneficiaries(env: Env, beneficiaries: Vec<Address>) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        for beneficiary in beneficiaries.iter() {
            env.storage().persistent().set(&DataKey::Eligible(beneficiary), &true);
        }
    }

    /// Public execution pathway for whitelisted citizens to claim their immediate aid
    pub fn claim_relief(env: Env, citizen: Address) {
        citizen.require_auth();

        let is_active: bool = env.storage().instance().get(&DataKey::IsActive).unwrap_or(false);
        if !is_active {
            panic!("Relief campaign is inactive or closed");
        }

        let is_eligible: bool = env.storage().persistent().get(&DataKey::Eligible(citizen.clone())).unwrap_or(false);
        if !is_eligible {
            panic!("Address is not registered in the beneficiary whitelist");
        }

        let already_claimed: bool = env.storage().persistent().get(&DataKey::Claimed(citizen.clone())).unwrap_or(false);
        if already_claimed {
            panic!("Emergency aid allocation already claimed");
        }

        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let payout: i128 = env.storage().instance().get(&DataKey::PayoutAmount).unwrap();
        let current_contract_addr = env.current_contract_address();

        let token_client = token::Client::new(&env, &token_addr);

        // State updated BEFORE token transfer to mathematically prevent re-entrancy bugs
        env.storage().persistent().set(&DataKey::Claimed(citizen.clone()), &true);
        token_client.transfer(&current_contract_addr, &citizen, &payout);
    }

    /// Allows the admin to lock down the contract when the relief distribution drive concludes
    pub fn set_active_status(env: Env, active: bool) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        env.storage().instance().set(&DataKey::IsActive, &active);
    }
}

#[cfg(test)]
mod test;