#![cfg_attr(not(test), no_std)]

use soroban_sdk::{contract, contractimpl, Address, Env, String, Vec};

use crate::storage_types::{bump_instance, DataKey, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT};

mod admin;
mod storage_types;
mod balance;
mod events;
mod permission_roles;
mod permission_sets;
mod registry;
mod holders;
mod errors;
mod test;

use crate::{admin::{clear_pending_administrator, is_burner, is_minter, read_administrator, read_pending_administrator, set_burner, set_minter, write_administrator, write_pending_administrator}, balance::{decrease_balance, increase_balance, read_balance}, permission_roles::{composite_role_id, TokenRole}, permission_sets::{PermissionSets, PermissionSetError}, errors::Error};

/// Role-based access control where every role is held as a non-transferable
/// token balance. A role is addressed by a composite id
/// (`permission_set_id * 1000 + role_value`) and membership is a non-zero
/// balance of that id, which is what consumer contracts read via `balance_of`.
#[contract]
pub struct Permission55;

#[contractimpl]
impl Permission55 {

    pub fn __constructor(e: Env, admin: Address) {
        // Defence in depth only: the host refuses any externally-originated
        // call to a `__`-prefixed function, so a constructor runs exactly once
        // at creation and this branch is unreachable. Retained as an explicit
        // statement of the invariant; pinned by
        // `test_constructor_cannot_be_reinvoked_to_seize_admin`.
        if read_administrator(&e).is_ok() {
            panic!("Contract already initialized");
        }

        write_administrator(&e, &admin);
        bump_instance(&e);
        events::Init{new_admin: admin.clone()}.publish(&e);
    }

    pub fn get_admin(e: Env) -> Result<Address, Error> {
        bump_instance(&e);
        read_administrator(&e)
    }

    /// Step 1 of an administrator transfer: nominate `new_admin`.
    ///
    /// The active administrator keeps every permission — this only records the
    /// nomination. Control moves in `accept_admin`, which the nominee must
    /// sign, so a mistyped or key-less address cannot strand the contract: an
    /// address nobody controls can never accept. Calling this again replaces
    /// an outstanding nomination.
    pub fn propose_admin(e: Env, new_admin: Address) -> Result<(), Error> {
        let admin = read_administrator(&e)?;
        admin.require_auth();
        bump_instance(&e);

        write_pending_administrator(&e, &new_admin);
        events::AdminTransferProposed{pending_admin: new_admin.clone()}.publish(&e);
        Ok(())
    }

    /// Step 2: the nominee accepts and control moves.
    ///
    /// Authorized by the *incoming* administrator, which is the point — the
    /// nominee proves they hold the key before they own the contract.
    pub fn accept_admin(e: Env, new_admin: Address) -> Result<(), Error> {
        new_admin.require_auth();
        bump_instance(&e);

        let pending = read_pending_administrator(&e).ok_or(Error::NoAdminTransferPending)?;
        if pending != new_admin {
            return Err(Error::NotPendingAdmin);
        }

        write_administrator(&e, &new_admin);
        clear_pending_administrator(&e);
        events::NewAdmin{new_admin: new_admin.clone()}.publish(&e);
        Ok(())
    }

    /// Withdraw an outstanding nomination. Administrator only.
    pub fn cancel_admin_transfer(e: Env) -> Result<(), Error> {
        let admin = read_administrator(&e)?;
        admin.require_auth();
        bump_instance(&e);

        let pending = read_pending_administrator(&e).ok_or(Error::NoAdminTransferPending)?;
        clear_pending_administrator(&e);
        events::AdminTransferCancelled{cancelled_admin: pending}.publish(&e);
        Ok(())
    }

    /// The proposed administrator, if a transfer is in flight.
    pub fn get_pending_admin(e: Env) -> Option<Address> {
        bump_instance(&e);
        read_pending_administrator(&e)
    }

    pub fn set_minter(e: Env, minter: Address, enabled: bool) -> Result<(), Error> {
        let admin = read_administrator(&e)?;
        admin.require_auth();
        bump_instance(&e);

        set_minter(&e, minter.clone(), enabled);
        events::MinterSet{minter: minter.clone(), enabled}.publish(&e);
        Ok(())
    }

    pub fn is_minter(e: Env, minter: Address) -> bool {
        bump_instance(&e);
        is_minter(&e, minter)
    }

    pub fn set_burner(e: Env, burner: Address, enabled: bool) -> Result<(), Error> {
        let admin = read_administrator(&e)?;
        admin.require_auth();
        bump_instance(&e);

        set_burner(&e, burner.clone(), enabled);
        events::BurnerSet{burner: burner.clone(), enabled}.publish(&e);
        Ok(())
    }

    pub fn is_burner(e: Env, burner: Address) -> bool {
        bump_instance(&e);
        is_burner(&e, burner)
    }

    pub fn spec_version(env: Env) -> String {
        bump_instance(&env);
        String::from_str(&env, "p55v1")
    }

    /// Internal mint function - no auth check
    /// Used by both mint() and batch_mint() after auth is verified
    ///
    /// The holder index is maintained by `increase_balance` itself, so every
    /// path that mints a token registers its holder without having to say so.
    fn mint_internal(e: &Env, to: &Address, id: u64) -> Result<u128, Error> {
        increase_balance(e, to.clone(), id, 1)?;

        events::Mint{id, to: to.clone(), amount: 1}.publish(e);
        Ok(read_balance(e, to.clone(), id))
    }

    /// Internal burn function - no auth check
    /// Used by both burn() and batch_burn() after auth is verified
    ///
    /// As with minting, `decrease_balance` owns the holder-index update.
    fn burn_internal(e: &Env, from: &Address, id: u64) -> Result<u128, Error> {
        decrease_balance(e, from.clone(), id, 1)?;

        let new_balance = read_balance(e, from.clone(), id);

        events::Burn{id, from: from.clone(), amount: 1}.publish(e);
        Ok(new_balance)
    }

    pub fn mint(e: Env, minter: Address, to: Address, id: u64) -> Result<u128, Error> {
        // Check that the minter address is authorized for the call
        minter.require_auth();
        bump_instance(&e);
        // Check if the minter address is actually a minter for this contract
        if !is_minter(&e, minter) {
            return Err(Error::NotMinter);
        }

        Self::mint_internal(&e, &to, id)
    }

    pub fn burn(e: Env, burner: Address, from: Address, id: u64) -> Result<u128, Error> {
        // Check that the burner address is authorized for the call
        burner.require_auth();
        bump_instance(&e);
        // Check if the burner address is actually a burner for this contract
        if !is_burner(&e, burner) {
            return Err(Error::NotBurner);
        }

        Self::burn_internal(&e, &from, id)
    }

    /// Read a role balance. This is the hot path for consumer contracts:
    /// a cross-contract role check lands here, and because it runs inside a
    /// real transaction its TTL extensions persist. Normal use of the system
    /// therefore keeps both the role token and the instance entry alive
    /// without any external upkeep — see `bump_instance`.
    pub fn balance_of(e: Env, owner: Address, id: u64) -> u128 {
        bump_instance(&e);
        crate::balance::read_balance(&e, owner, id)
    }

    pub fn balance_of_batch(e: Env, owner: Vec<Address>, ids: Vec<u64>) -> Vec<u128> {
        bump_instance(&e);
        crate::balance::read_balance_batch(&e, owner, ids)
    }

    pub fn total_supply(e: Env, id: u64) -> u128 {
        bump_instance(&e);
        crate::balance::read_supply(&e, id)
    }

    /// Get the count of unique holders for a specific token ID (role)
    pub fn get_holder_count(e: Env, id: u64) -> u32 {
        bump_instance(&e);
        crate::holders::get_holder_count(&e, id)
    }

    /// Get a paginated list of holders for a specific token ID (role)
    /// Returns addresses that currently hold at least 1 token of the specified ID
    pub fn get_holders(e: Env, id: u64, page: u32, page_size: u32) -> Vec<Address> {
        bump_instance(&e);
        crate::holders::get_holders(&e, id, page, page_size)
    }

    pub fn batch_mint(e: Env, minter: Address, to: Vec<Address>, id: u64) -> Result<Vec<u128>, Error> {
        // Auth check once at batch level
        minter.require_auth();
        bump_instance(&e);
        if !is_minter(&e, minter) {
            return Err(Error::NotMinter);
        }
        
        // Prevent DoS attacks by limiting batch size
        const MAX_BATCH_SIZE: u32 = 50;
        if to.len() as u32 > MAX_BATCH_SIZE {
            return Err(Error::InvalidAmount);
        }
        
        let mut results = Vec::new(&e);
        for recipient in to.iter() {
            // Call internal mint for each recipient (no auth check)
            let final_balance = Self::mint_internal(&e, &recipient, id)?;
            results.push_back(final_balance);
        }

        Ok(results)
    }

    pub fn batch_burn(e: Env, burner: Address, from: Vec<Address>, id: u64) -> Result<Vec<u128>, Error> {
        // Auth check once at batch level
        burner.require_auth();
        bump_instance(&e);
        if !is_burner(&e, burner) {
            return Err(Error::NotBurner);
        }
        
        // Prevent DoS attacks by limiting batch size
        const MAX_BATCH_SIZE: u32 = 50;
        if from.len() as u32 > MAX_BATCH_SIZE {
            return Err(Error::InvalidAmount);
        }
        
        let mut results = Vec::new(&e);
        for sender in from.iter() {
            // Call internal burn for each sender (no auth check)
            let final_balance = Self::burn_internal(&e, &sender, id)?;
            results.push_back(final_balance);
        }

        Ok(results)
    }

    pub fn create_permission_set(e: Env, name: String) -> Result<u64, Error> {
        let admin = read_administrator(&e)?;
        admin.require_auth();
        bump_instance(&e);

        let id = PermissionSets::register_permission_set(&e, name.clone()).map_err(|err| {
            match err {
                PermissionSetError::AlreadyExists(_) => Error::PermissionSetAlreadyExists,
                PermissionSetError::NameAlreadyExists(_) => Error::PermissionSetNameAlreadyExists,
                PermissionSetError::NotExisting(_) => Error::PermissionSetNotExisting,
            }
        })?;
        
        events::PermissionSetCreated{id, name: name.clone()}.publish(&e);
        Ok(id)
    }

    pub fn get_permission_set(e: Env, id: u64) -> Option<String> {
        bump_instance(&e);
        PermissionSets::get_permission_set(&e, id)
    }

    pub fn get_permission_set_ids(e: Env) -> Vec<u64> {
        bump_instance(&e);
        PermissionSets::get_permission_set_ids(&e)
    }

    /// Delist a permission set.
    ///
    /// **This does not revoke roles.** A role is held as a token balance under
    /// a composite id, and removing the set touches no balances — every holder
    /// of one of its roles stays authorised, and consumer contracts that
    /// resolve roles via `balance_of` will keep honouring them. To revoke,
    /// burn the individual role tokens. The set's name also stays permanently
    /// reserved. Both behaviours mirror the EVM reference implementation.
    pub fn remove_permission_set(e: Env, id: u64) -> Result<(), Error> {
        let admin = read_administrator(&e)?;
        admin.require_auth();
        bump_instance(&e);

        PermissionSets::remove_permission_set(&e, id).map_err(|err| {
            match err {
                PermissionSetError::AlreadyExists(_) => Error::PermissionSetAlreadyExists,
                PermissionSetError::NameAlreadyExists(_) => Error::PermissionSetNameAlreadyExists,
                PermissionSetError::NotExisting(_) => Error::PermissionSetNotExisting,
            }
        })?;
        
        events::PermissionSetRemoved{id}.publish(&e);
        Ok(())
    }

    pub fn uri(e: Env, id: u64) -> Option<String> {
        bump_instance(&e);
        let key = DataKey::Uri(id);
        if let Some(uri) = e.storage().persistent().get(&key) {
            e.storage().persistent().extend_ttl(&key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
            Some(uri)
        } else {
            None
        }
    }

    pub fn set_uri(e: Env, id: u64, uri: String) -> Result<(), Error> {
        let admin = read_administrator(&e)?;
        admin.require_auth();
        bump_instance(&e);

        let key = DataKey::Uri(id);
        e.storage().persistent().set(&key, &uri);
        e.storage().persistent().extend_ttl(&key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
        
        events::UriSet{id, uri: uri.clone()}.publish(&e);
        Ok(())
    }

    // Registry functions for ERC7551 contracts
    pub fn register_erc7551_contract(e: Env, caller: Address, permission_set_id: u64, contract_address: Address) -> Result<(), Error> {
        crate::registry::Registry::register_erc7551_contract(e, caller, permission_set_id, contract_address)
    }

    pub fn get_registry_count(e: Env, permission_set_id: u64) -> u32 {
        crate::registry::Registry::get_registry_count(e, permission_set_id)
    }

    pub fn get_registry(e: Env, permission_set_id: u64, page: u32, page_size: u32) -> Vec<Address> {
        crate::registry::Registry::get_registry(e, permission_set_id, page, page_size)
    }

    /// Add an address to the whitelist for a specific permission set
    /// Requires the caller to have WhitelistAdmin role for that permission set
    pub fn add_to_whitelist(e: Env, caller: Address, permission_set_id: u64, address: Address) -> Result<(), Error> {
        caller.require_auth();
        bump_instance(&e);

        // Check if caller has WhitelistAdmin role for this permission set
        let whitelist_admin_role_id = composite_role_id(permission_set_id, TokenRole::WhitelistAdmin);
        if read_balance(&e, caller.clone(), whitelist_admin_role_id) == 0 {
            return Err(Error::NotAuthorized);
        }

        let whitelisted_role_id = composite_role_id(permission_set_id, TokenRole::IsWhitelisted);

        // Check if address is already whitelisted
        if read_balance(&e, address.clone(), whitelisted_role_id) > 0 {
            return Err(Error::InvalidOperation); // Already whitelisted
        }

        // Mint through the shared helper so the holder index tracks the balance
        // and the `Mint` event is emitted. The index update itself lives in
        // `increase_balance`, so no path that mints can skip it.
        Self::mint_internal(&e, &address, whitelisted_role_id)?;

        Ok(())
    }

    /// Remove an address from the whitelist for a specific permission set
    /// Requires the caller to have WhitelistAdmin role for that permission set
    pub fn remove_from_whitelist(e: Env, caller: Address, permission_set_id: u64, address: Address) -> Result<(), Error> {
        caller.require_auth();
        bump_instance(&e);

        // Check if caller has WhitelistAdmin role for this permission set
        let whitelist_admin_role_id = composite_role_id(permission_set_id, TokenRole::WhitelistAdmin);
        if read_balance(&e, caller.clone(), whitelist_admin_role_id) == 0 {
            return Err(Error::NotAuthorized);
        }

        let whitelisted_role_id = composite_role_id(permission_set_id, TokenRole::IsWhitelisted);

        // Check if address is whitelisted (has the token)
        if read_balance(&e, address.clone(), whitelisted_role_id) == 0 {
            return Err(Error::InvalidOperation); // Not whitelisted
        }

        // Burn through the shared helper so the holder index is kept in sync.
        Self::burn_internal(&e, &address, whitelisted_role_id)?;

        Ok(())
    }

    /// Add an address to the blacklist for a specific permission set
    /// Requires the caller to have BlacklistAdmin role for that permission set
    pub fn add_to_blacklist(e: Env, caller: Address, permission_set_id: u64, address: Address) -> Result<(), Error> {
        caller.require_auth();
        bump_instance(&e);

        // Check if caller has BlacklistAdmin role for this permission set
        let blacklist_admin_role_id = composite_role_id(permission_set_id, TokenRole::BlacklistAdmin);
        if read_balance(&e, caller.clone(), blacklist_admin_role_id) == 0 {
            return Err(Error::NotAuthorized);
        }

        let blacklisted_role_id = composite_role_id(permission_set_id, TokenRole::IsBlacklisted);

        // Check if address is already blacklisted
        if read_balance(&e, address.clone(), blacklisted_role_id) > 0 {
            return Err(Error::InvalidOperation); // Already blacklisted
        }

        // Mint through the shared helper so the holder index tracks the balance.
        Self::mint_internal(&e, &address, blacklisted_role_id)?;

        Ok(())
    }

    /// Remove an address from the blacklist for a specific permission set
    /// Requires the caller to have BlacklistAdmin role for that permission set
    pub fn remove_from_blacklist(e: Env, caller: Address, permission_set_id: u64, address: Address) -> Result<(), Error> {
        caller.require_auth();
        bump_instance(&e);

        // Check if caller has BlacklistAdmin role for this permission set
        let blacklist_admin_role_id = composite_role_id(permission_set_id, TokenRole::BlacklistAdmin);
        if read_balance(&e, caller.clone(), blacklist_admin_role_id) == 0 {
            return Err(Error::NotAuthorized);
        }

        let blacklisted_role_id = composite_role_id(permission_set_id, TokenRole::IsBlacklisted);

        // Check if address is blacklisted (has the token)
        if read_balance(&e, address.clone(), blacklisted_role_id) == 0 {
            return Err(Error::InvalidOperation); // Not blacklisted
        }

        // Burn through the shared helper so the holder index is kept in sync.
        Self::burn_internal(&e, &address, blacklisted_role_id)?;

        Ok(())
    }

    /// Batch add addresses to the whitelist for a specific permission set
    /// Requires the caller to have WhitelistAdmin role for that permission set
    pub fn batch_add_to_whitelist(e: Env, caller: Address, permission_set_id: u64, addresses: Vec<Address>) -> Result<(), Error> {
        caller.require_auth();
        bump_instance(&e);

        // Check if caller has WhitelistAdmin role for this permission set
        let whitelist_admin_role_id = composite_role_id(permission_set_id, TokenRole::WhitelistAdmin);
        if read_balance(&e, caller.clone(), whitelist_admin_role_id) == 0 {
            return Err(Error::NotAuthorized);
        }

        // Prevent DoS attacks by limiting batch size
        const MAX_BATCH_SIZE: u32 = 50;
        if addresses.len() as u32 > MAX_BATCH_SIZE {
            return Err(Error::InvalidAmount);
        }

        let whitelisted_role_id = composite_role_id(permission_set_id, TokenRole::IsWhitelisted);

        for address in addresses.iter() {
            let address = address.clone();

            // Skip if address is already whitelisted (idempotent operation)
            if read_balance(&e, address.clone(), whitelisted_role_id) > 0 {
                continue;
            }

            // Mint through the shared helper so the holder index tracks the balance.
            Self::mint_internal(&e, &address, whitelisted_role_id)?;
        }

        Ok(())
    }

    /// Batch remove addresses from the whitelist for a specific permission set
    /// Requires the caller to have WhitelistAdmin role for that permission set
    pub fn batch_remove_from_whitelist(e: Env, caller: Address, permission_set_id: u64, addresses: Vec<Address>) -> Result<(), Error> {
        caller.require_auth();
        bump_instance(&e);

        // Check if caller has WhitelistAdmin role for this permission set
        let whitelist_admin_role_id = composite_role_id(permission_set_id, TokenRole::WhitelistAdmin);
        if read_balance(&e, caller.clone(), whitelist_admin_role_id) == 0 {
            return Err(Error::NotAuthorized);
        }

        // Prevent DoS attacks by limiting batch size
        const MAX_BATCH_SIZE: u32 = 50;
        if addresses.len() as u32 > MAX_BATCH_SIZE {
            return Err(Error::InvalidAmount);
        }

        let whitelisted_role_id = composite_role_id(permission_set_id, TokenRole::IsWhitelisted);

        for address in addresses.iter() {
            let address = address.clone();

            // Skip if address is not whitelisted (idempotent operation)
            if read_balance(&e, address.clone(), whitelisted_role_id) == 0 {
                continue;
            }

            // Burn through the shared helper so the holder index is kept in sync.
            Self::burn_internal(&e, &address, whitelisted_role_id)?;
        }

        Ok(())
    }

    /// Batch add addresses to the blacklist for a specific permission set
    /// Requires the caller to have BlacklistAdmin role for that permission set
    pub fn batch_add_to_blacklist(e: Env, caller: Address, permission_set_id: u64, addresses: Vec<Address>) -> Result<(), Error> {
        caller.require_auth();
        bump_instance(&e);

        // Check if caller has BlacklistAdmin role for this permission set
        let blacklist_admin_role_id = composite_role_id(permission_set_id, TokenRole::BlacklistAdmin);
        if read_balance(&e, caller.clone(), blacklist_admin_role_id) == 0 {
            return Err(Error::NotAuthorized);
        }

        // Prevent DoS attacks by limiting batch size
        const MAX_BATCH_SIZE: u32 = 50;
        if addresses.len() as u32 > MAX_BATCH_SIZE {
            return Err(Error::InvalidAmount);
        }

        let blacklisted_role_id = composite_role_id(permission_set_id, TokenRole::IsBlacklisted);

        for address in addresses.iter() {
            let address = address.clone();

            // Skip if address is already blacklisted (idempotent operation)
            if read_balance(&e, address.clone(), blacklisted_role_id) > 0 {
                continue;
            }

            // Mint through the shared helper so the holder index tracks the balance.
            Self::mint_internal(&e, &address, blacklisted_role_id)?;
        }

        Ok(())
    }

    /// Batch remove addresses from the blacklist for a specific permission set
    /// Requires the caller to have BlacklistAdmin role for that permission set
    pub fn batch_remove_from_blacklist(e: Env, caller: Address, permission_set_id: u64, addresses: Vec<Address>) -> Result<(), Error> {
        caller.require_auth();
        bump_instance(&e);

        // Check if caller has BlacklistAdmin role for this permission set
        let blacklist_admin_role_id = composite_role_id(permission_set_id, TokenRole::BlacklistAdmin);
        if read_balance(&e, caller.clone(), blacklist_admin_role_id) == 0 {
            return Err(Error::NotAuthorized);
        }

        // Prevent DoS attacks by limiting batch size
        const MAX_BATCH_SIZE: u32 = 50;
        if addresses.len() as u32 > MAX_BATCH_SIZE {
            return Err(Error::InvalidAmount);
        }

        let blacklisted_role_id = composite_role_id(permission_set_id, TokenRole::IsBlacklisted);

        for address in addresses.iter() {
            let address = address.clone();

            // Skip if address is not blacklisted (idempotent operation)
            if read_balance(&e, address.clone(), blacklisted_role_id) == 0 {
                continue;
            }

            // Burn through the shared helper so the holder index is kept in sync.
            Self::burn_internal(&e, &address, blacklisted_role_id)?;
        }

        Ok(())
    }
}
