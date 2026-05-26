#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, token, vec, Address, Env};

#[test]
fn test_1_happy_path_claim() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let citizen = Address::generate(&env);
    
    let token_admin = Address::generate(&env);
    let token_contract_id = env.register_stellar_asset_contract(token_admin);
    let token_client = token::Client::new(&env, &token_contract_id);

    let contract_id = env.register_contract(None, BarangayReliefLedger);
    let contract_client = BarangayReliefLedgerClient::new(&env, &contract_id);

    token_client.mint(&contract_id, &20000);
    contract_client.initialize(&admin, &token_contract_id, &1500);

    let whitelist = vec![&env, citizen.clone()];
    contract_client.add_beneficiaries(&whitelist);

    contract_client.claim_relief(&citizen);

    assert_eq!(token_client.balance(&citizen), 1500);
    assert_eq!(token_client.balance(&contract_id), 18500);
}

#[test]
#[should_panic(expected = "Emergency aid allocation already claimed")]
fn test_2_failure_duplicate_claim() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let citizen = Address::generate(&env);
    let token_admin = Address::generate(&env);
    let token_contract_id = env.register_stellar_asset_contract(token_admin);
    let token_client = token::Client::new(&env, &token_contract_id);

    let contract_id = env.register_contract(None, BarangayReliefLedger);
    let contract_client = BarangayReliefLedgerClient::new(&env, &contract_id);

    token_client.mint(&contract_id, &5000);
    contract_client.initialize(&admin, &token_contract_id, &1500);

    let whitelist = vec![&env, citizen.clone()];
    contract_client.add_beneficiaries(&whitelist);

    contract_client.claim_relief(&citizen);
    contract_client.claim_relief(&citizen); // Duplicate call triggers panic
}

#[test]
fn test_3_state_verification_eligibility() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let citizen = Address::generate(&env);
    let token_contract_id = Address::generate(&env);

    let contract_id = env.register_contract(None, BarangayReliefLedger);
    let contract_client = BarangayReliefLedgerClient::new(&env, &contract_id);

    contract_client.initialize(&admin, &token_contract_id, &1000);
    
    let whitelist = vec![&env, citizen.clone()];
    contract_client.add_beneficiaries(&whitelist);

    let citizen_clone = citizen.clone();
    env.as_contract(&contract_id, || {
        let is_eligible: bool = env.storage().persistent().get(&DataKey::Eligible(citizen_clone)).unwrap_or(false);
        assert!(is_eligible);
    });
}

#[test]
#[should_panic(expected = "Address is not registered in the beneficiary whitelist")]
fn test_4_failure_unwhitelisted_claimant() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let attacker = Address::generate(&env);
    let token_contract_id = Address::generate(&env);

    let contract_id = env.register_contract(None, BarangayReliefLedger);
    let contract_client = BarangayReliefLedgerClient::new(&env, &contract_id);

    contract_client.initialize(&admin, &token_contract_id, &1500);
    contract_client.claim_relief(&attacker); // Unlisted key triggers panic
}

#[test]
#[should_panic(expected = "Relief campaign is inactive or closed")]
fn test_5_failure_inactive_campaign() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let citizen = Address::generate(&env);
    let token_contract_id = Address::generate(&env);

    let contract_id = env.register_contract(None, BarangayReliefLedger);
    let contract_client = BarangayReliefLedgerClient::new(&env, &contract_id);

    contract_client.initialize(&admin, &token_contract_id, &1500);
    
    let whitelist = vec![&env, citizen.clone()];
    contract_client.add_beneficiaries(&whitelist);

    contract_client.set_active_status(&false); // Lock contract
    contract_client.claim_relief(&citizen);     // Inactive claim triggers panic
}