use soroban_sdk::{Env, String, Vec, BytesN};

use crate::storage_types::{DataKey, PERSISTENT_BUMP_AMOUNT, PERSISTENT_LIFETIME_THRESHOLD};

/// Errors for permission set operations
#[derive(Clone, Debug)]
#[allow(dead_code)] // Fields are used in error creation but ignored in mapping to custom Error enum
pub enum PermissionSetError {
    /// PermissionSet already exists with that ID
    AlreadyExists(u64),
    /// PermissionSet with that name already exists
    NameAlreadyExists(String),
    /// PermissionSet is not existing
    NotExisting(u64),
}

/// Permission set management functionality
pub struct PermissionSets;

impl PermissionSets {
    /// Get the name of a permission set by ID
    pub fn get_permission_set(e: &Env, id: u64) -> Option<String> {
        let key = DataKey::PermissionSet(id);
        if let Some(name) = e.storage().persistent().get(&key) {
            e.storage().persistent().extend_ttl(&key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
            Some(name)
        } else {
            None
        }
    }

    /// Get all permission set IDs
    pub fn get_permission_set_ids(e: &Env) -> Vec<u64> {
        let key = DataKey::PermissionSetIds;
        if let Some(ids) = e.storage().persistent().get(&key) {
            e.storage().persistent().extend_ttl(&key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
            ids
        } else {
            Vec::new(e)
        }
    }

    /// Get the next permission set ID
    pub fn get_next_permission_set_id(e: &Env) -> u64 {
        let key = DataKey::NextPermissionSetId;
        e.storage().instance().get(&key).unwrap_or(1)
    }

    /// Add a permission set with a specific ID
    pub fn add_permission_set(e: &Env, id: u64, name: String) -> Result<(), PermissionSetError> {
        // Check if permission set already exists
        if Self::get_permission_set(e, id).is_some() {
            return Err(PermissionSetError::AlreadyExists(id));
        }

        // Check if name already exists
        let name_hash = Self::hash_name(e, &name);
        let key = DataKey::ExistingName(name_hash);
        if e.storage().persistent().get::<DataKey, bool>(&key).unwrap_or(false) {
            return Err(PermissionSetError::NameAlreadyExists(name.clone()));
        }

        // Store the permission set
        let permission_key = DataKey::PermissionSet(id);
        e.storage().persistent().set(&permission_key, &name);
        e.storage().persistent().extend_ttl(&permission_key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);

        // Store the name hash to prevent duplicates
        e.storage().persistent().set(&key, &true);
        e.storage().persistent().extend_ttl(&key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);

        // Add to IDs list
        let mut ids = Self::get_permission_set_ids(e);
        ids.push_back(id);
        let ids_key = DataKey::PermissionSetIds;
        e.storage().persistent().set(&ids_key, &ids);
        e.storage().persistent().extend_ttl(&ids_key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);

        Ok(())
    }

    /// Remove a permission set by ID.
    ///
    /// This delists the set: its id→name record is dropped and the id leaves
    /// `PermissionSetIds`. It deliberately does **not** revoke anything — role
    /// membership is a token balance under a composite id, and no balance is
    /// touched here. Holders of a removed set's roles remain authorised, and
    /// consumer contracts resolving roles through `balance_of` will continue to
    /// see them. Revocation means burning the individual role tokens.
    ///
    /// The name hash is likewise retained, so a name stays reserved for the
    /// lifetime of the contract and can never be reused for a different id.
    /// Both behaviours match the EVM reference implementation
    /// (`PermissionSet.sol::_removePermissionSet`).
    pub fn remove_permission_set(e: &Env, id: u64) -> Result<(), PermissionSetError> {
        // Check if permission set exists
        if Self::get_permission_set(e, id).is_none() {
            return Err(PermissionSetError::NotExisting(id));
        }

        // Remove the permission set
        let permission_key = DataKey::PermissionSet(id);
        e.storage().persistent().remove(&permission_key);

        // Remove from IDs list
        let ids = Self::get_permission_set_ids(e);
        let mut new_ids = Vec::new(e);
        for existing_id in ids.iter() {
            if existing_id != id {
                new_ids.push_back(existing_id);
            }
        }
        let ids_key = DataKey::PermissionSetIds;
        e.storage().persistent().set(&ids_key, &new_ids);
        e.storage().persistent().extend_ttl(&ids_key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);

        Ok(())
    }

    /// Register a new permission set with auto-generated ID
    pub fn register_permission_set(e: &Env, name: String) -> Result<u64, PermissionSetError> {
        let id = Self::get_next_permission_set_id(e);
        
        // Add the permission set
        Self::add_permission_set(e, id, name)?;

        // Update next ID. Saturating rather than checked: exhausting u64 would
        // take 2^64 permission sets, and on saturation the counter sticks at
        // u64::MAX so the next registration fails cleanly as AlreadyExists.
        // Threading a new error variant through for that is disproportionate.
        let next_id_key = DataKey::NextPermissionSetId;
        e.storage().instance().set(&next_id_key, &id.saturating_add(1));

        Ok(id)
    }

    /// Hash a name to check for duplicates
    fn hash_name(e: &Env, name: &String) -> BytesN<32> {
        // Use SHA256 hash function
        BytesN::from_array(e, &e.crypto().sha256(&name.to_bytes()).to_array())
    }
}