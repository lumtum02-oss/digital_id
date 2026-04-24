#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, String};

#[derive(Debug, Clone, PartialEq)]
#[contracttype]
pub struct IdentityRecord {
    pub name: String,
    pub dob: u64,
    pub document_hash: String,
    pub verified: bool,
}

#[contract]
pub struct DigitalId;

#[contractimpl]
impl DigitalId {
    /// Initialize the contract
    pub fn init(env: Env) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
    }

    /// Admin registers a new identity
    pub fn register_id(env: Env, owner: Address, name: String, dob: u64, document_hash: String) {
        let mut identities: Map<Address, IdentityRecord> = env
            .storage()
            .instance()
            .get(&"identities")
            .unwrap_or(Map::new(&env));

        if identities.contains_key(owner.clone()) {
            panic!("Identity already registered");
        }

        identities.set(owner.clone(), IdentityRecord {
            name,
            dob,
            document_hash,
            verified: false,
        });

        env.storage().instance().set(&"identities", &identities);
    }

    /// User updates their own identity
    pub fn update_id(env: Env, owner: Address, name: String, dob: u64, document_hash: String) {
        owner.require_auth();

        let mut identities: Map<Address, IdentityRecord> = env
            .storage()
            .instance()
            .get(&"identities")
            .unwrap_or(Map::new(&env));

        if !identities.contains_key(owner.clone()) {
            panic!("Identity not found");
        }

        // Preserve verification status on update
        let current = identities.get(owner.clone()).unwrap();
        identities.set(owner.clone(), IdentityRecord {
            name,
            dob,
            document_hash,
            verified: current.verified,
        });

        env.storage().instance().set(&"identities", &identities);
    }

    /// Verifier checks if an identity is registered
    pub fn verify_id(env: Env, owner: Address) -> bool {
        let identities: Map<Address, IdentityRecord> = env
            .storage()
            .instance()
            .get(&"identities")
            .unwrap_or(Map::new(&env));

        identities.contains_key(owner)
    }

    /// Get identity info for an owner
    pub fn get_id_info(env: Env, owner: Address) -> (String, u64, String) {
        let identities: Map<Address, IdentityRecord> = env
            .storage()
            .instance()
            .get(&"identities")
            .unwrap_or(Map::new(&env));

        match identities.get(owner) {
            Some(record) => (record.name, record.dob, record.document_hash),
            None => panic!("Identity not found"),
        }
    }
}
