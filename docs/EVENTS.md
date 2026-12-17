# Events

Every change emits an event. The first topic is the event's name; the fields
marked as topics follow in the order shown.

| Event | Topics | Data | Emitted by |
| --- | --- | --- | --- |
| `Init` | `"init"`, `new_admin: Address` | — | deployment |
| `AdminTransferProposed` | `"admin_proposed"`, `pending_admin: Address` | — | `propose_admin` |
| `AdminTransferCancelled` | `"admin_cancelled"`, `cancelled_admin: Address` | — | `cancel_admin_transfer` |
| `NewAdmin` | `"admin"`, `new_admin: Address` | — | `accept_admin` |
| `MinterSet` | `"minter"`, `minter: Address` | `enabled: bool` | `set_minter` |
| `BurnerSet` | `"burner"`, `burner: Address` | `enabled: bool` | `set_burner` |
| `Mint` | `"mint"`, `id: u64`, `to: Address` | `amount: i128` | `mint`, `batch_mint`, adding to the whitelist or blacklist |
| `Burn` | `"burn"`, `id: u64`, `from: Address` | `amount: u64` | `burn`, `batch_burn`, removing from the whitelist or blacklist |
| `PermissionSetCreated` | `"permission_set"`, `id: u64` | `name: String` | `create_permission_set` |
| `PermissionSetRemoved` | `"permission_set"`, `id: u64` | — | `remove_permission_set` |
| `UriSet` | `"uri"`, `id: u64` | `uri: String` | `set_uri` |
| `ContractRegistered` | `"registry"`, `permission_set_id: u64`, `contract_address: Address` | — | `register_erc7551_contract` |

For indexers:

- **Creating and removing a permission set use the same topic.** A name in the
  data means created, no data means removed.
- **The amount of `Mint` and `Burn` is always 1**, with different types: `i128` and
  `u64`. Batch calls emit one event per address.
- **Proposing a second administrator replaces the first** without an
  `AdminTransferCancelled` event.
- **Roles can be rebuilt from events.** Add up `Mint` and `Burn` per role id and
  address. This is also how to follow holders over time, since the order of
  `get_holders` can change.
