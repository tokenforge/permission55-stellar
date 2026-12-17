//! Paged ERC-7551 contract registry.
//!
//! Mirrors the layout of the holder index, but the registry is append-only —
//! there is no unregister entry point — so it needs no swap-remove and every
//! mutation is a plain append. `RegistryPos` exists purely to make the
//! already-registered check O(1) instead of a scan of the whole registry.
//!
//! Like the holder index this serves enumeration only; no authorisation path
//! reads it.

use crate::errors::Error;
use crate::events;
use crate::permission_roles::{composite_role_id, TokenRole};
use crate::storage_types::{
    bump_instance, DataKey, PAGE_SIZE, MAX_PAGE_SIZE, MAX_REGISTRY_ENTRIES,
    PERSISTENT_BUMP_AMOUNT, PERSISTENT_LIFETIME_THRESHOLD,
};
use soroban_sdk::{Address, Env, Vec};

pub struct Registry;

fn extend(e: &Env, key: &DataKey) {
    e.storage()
        .persistent()
        .extend_ttl(key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
}

/// Extend a key's TTL only if it exists. See the holder index for why keys
/// derived from another entry's contents must be checked before extending.
fn extend_if_present(e: &Env, key: &DataKey) {
    if e.storage().persistent().has(key) {
        extend(e, key);
    }
}

/// Internal count read. Separate from the `get_registry_count` entry point so
/// internal callers do not re-bump the instance entry that their own entry
/// point already bumped.
fn read_count(e: &Env, permission_set_id: u64) -> u32 {
    let key = DataKey::RegistryCount(permission_set_id);
    match e.storage().persistent().get(&key) {
        Some(count) => {
            extend(e, &key);
            count
        }
        None => 0,
    }
}

fn read_page(e: &Env, permission_set_id: u64, page: u32) -> Vec<Address> {
    let key = DataKey::RegistryPage(permission_set_id, page);
    match e.storage().persistent().get::<DataKey, Vec<Address>>(&key) {
        Some(entries) => {
            extend(e, &key);
            entries
        }
        None => Vec::new(e),
    }
}

impl Registry {
    /// Register an ERC7551 contract in the registry for a specific permission set
    /// Requires the caller to have Deployer role for the permission set
    pub fn register_erc7551_contract(e: Env, caller: Address, permission_set_id: u64, contract_address: Address) -> Result<(), Error> {
        caller.require_auth();
        bump_instance(&e);

        // Check if caller has Deployer role for this permission set
        let deployer_role_id = composite_role_id(permission_set_id, TokenRole::Deployer);
        let caller_balance = Self::balance_of(e.clone(), caller.clone(), deployer_role_id);
        if caller_balance == 0 {
            return Err(Error::DeployerRoleRequired);
        }

        // O(1) duplicate check via the position key.
        let pos_key = DataKey::RegistryPos(permission_set_id, contract_address.clone());
        if e.storage().persistent().has(&pos_key) {
            return Err(Error::ContractAlreadyRegistered);
        }

        let count = read_count(&e, permission_set_id);
        if count >= MAX_REGISTRY_ENTRIES {
            return Err(Error::RegistryLimitReached);
        }

        // Append to the final page.
        let page = count / PAGE_SIZE;
        let mut entries = read_page(&e, permission_set_id, page);
        entries.push_back(contract_address.clone());
        let page_key = DataKey::RegistryPage(permission_set_id, page);
        e.storage().persistent().set(&page_key, &entries);
        extend(&e, &page_key);

        e.storage().persistent().set(&pos_key, &count);
        extend(&e, &pos_key);

        let count_key = DataKey::RegistryCount(permission_set_id);
        e.storage()
            .persistent()
            .set(&count_key, &count.checked_add(1).ok_or(Error::Overflow)?);
        extend(&e, &count_key);

        // Emit event for contract registration
        events::ContractRegistered{
            permission_set_id,
            contract_address: contract_address.clone()
        }.publish(&e);

        Ok(())
    }

    /// Get the count of registered ERC7551 contracts for a permission set
    pub fn get_registry_count(e: Env, permission_set_id: u64) -> u32 {
        bump_instance(&e);
        read_count(&e, permission_set_id)
    }

    /// Get a paginated list of registered ERC7551 contracts for a permission set
    ///
    /// `page_size` is clamped to `MAX_PAGE_SIZE`, so the returned page may be
    /// shorter than requested — as the final page always is.
    pub fn get_registry(e: Env, permission_set_id: u64, page: u32, page_size: u32) -> Vec<Address> {
        bump_instance(&e);

        let mut result = Vec::new(&e);

        let requested = page_size.min(MAX_PAGE_SIZE);
        if requested == 0 {
            return result;
        }

        let count = read_count(&e, permission_set_id);
        let start = page.saturating_mul(requested);
        if start >= count {
            return result;
        }
        let end = start.saturating_add(requested).min(count);

        // `requested <= PAGE_SIZE`, so this spans at most two stored pages.
        let mut cursor = start;
        while cursor < end {
            let entries = read_page(&e, permission_set_id, cursor / PAGE_SIZE);
            let before = cursor;

            let mut slot = cursor % PAGE_SIZE;
            while slot < entries.len() && cursor < end {
                if let Some(addr) = entries.get(slot) {
                    // Enumeration doubles as the maintenance path, as in the
                    // holder index: refresh each returned entry's position.
                    extend_if_present(&e, &DataKey::RegistryPos(permission_set_id, addr.clone()));
                    result.push_back(addr);
                }
                // Saturating for the same reason as the holder index: the
                // release profile aborts on overflow, and the no-progress
                // guard below turns a saturated counter into a clean exit.
                slot = slot.saturating_add(1);
                cursor = cursor.saturating_add(1);
            }

            // A page shorter than the count implies the structure is
            // inconsistent. Stop rather than spinning on the same page.
            if cursor == before {
                break;
            }
        }

        result
    }

    /// Helper function to check balance (needed for role verification)
    fn balance_of(e: Env, account: Address, token_id: u64) -> u128 {
        crate::balance::read_balance(&e, account, token_id)
    }
}
