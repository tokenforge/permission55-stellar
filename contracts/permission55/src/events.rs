use soroban_sdk::{contractevent, Address, String};

#[contractevent(topics = ["burn"], data_format = "single-value")]
pub struct Burn {
    #[topic]
    pub id: u64,
    #[topic]
    pub from: Address,
    pub amount: u64,
}

#[contractevent(topics = ["mint"], data_format = "single-value")]
pub struct Mint {
    #[topic]
    pub id: u64,
    #[topic]
    pub to: Address,
    pub amount: i128,
}

/// Emitted only once the proposed administrator has accepted, so an observer
/// seeing this knows control actually moved.
#[contractevent(topics = ["admin"], data_format = "single-value")]
pub struct NewAdmin {
    #[topic]
    pub new_admin: Address,
}

/// A transfer is in flight. The active administrator has not changed and keeps
/// every permission until the proposed administrator accepts.
#[contractevent(topics = ["admin_proposed"], data_format = "single-value")]
pub struct AdminTransferProposed {
    #[topic]
    pub pending_admin: Address,
}

/// The active administrator withdrew a pending transfer.
#[contractevent(topics = ["admin_cancelled"], data_format = "single-value")]
pub struct AdminTransferCancelled {
    #[topic]
    pub cancelled_admin: Address,
}

#[contractevent(topics = ["init"], data_format = "single-value")]
pub struct Init {
    #[topic]
    pub new_admin: Address,
}

#[contractevent(topics = ["minter"], data_format = "single-value")]
pub struct MinterSet {
    #[topic]
    pub minter: Address,
    pub enabled: bool,
}

#[contractevent(topics = ["burner"], data_format = "single-value")]
pub struct BurnerSet {
    #[topic]
    pub burner: Address,
    pub enabled: bool,
}

#[contractevent(topics = ["permission_set"], data_format = "single-value")]
pub struct PermissionSetCreated {
    #[topic]
    pub id: u64,
    pub name: String,
}

#[contractevent(topics = ["permission_set"], data_format = "single-value")]
pub struct PermissionSetRemoved {
    #[topic]
    pub id: u64,
}

#[contractevent(topics = ["uri"], data_format = "single-value")]
pub struct UriSet {
    #[topic]
    pub id: u64,
    pub uri: String,
}

#[contractevent(topics = ["registry"], data_format = "single-value")]
pub struct ContractRegistered {
    #[topic]
    pub permission_set_id: u64,
    #[topic]
    pub contract_address: Address,
}
