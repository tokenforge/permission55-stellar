use soroban_sdk::{contracttype};

/// Token roles for permission management
#[derive(Clone, Debug, PartialEq, Eq)]
#[contracttype]
pub enum TokenRole {
    /// This role represents an administrator with full control over the contract
    Admin = 1,
    /// This role represents a deployer with certain permissions within the contract
    Deployer = 2,
    /// This role represents an administrator with the ability to add or remove addresses from a whitelist
    WhitelistAdmin = 3,
    /// This role represents an administrator with the ability to add or remove addresses from a blacklist
    BlacklistAdmin = 4,
    /// This role represents an address with the ability to mint new tokens
    Minter = 5,
    /// This role represents an address with the ability to transfer tokens
    Transferer = 6,
    /// This role represents an operator with certain permissions within the contract
    Operator = 7,
    /// This role represents an address that is whitelisted
    IsWhitelisted = 8,
    /// This role represents an address that is blacklisted
    IsBlacklisted = 9,
}

/// Stride between permission sets in the composite-role-id space. A composite
/// id is `permission_set_id * ROLE_ID_STRIDE + role_value`, which reserves
/// values 1..=9 of each set for the roles in [`TokenRole`] and leaves 10..=999
/// free for consumer contracts to define their own roles without colliding.
pub const ROLE_ID_STRIDE: u64 = 1000;

/// Build the composite token id that represents `role` within `permission_set_id`.
///
/// # Deliberate divergence from the EVM reference
///
/// `Permissions55.sol` resolves a role at two tiers: it accepts either the
/// bare role id (a *global* role spanning every permission set) or the per-set
/// composite id — see `isAdmin` and the `checkMintingPermissions` branches,
/// each of which tests `balanceOf(account, ROLE)` before
/// `balanceOf(account, ROLE + 1000 * permissionSetId)`.
///
/// This implementation supports **only the per-set tier**. There is no global
/// role: authority never spans permission sets, so a `WhitelistAdmin` for one
/// set cannot act on another. The narrower gate is the safer of the two
/// behaviours, which is why the divergence is kept rather than reconciled.
/// The practical consequence is that a holder of a bare role id (1..=9 with no
/// set offset) is authorised on EVM and rejected here.
///
/// `permission_set_id` reaches this from caller-supplied arguments on the
/// whitelist, blacklist and registry entry points, and the composite id is
/// computed before the caller's role is checked. Saturating arithmetic keeps an
/// out-of-range set id from aborting the call: it maps to an id nobody holds a
/// balance under, so the caller gets `NotAuthorized` instead of a panic.
pub fn composite_role_id(permission_set_id: u64, role: TokenRole) -> u64 {
    permission_set_id
        .saturating_mul(ROLE_ID_STRIDE)
        .saturating_add(role.to_u8() as u64)
}

impl TokenRole {
    /// Convert to u8 for storage and comparisons
    pub fn to_u8(&self) -> u8 {
        match self {
            TokenRole::Admin => 1,
            TokenRole::Deployer => 2,
            TokenRole::WhitelistAdmin => 3,
            TokenRole::BlacklistAdmin => 4,
            TokenRole::Minter => 5,
            TokenRole::Transferer => 6,
            TokenRole::Operator => 7,
            TokenRole::IsWhitelisted => 8,
            TokenRole::IsBlacklisted => 9,
        }
    }

    /// Convert from u8 to TokenRole
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(TokenRole::Admin),
            2 => Some(TokenRole::Deployer),
            3 => Some(TokenRole::WhitelistAdmin),
            4 => Some(TokenRole::BlacklistAdmin),
            5 => Some(TokenRole::Minter),
            6 => Some(TokenRole::Transferer),
            7 => Some(TokenRole::Operator),
            8 => Some(TokenRole::IsWhitelisted),
            9 => Some(TokenRole::IsBlacklisted),
            _ => None,
        }
    }
}