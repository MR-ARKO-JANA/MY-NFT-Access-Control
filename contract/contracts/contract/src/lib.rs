#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

// We define the keys for our storage. 
// Admin is a singleton, AccessNode maps an Address to their access status.
#[contracttype]
pub enum DataKey {
    Admin,
    AccessNode(Address),
}

#[contract]
pub struct NftAccessControl;

#[contractimpl]
impl NftAccessControl {
    /// Initializes the contract and sets the administrator.
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Contract is already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Grants access to a specific user. Only the admin can call this.
    pub fn grant_access(env: Env, user: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        
        // Ensure the transaction is signed by the admin
        admin.require_auth();
        
        // Store the user's access flag permanently
        env.storage().persistent().set(&DataKey::AccessNode(user.clone()), &true);
    }

    /// Revokes access from a specific user. Only the admin can call this.
    pub fn revoke_access(env: Env, user: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        
        env.storage().persistent().remove(&DataKey::AccessNode(user));
    }

    /// Checks if a user has access. Anyone can call this to verify.
    pub fn has_access(env: Env, user: Address) -> bool {
        env.storage().persistent().has(&DataKey::AccessNode(user))
    }
}