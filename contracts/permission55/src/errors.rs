use soroban_sdk::{contracterror};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    // Authorization errors
    NotAuthorized = 1,
    NotMinter = 2,
    NotBurner = 3,
    NotAdmin = 4,
    
    // Balance errors
    InsufficientBalance = 10,
    InvalidAmount = 11,
    
    // Permission set errors
    PermissionSetAlreadyExists = 20,
    PermissionSetNameAlreadyExists = 21,
    PermissionSetNotExisting = 22,
    
    // Registry errors
    ContractAlreadyRegistered = 30,
    DeployerRoleRequired = 31,
    
    // General errors
    AlreadyInitialized = 40,
    NotInitialized = 41,
    InvalidOperation = 42,

    // Capacity limits. The holder index and the registry are paged across
    // ledger entries, so these are sanity ceilings rather than structural
    // limits: pathological growth fails as a typed error instead of becoming
    // unenumerable. See storage_types::MAX_HOLDERS_PER_ROLE.
    HolderLimitReached = 50,
    RegistryLimitReached = 51,

    /// Arithmetic that would exceed the width of its type. Unreachable with
    /// realistic inputs; present so the contract returns a typed error instead
    /// of aborting if it ever were reached.
    Overflow = 52,

    /// `accept_admin` / `cancel_admin_transfer` with no transfer pending.
    NoAdminTransferPending = 60,
    /// `accept_admin` called by an address that is not the pending admin.
    NotPendingAdmin = 61,
}
