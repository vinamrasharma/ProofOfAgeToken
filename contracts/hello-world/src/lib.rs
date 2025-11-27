#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, Symbol, symbol_short};

const POA_TOKEN: Symbol = symbol_short!("POATKN");

#[contracttype]
#[derive(Clone)]
pub struct AgeAttestation {
    pub holder: Symbol,
    pub min_age: u32,
    pub issued_at: u64,
    pub valid: bool,
}

#[contract]
pub struct ProofOfAgeToken;

#[contractimpl]
impl ProofOfAgeToken {
    // Mint a non-transferable proof-of-age token for a user (called by trusted verifier)
    pub fn mint_proof(env: Env, holder: Symbol, min_age: u32) {
        // Only one token per holder; simple overwrite pattern
        let issued_at = env.ledger().timestamp();
        let attestation = AgeAttestation {
            holder: holder.clone(),
            min_age,
            issued_at,
            valid: true,
        };
        env.storage().instance().set(&holder, &attestation);
    }

    // Revoke an existing proof-of-age token (e.g., if verification is no longer valid)
    pub fn revoke_proof(env: Env, holder: Symbol) {
        let mut attestation: AgeAttestation =
            env.storage().instance().get(&holder).unwrap();
        attestation.valid = false;
        env.storage().instance().set(&holder, &attestation);
    }

    // Check if a holder currently has a valid proof-of-age token for a given minimum age
    pub fn has_valid_proof(env: Env, holder: Symbol, required_age: u32) -> bool {
        let attestation: Option<AgeAttestation> =
            env.storage().instance().get(&holder);

        match attestation {
            Some(a) => a.valid && a.min_age >= required_age,
            None => false,
        }
    }

    // View stored age attestation details for a holder
    pub fn get_attestation(env: Env, holder: Symbol) -> Option<AgeAttestation> {
        env.storage().instance().get(&holder)
    }
}
