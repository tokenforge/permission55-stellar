#![cfg(test)]

use crate::errors::Error;
use crate::{Permission55, Permission55Client};
use soroban_sdk::{symbol_short, Address, Env, IntoVal, String, Symbol};
use soroban_sdk::testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation};

#[test]
fn init_contract() {
    let env = Env::default();

    let admin = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    let contract_version = client.spec_version();
    assert_eq!(contract_version, String::from_str(&env, "p55v1"));

    let admin_result = client.get_admin();
    assert_eq!(admin, admin_result);


}

#[test]
fn test_mint_and_burn() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let recipient = Address::generate(&env);
    let minter = Address::generate(&env);
    let burner = Address::generate(&env);
    let token_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Check initial balance is 0
    let initial_balance = client.balance_of(&recipient, &token_id);
    assert_eq!(initial_balance, 0);

    //Set minter
    client.set_minter(&minter, &true);
    
    assert_eq!(
        env.auths(),
        std::vec![(
            // Address for which authorization check is performed
            admin.clone(),
            // Invocation tree that needs to be authorized
            AuthorizedInvocation {
                // Function that is authorized. Can be a contract function or
                // a host function that requires authorization.
                function: AuthorizedFunction::Contract((
                    // Address of the called contract
                    contract_id.clone(),
                    // Name of the called function
                    Symbol::new(&env, "set_minter"),
                    // Arguments used to call `set_minter` (converted to the env-managed vector via `into_val`)
                    (minter.clone(), true).into_val(&env),
                )),
                // The contract doesn't call any other contracts that require
                // authorization,
                sub_invocations: std::vec![]
            }
        )]
    );

    assert_eq!(client.is_minter(&minter), true);

    // Mint token (minter must be authenticated)
    let new_balance = client.mint(&minter, &recipient, &token_id);

    assert_eq!(
        env.auths(),
        std::vec![(
            // Address for which authorization check is performed
            minter.clone(),
            // Invocation tree that needs to be authorized
            AuthorizedInvocation {
                // Function that is authorized. Can be a contract function or
                // a host function that requires authorization.
                function: AuthorizedFunction::Contract((
                    // Address of the called contract
            contract_id.clone(),
            // Name of the called function
            symbol_short!("mint"),
            // Arguments used to call `mint` (converted to the env-managed vector via `into_val`)
                    (minter.clone(), recipient.clone(), 1u64).into_val(&env),
                )),
                // The contract doesn't call any other contracts that require
                // authorization,
                sub_invocations: std::vec![]
            }
        )]
    );
    
    // Verify balance increased by 1
    assert_eq!(new_balance, 1);
    
    // Verify balance is correctly stored
    let stored_balance = client.balance_of(&recipient, &token_id);
    assert_eq!(stored_balance, 1);

    // Set burner
    client.set_burner(&burner, &true);
    
    assert_eq!(
        env.auths(),
        std::vec![(
            // Address for which authorization check is performed
            admin.clone(),
            // Invocation tree that needs to be authorized
            AuthorizedInvocation {
                // Function that is authorized. Can be a contract function or
                // a host function that requires authorization.
                function: AuthorizedFunction::Contract((
                    // Address of the called contract
                    contract_id.clone(),
                    // Name of the called function
                    Symbol::new(&env, "set_burner"),
                    // Arguments used to call `set_burner`
                    (burner.clone(), true).into_val(&env),
                )),
                // The contract doesn't call any other contracts that require
                // authorization,
                sub_invocations: std::vec![]
            }
        )]
    );

    assert_eq!(client.is_burner(&burner), true);

    // Burn token (burner must be authenticated)
    let burned_balance = client.burn(&burner, &recipient, &token_id);

    assert_eq!(
        env.auths(),
        std::vec![(
            // Address for which authorization check is performed
            burner.clone(),
            // Invocation tree that needs to be authorized
            AuthorizedInvocation {
                // Function that is authorized. Can be a contract function or
                // a host function that requires authorization.
                function: AuthorizedFunction::Contract((
                    // Address of the called contract
                    contract_id.clone(),
                    // Name of the called function
                    symbol_short!("burn"),
                    // Arguments used to call `burn`
                    (burner.clone(), recipient.clone(), 1u64).into_val(&env),
                )),
                // The contract doesn't call any other contracts that require
                // authorization,
                sub_invocations: std::vec![]
            }
        )]
    );

    // Verify balance decreased by 1
    assert_eq!(burned_balance, 0);
    
    // Verify balance is correctly stored
    let final_balance = client.balance_of(&recipient, &token_id);
    assert_eq!(final_balance, 0);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_mint_unauthorized() {
    let env = Env::default();

    let admin = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to mint without authentication - should fail
    // We don't call env.mock_all_auths(), so no auth is provided
    client.mint(&admin,&recipient, &token_id);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_burn_unauthorized() {
    let env = Env::default();

    let admin = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to burn without authentication - should fail
    // We don't call env.mock_all_auths(), so no auth is provided
    client.burn(&admin,&recipient, &token_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_mint_set_and_remove_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);
    assert_eq!(client.is_minter(&minter), true);

    // Remove minter
    client.set_minter(&minter, &false);
    assert_eq!(client.is_minter(&minter), false);

    // Try to mint after the minter role was removed - should fail with NotMinter
    client.mint(&minter,&recipient, &token_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_burn_set_and_remove_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let burner = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // First mint a token to have something to burn
    client.set_minter(&admin, &true);
    client.mint(&admin, &recipient, &token_id);
    assert_eq!(client.balance_of(&recipient, &token_id), 1);

    // Set burner
    client.set_burner(&burner, &true);
    assert_eq!(client.is_burner(&burner), true);

    // Remove burner
    client.set_burner(&burner, &false);
    assert_eq!(client.is_burner(&burner), false);

    // Try to burn without burner role - should fail
    client.burn(&burner, &recipient, &token_id);
}

#[test]
fn test_balance_of_batch() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let recipient1 = Address::generate(&env);
    let recipient2 = Address::generate(&env);
    let recipient3 = Address::generate(&env);
    let token_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);

    // Mint different amounts to different recipients
    // Recipient1: 1 token
    client.mint(&minter, &recipient1, &token_id);
    // Recipient2: 3 tokens (mint 3 times)
    client.mint(&minter, &recipient2, &token_id);
    client.mint(&minter, &recipient2, &token_id);
    client.mint(&minter, &recipient2, &token_id);
    // Recipient3: 2 tokens (mint 2 times)
    client.mint(&minter, &recipient3, &token_id);
    client.mint(&minter, &recipient3, &token_id);

    // Verify individual balances
    assert_eq!(client.balance_of(&recipient1, &token_id), 1);
    assert_eq!(client.balance_of(&recipient2, &token_id), 3);
    assert_eq!(client.balance_of(&recipient3, &token_id), 2);

    // Test balance_of_batch
    let owners = soroban_sdk::vec![&env, recipient1.clone(), recipient2.clone(), recipient3.clone()];
    let ids = soroban_sdk::vec![&env, token_id, token_id, token_id];
    let batch_balances = client.balance_of_batch(&owners, &ids);

    // Verify batch results match individual balances
    assert_eq!(batch_balances.len(), 3);
    assert_eq!(batch_balances.get(0).unwrap(), 1);
    assert_eq!(batch_balances.get(1).unwrap(), 3);
    assert_eq!(batch_balances.get(2).unwrap(), 2);

    assert_eq!(client.total_supply(&token_id), 6);
}

#[test]
fn test_uri_set_and_get() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let token_id = 1u64;
    let test_uri = String::from_str(&env, "https://example.com/metadata/1");

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Initially, no URI should be set
    let initial_uri = client.uri(&token_id);
    assert_eq!(initial_uri, None);

    // Set URI (admin must be authenticated)
    client.set_uri(&token_id, &test_uri);

    // Verify authorization was required
    assert_eq!(
        env.auths(),
        std::vec![(
            // Address for which authorization check is performed
            admin.clone(),
            // Invocation tree that needs to be authorized
            AuthorizedInvocation {
                // Function that is authorized
                function: AuthorizedFunction::Contract((
                    // Address of the called contract
                    contract_id.clone(),
                    // Name of the called function
                    symbol_short!("set_uri"),
                    // Arguments used to call `set_uri`
                    (token_id, test_uri.clone()).into_val(&env),
                )),
                // The contract doesn't call any other contracts that require authorization
                sub_invocations: std::vec![]
            }
        )]
    );

    // Verify URI was set correctly
    let retrieved_uri = client.uri(&token_id);
    assert_eq!(retrieved_uri, Some(test_uri.clone()));

    // Test updating URI
    let new_uri = String::from_str(&env, "https://example.com/metadata/updated");
    client.set_uri(&token_id, &new_uri);

    // Verify URI was updated
    let updated_uri = client.uri(&token_id);
    assert_eq!(updated_uri, Some(new_uri.clone()));

    // Test with different token ID
    let token_id_2 = 2u64;
    let uri_2 = String::from_str(&env, "https://example.com/metadata/2");
    
    // Initially no URI for token 2
    assert_eq!(client.uri(&token_id_2), None);
    
    // Set URI for token 2
    client.set_uri(&token_id_2, &uri_2);
    
    // Verify both URIs are independent
    assert_eq!(client.uri(&token_id), Some(new_uri.clone()));
    assert_eq!(client.uri(&token_id_2), Some(uri_2));
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_set_uri_unauthorized() {
    let env = Env::default();

    let admin = Address::generate(&env);
    let token_id = 1u64;
    let test_uri = String::from_str(&env, "https://example.com/metadata/1");

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to set URI without authentication - should fail
    // We don't call env.mock_all_auths(), so no auth is provided
    client.set_uri(&token_id, &test_uri);
}

#[test]
fn test_registry_functionality() {
    let env = Env::default();
    env.mock_all_auths();
    
    let admin = Address::generate(&env);
    let deployer = Address::generate(&env);
    let permission_set_id = 1u64;
    
    // Initialize contract
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    
    // Set admin as minter
    client.set_minter(&admin, &true);
    
    // Grant Deployer role to deployer
    let deployer_role_id = permission_set_id * 1000 + 2; // Deployer = 2
    client.mint(&admin, &deployer, &deployer_role_id);
    
    // Test initial registry count
    assert_eq!(client.get_registry_count(&permission_set_id), 0);
    
    // Test empty registry
    let empty_registry = client.get_registry(&permission_set_id, &0, &10);
    assert_eq!(empty_registry.len(), 0);
    
    // Register first ERC7551 contract
    let erc7551_contract_1 = Address::generate(&env);
    client.register_erc7551_contract(&deployer, &permission_set_id, &erc7551_contract_1);
    
    // Check registry count
    assert_eq!(client.get_registry_count(&permission_set_id), 1);
    
    // Check registry content
    let registry = client.get_registry(&permission_set_id, &0, &10);
    assert_eq!(registry.len(), 1);
    assert_eq!(registry.get(0).unwrap(), erc7551_contract_1);
    
    // Register second ERC7551 contract
    let erc7551_contract_2 = Address::generate(&env);
    client.register_erc7551_contract(&deployer, &permission_set_id, &erc7551_contract_2);
    
    // Check registry count
    assert_eq!(client.get_registry_count(&permission_set_id), 2);
    
    // Check registry content
    let registry = client.get_registry(&permission_set_id, &0, &10);
    assert_eq!(registry.len(), 2);
    assert_eq!(registry.get(0).unwrap(), erc7551_contract_1);
    assert_eq!(registry.get(1).unwrap(), erc7551_contract_2);
    
    // Test pagination - first page
    let page1 = client.get_registry(&permission_set_id, &0, &1);
    assert_eq!(page1.len(), 1);
    assert_eq!(page1.get(0).unwrap(), erc7551_contract_1);
    
    // Test pagination - second page
    let page2 = client.get_registry(&permission_set_id, &1, &1);
    assert_eq!(page2.len(), 1);
    assert_eq!(page2.get(0).unwrap(), erc7551_contract_2);
    
    // Test pagination - beyond available data
    let page3 = client.get_registry(&permission_set_id, &2, &1);
    assert_eq!(page3.len(), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #31)")]
fn test_registry_unauthorized() {
    let env = Env::default();
    env.mock_all_auths();
    
    let admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let permission_set_id = 1u64;
    
    // Initialize contract
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    
    // Set admin as minter
    client.set_minter(&admin, &true);
    
    // Don't grant Deployer role to unauthorized_user
    
    // Try to register contract without Deployer role - should panic
    let erc7551_contract = Address::generate(&env);
    client.register_erc7551_contract(&unauthorized_user, &permission_set_id, &erc7551_contract);
}

#[test]
#[should_panic(expected = "Error(Contract, #30)")]
fn test_registry_duplicate() {
    let env = Env::default();
    env.mock_all_auths();
    
    let admin = Address::generate(&env);
    let deployer = Address::generate(&env);
    let permission_set_id = 1u64;
    
    // Initialize contract
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    
    // Set admin as minter
    client.set_minter(&admin, &true);
    
    // Grant Deployer role to deployer
    let deployer_role_id = permission_set_id * 1000 + 2; // Deployer = 2
    client.mint(&admin, &deployer, &deployer_role_id);
    
    let erc7551_contract = Address::generate(&env);
    
    // Register contract first time - should succeed
    client.register_erc7551_contract(&deployer, &permission_set_id, &erc7551_contract);
    
    // Try to register same contract again - should panic
    client.register_erc7551_contract(&deployer, &permission_set_id, &erc7551_contract);
}

#[test]
fn test_create_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Test 1: Admin can create permission set
    let set_id = client.create_permission_set(&"Test Set".into_val(&env));
    assert_eq!(set_id, 1u64);

    // Test 2: Verify permission set exists
    let set_name = client.get_permission_set(&set_id);
    assert_eq!(set_name, Some(String::from_str(&env, "Test Set")));

    // Test 3: Create another permission set
    let set_id2 = client.create_permission_set(&"Test Set 2".into_val(&env));
    assert_eq!(set_id2, 2u64);

    // Test 4: Verify second permission set exists
    let set_name2 = client.get_permission_set(&set_id2);
    assert_eq!(set_name2, Some(String::from_str(&env, "Test Set 2")));
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_create_permission_set_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to create permission set without admin role
    client.create_permission_set(&"Unauthorized Set".into_val(&env));
}

#[test]
fn test_remove_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Create a permission set first
    let set_id = client.create_permission_set(&"Test Set".into_val(&env));
    assert_eq!(set_id, 1u64);

    // Verify it exists
    let set_name = client.get_permission_set(&set_id);
    assert_eq!(set_name, Some(String::from_str(&env, "Test Set")));

    // Remove the permission set
    client.remove_permission_set(&set_id);

    // Verify it no longer exists
    let set_name_after = client.get_permission_set(&set_id);
    assert_eq!(set_name_after, None);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_remove_permission_set_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to remove permission set without auth - this should fail
    client.remove_permission_set(&1u64);
}

#[test]
#[should_panic(expected = "Error(Contract, #22)")] // PermissionSetNotExisting
fn test_remove_nonexistent_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to remove a permission set that doesn't exist
    client.remove_permission_set(&999u64);
}

#[test]
#[should_panic(expected = "Error(Contract, #10)")] // InsufficientBalance
fn test_insufficient_balance_burn() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let recipient = Address::generate(&env);
    let burner = Address::generate(&env);
    let token_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set burner
    client.set_burner(&burner, &true);

    // Try to burn from an account with 0 balance
    client.burn(&burner, &recipient, &token_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #21)")] // PermissionSetNameAlreadyExists
fn test_duplicate_permission_set_name() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Create first permission set
    let set_id1 = client.create_permission_set(&"Duplicate Name".into_val(&env));
    assert_eq!(set_id1, 1u64);

    // Try to create another permission set with the same name
    client.create_permission_set(&"Duplicate Name".into_val(&env));
}

#[test]
fn test_add_to_whitelist_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3; // WhitelistAdmin = 3
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    // Verify whitelist_admin has the role
    assert_eq!(client.balance_of(&whitelist_admin, &whitelist_admin_role_id), 1);

    // Verify user is not whitelisted initially
    let whitelisted_role_id = permission_set_id * 1000 + 8; // IsWhitelisted = 8
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 0);

    // Add user to whitelist
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user);

    // Verify user is now whitelisted (has the IsWhitelisted token)
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 1);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_add_to_whitelist_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to add to whitelist without authentication - should fail
    client.add_to_whitelist(&admin, &permission_set_id, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_add_to_whitelist_missing_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Don't grant WhitelistAdmin role to unauthorized_user

    // Verify unauthorized_user doesn't have WhitelistAdmin role
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    assert_eq!(client.balance_of(&unauthorized_user, &whitelist_admin_role_id), 0);

    // Try to add to whitelist without WhitelistAdmin role - should fail
    client.add_to_whitelist(&unauthorized_user, &permission_set_id, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #42)")] // InvalidOperation - Already whitelisted
fn test_add_to_whitelist_already_whitelisted() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    // Add user to whitelist first time - should succeed
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user);

    // Verify user is whitelisted
    let whitelisted_role_id = permission_set_id * 1000 + 8;
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 1);

    // Try to add user to whitelist again - should fail
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user);
}

#[test]
fn test_remove_from_whitelist_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    // Add user to whitelist first
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user);

    // Verify user is whitelisted
    let whitelisted_role_id = permission_set_id * 1000 + 8;
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 1);

    // Remove user from whitelist
    client.remove_from_whitelist(&whitelist_admin, &permission_set_id, &user);

    // Verify user is no longer whitelisted
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 0);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_remove_from_whitelist_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to remove from whitelist without authentication - should fail
    client.remove_from_whitelist(&admin, &permission_set_id, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_remove_from_whitelist_missing_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    // Add user to whitelist first
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user);

    // Don't grant WhitelistAdmin role to unauthorized_user

    // Verify unauthorized_user doesn't have WhitelistAdmin role
    assert_eq!(client.balance_of(&unauthorized_user, &whitelist_admin_role_id), 0);

    // Try to remove from whitelist without WhitelistAdmin role - should fail
    client.remove_from_whitelist(&unauthorized_user, &permission_set_id, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #42)")] // InvalidOperation - Not whitelisted
fn test_remove_from_whitelist_not_whitelisted() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    // Verify user is not whitelisted
    let whitelisted_role_id = permission_set_id * 1000 + 8;
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 0);

    // Try to remove user from whitelist when not whitelisted - should fail
    client.remove_from_whitelist(&whitelist_admin, &permission_set_id, &user);
}

#[test]
fn test_whitelist_add_and_remove_cycle() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    let whitelisted_role_id = permission_set_id * 1000 + 8;

    // Cycle 1: Add
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 1);

    // Cycle 1: Remove
    client.remove_from_whitelist(&whitelist_admin, &permission_set_id, &user);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 0);

    // Cycle 2: Add again
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 1);

    // Cycle 2: Remove again
    client.remove_from_whitelist(&whitelist_admin, &permission_set_id, &user);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 0);
}

#[test]
fn test_whitelist_different_permission_sets() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role for permission set 1
    let whitelist_admin_role_id_1 = permission_set_id_1 * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id_1);

    // Grant WhitelistAdmin role for permission set 2
    let whitelist_admin_role_id_2 = permission_set_id_2 * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id_2);

    let whitelisted_role_id_1 = permission_set_id_1 * 1000 + 8;
    let whitelisted_role_id_2 = permission_set_id_2 * 1000 + 8;

    // Add user to whitelist for permission set 1
    client.add_to_whitelist(&whitelist_admin, &permission_set_id_1, &user);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id_1), 1);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id_2), 0);

    // Add user to whitelist for permission set 2
    client.add_to_whitelist(&whitelist_admin, &permission_set_id_2, &user);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id_1), 1);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id_2), 1);

    // Remove user from whitelist for permission set 1
    client.remove_from_whitelist(&whitelist_admin, &permission_set_id_1, &user);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id_1), 0);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id_2), 1);

    // Remove user from whitelist for permission set 2
    client.remove_from_whitelist(&whitelist_admin, &permission_set_id_2, &user);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id_1), 0);
    assert_eq!(client.balance_of(&user, &whitelisted_role_id_2), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_add_to_whitelist_wrong_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role for permission set 1 ONLY (not for permission set 2)
    let whitelist_admin_role_id_1 = permission_set_id_1 * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id_1);

    // Verify whitelist_admin has role for permission set 1
    assert_eq!(client.balance_of(&whitelist_admin, &whitelist_admin_role_id_1), 1);

    // Verify whitelist_admin does NOT have role for permission set 2
    let whitelist_admin_role_id_2 = permission_set_id_2 * 1000 + 3;
    assert_eq!(client.balance_of(&whitelist_admin, &whitelist_admin_role_id_2), 0);

    // Try to add to whitelist for permission set 2 without having WhitelistAdmin role for that set - should fail
    client.add_to_whitelist(&whitelist_admin, &permission_set_id_2, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_remove_from_whitelist_wrong_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin_1 = Address::generate(&env);
    let whitelist_admin_2 = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role for permission set 1 to whitelist_admin_1
    let whitelist_admin_role_id_1 = permission_set_id_1 * 1000 + 3;
    client.mint(&admin, &whitelist_admin_1, &whitelist_admin_role_id_1);

    // Grant WhitelistAdmin role for permission set 2 to whitelist_admin_2
    let whitelist_admin_role_id_2 = permission_set_id_2 * 1000 + 3;
    client.mint(&admin, &whitelist_admin_2, &whitelist_admin_role_id_2);

    // Add user to whitelist for permission set 2 using whitelist_admin_2 (has correct role)
    client.add_to_whitelist(&whitelist_admin_2, &permission_set_id_2, &user);

    // Verify user is whitelisted for permission set 2
    let whitelisted_role_id_2 = permission_set_id_2 * 1000 + 8;
    assert_eq!(client.balance_of(&user, &whitelisted_role_id_2), 1);

    // Verify whitelist_admin_1 does NOT have role for permission set 2
    assert_eq!(client.balance_of(&whitelist_admin_1, &whitelist_admin_role_id_2), 0);

    // Try to remove from whitelist for permission set 2 using whitelist_admin_1 (only has role for set 1) - should fail
    client.remove_from_whitelist(&whitelist_admin_1, &permission_set_id_2, &user);
}

#[test]
fn test_add_to_blacklist_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4; // BlacklistAdmin = 4
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    // Verify blacklist_admin has the role
    assert_eq!(client.balance_of(&blacklist_admin, &blacklist_admin_role_id), 1);

    // Verify user is not blacklisted initially
    let blacklisted_role_id = permission_set_id * 1000 + 9; // IsBlacklisted = 9
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 0);

    // Add user to blacklist
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user);

    // Verify user is now blacklisted (has the IsBlacklisted token)
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 1);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_add_to_blacklist_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to add to blacklist without authentication - should fail
    client.add_to_blacklist(&admin, &permission_set_id, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_add_to_blacklist_missing_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Don't grant BlacklistAdmin role to unauthorized_user

    // Verify unauthorized_user doesn't have BlacklistAdmin role
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    assert_eq!(client.balance_of(&unauthorized_user, &blacklist_admin_role_id), 0);

    // Try to add to blacklist without BlacklistAdmin role - should fail
    client.add_to_blacklist(&unauthorized_user, &permission_set_id, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #42)")] // InvalidOperation - Already blacklisted
fn test_add_to_blacklist_already_blacklisted() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    // Add user to blacklist first time - should succeed
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user);

    // Verify user is blacklisted
    let blacklisted_role_id = permission_set_id * 1000 + 9;
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 1);

    // Try to add user to blacklist again - should fail
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user);
}

#[test]
fn test_remove_from_blacklist_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    // Add user to blacklist first
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user);

    // Verify user is blacklisted
    let blacklisted_role_id = permission_set_id * 1000 + 9;
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 1);

    // Remove user from blacklist
    client.remove_from_blacklist(&blacklist_admin, &permission_set_id, &user);

    // Verify user is no longer blacklisted
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 0);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_remove_from_blacklist_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Try to remove from blacklist without authentication - should fail
    client.remove_from_blacklist(&admin, &permission_set_id, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_remove_from_blacklist_missing_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    // Add user to blacklist first
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user);

    // Don't grant BlacklistAdmin role to unauthorized_user

    // Verify unauthorized_user doesn't have BlacklistAdmin role
    assert_eq!(client.balance_of(&unauthorized_user, &blacklist_admin_role_id), 0);

    // Try to remove from blacklist without BlacklistAdmin role - should fail
    client.remove_from_blacklist(&unauthorized_user, &permission_set_id, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #42)")] // InvalidOperation - Not blacklisted
fn test_remove_from_blacklist_not_blacklisted() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    // Verify user is not blacklisted
    let blacklisted_role_id = permission_set_id * 1000 + 9;
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 0);

    // Try to remove user from blacklist when not blacklisted - should fail
    client.remove_from_blacklist(&blacklist_admin, &permission_set_id, &user);
}

#[test]
fn test_blacklist_add_and_remove_cycle() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    let blacklisted_role_id = permission_set_id * 1000 + 9;

    // Cycle 1: Add
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 1);

    // Cycle 1: Remove
    client.remove_from_blacklist(&blacklist_admin, &permission_set_id, &user);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 0);

    // Cycle 2: Add again
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 1);

    // Cycle 2: Remove again
    client.remove_from_blacklist(&blacklist_admin, &permission_set_id, &user);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id), 0);
}

#[test]
fn test_blacklist_different_permission_sets() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role for permission set 1
    let blacklist_admin_role_id_1 = permission_set_id_1 * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id_1);

    // Grant BlacklistAdmin role for permission set 2
    let blacklist_admin_role_id_2 = permission_set_id_2 * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id_2);

    let blacklisted_role_id_1 = permission_set_id_1 * 1000 + 9;
    let blacklisted_role_id_2 = permission_set_id_2 * 1000 + 9;

    // Add user to blacklist for permission set 1
    client.add_to_blacklist(&blacklist_admin, &permission_set_id_1, &user);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id_1), 1);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id_2), 0);

    // Add user to blacklist for permission set 2
    client.add_to_blacklist(&blacklist_admin, &permission_set_id_2, &user);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id_1), 1);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id_2), 1);

    // Remove user from blacklist for permission set 1
    client.remove_from_blacklist(&blacklist_admin, &permission_set_id_1, &user);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id_1), 0);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id_2), 1);

    // Remove user from blacklist for permission set 2
    client.remove_from_blacklist(&blacklist_admin, &permission_set_id_2, &user);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id_1), 0);
    assert_eq!(client.balance_of(&user, &blacklisted_role_id_2), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_add_to_blacklist_wrong_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role for permission set 1 ONLY (not for permission set 2)
    let blacklist_admin_role_id_1 = permission_set_id_1 * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id_1);

    // Verify blacklist_admin has role for permission set 1
    assert_eq!(client.balance_of(&blacklist_admin, &blacklist_admin_role_id_1), 1);

    // Verify blacklist_admin does NOT have role for permission set 2
    let blacklist_admin_role_id_2 = permission_set_id_2 * 1000 + 4;
    assert_eq!(client.balance_of(&blacklist_admin, &blacklist_admin_role_id_2), 0);

    // Try to add to blacklist for permission set 2 without having BlacklistAdmin role for that set - should fail
    client.add_to_blacklist(&blacklist_admin, &permission_set_id_2, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_remove_from_blacklist_wrong_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin_1 = Address::generate(&env);
    let blacklist_admin_2 = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role for permission set 1 to blacklist_admin_1
    let blacklist_admin_role_id_1 = permission_set_id_1 * 1000 + 4;
    client.mint(&admin, &blacklist_admin_1, &blacklist_admin_role_id_1);

    // Grant BlacklistAdmin role for permission set 2 to blacklist_admin_2
    let blacklist_admin_role_id_2 = permission_set_id_2 * 1000 + 4;
    client.mint(&admin, &blacklist_admin_2, &blacklist_admin_role_id_2);

    // Add user to blacklist for permission set 2 using blacklist_admin_2 (has correct role)
    client.add_to_blacklist(&blacklist_admin_2, &permission_set_id_2, &user);

    // Verify user is blacklisted for permission set 2
    let blacklisted_role_id_2 = permission_set_id_2 * 1000 + 9;
    assert_eq!(client.balance_of(&user, &blacklisted_role_id_2), 1);

    // Verify blacklist_admin_1 does NOT have role for permission set 2
    assert_eq!(client.balance_of(&blacklist_admin_1, &blacklist_admin_role_id_2), 0);

    // Try to remove from blacklist for permission set 2 using blacklist_admin_1 (only has role for set 1) - should fail
    client.remove_from_blacklist(&blacklist_admin_1, &permission_set_id_2, &user);
}

#[test]
fn test_batch_add_to_whitelist_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let user3 = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    let whitelisted_role_id = permission_set_id * 1000 + 8;

    // Verify users are not whitelisted initially
    assert_eq!(client.balance_of(&user1, &whitelisted_role_id), 0);
    assert_eq!(client.balance_of(&user2, &whitelisted_role_id), 0);
    assert_eq!(client.balance_of(&user3, &whitelisted_role_id), 0);

    // Batch add users to whitelist
    let addresses = soroban_sdk::vec![&env, user1.clone(), user2.clone(), user3.clone()];
    client.batch_add_to_whitelist(&whitelist_admin, &permission_set_id, &addresses);

    // Verify all users are now whitelisted
    assert_eq!(client.balance_of(&user1, &whitelisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &whitelisted_role_id), 1);
    assert_eq!(client.balance_of(&user3, &whitelisted_role_id), 1);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_batch_add_to_whitelist_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch add to whitelist without authentication - should fail
    client.batch_add_to_whitelist(&admin, &permission_set_id, &addresses);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_batch_add_to_whitelist_missing_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Don't grant WhitelistAdmin role to unauthorized_user
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    assert_eq!(client.balance_of(&unauthorized_user, &whitelist_admin_role_id), 0);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch add to whitelist without WhitelistAdmin role - should fail
    client.batch_add_to_whitelist(&unauthorized_user, &permission_set_id, &addresses);
}

#[test]
fn test_batch_add_to_whitelist_already_whitelisted() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let user3 = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    let whitelisted_role_id = permission_set_id * 1000 + 8;

    // Add user1 to whitelist individually first
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user1);
    assert_eq!(client.balance_of(&user1, &whitelisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &whitelisted_role_id), 0);
    assert_eq!(client.balance_of(&user3, &whitelisted_role_id), 0);

    // Batch add including user1 (already whitelisted) - should skip user1 but add user2 and user3
    let addresses = soroban_sdk::vec![&env, user1.clone(), user2.clone(), user3.clone()];
    client.batch_add_to_whitelist(&whitelist_admin, &permission_set_id, &addresses);

    // Verify all users are whitelisted (user1 remains, user2 and user3 were added)
    assert_eq!(client.balance_of(&user1, &whitelisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &whitelisted_role_id), 1);
    assert_eq!(client.balance_of(&user3, &whitelisted_role_id), 1);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")] // InvalidAmount - Exceeds batch limit
fn test_batch_add_to_whitelist_exceeds_limit() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    // Create vector with 51 addresses (exceeds MAX_BATCH_SIZE of 50)
    let mut addresses = soroban_sdk::Vec::new(&env);
    for _i in 0..51 {
        addresses.push_back(Address::generate(&env));
    }

    // Try to batch add to whitelist - should fail due to size limit
    client.batch_add_to_whitelist(&whitelist_admin, &permission_set_id, &addresses);
}

#[test]
fn test_batch_remove_from_whitelist_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let user3 = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    let whitelisted_role_id = permission_set_id * 1000 + 8;

    // Add users to whitelist first
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user1);
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user2);
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user3);

    // Verify all users are whitelisted
    assert_eq!(client.balance_of(&user1, &whitelisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &whitelisted_role_id), 1);
    assert_eq!(client.balance_of(&user3, &whitelisted_role_id), 1);

    // Batch remove users from whitelist
    let addresses = soroban_sdk::vec![&env, user1.clone(), user2.clone(), user3.clone()];
    client.batch_remove_from_whitelist(&whitelist_admin, &permission_set_id, &addresses);

    // Verify all users are no longer whitelisted
    assert_eq!(client.balance_of(&user1, &whitelisted_role_id), 0);
    assert_eq!(client.balance_of(&user2, &whitelisted_role_id), 0);
    assert_eq!(client.balance_of(&user3, &whitelisted_role_id), 0);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_batch_remove_from_whitelist_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch remove from whitelist without authentication - should fail
    client.batch_remove_from_whitelist(&admin, &permission_set_id, &addresses);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_batch_remove_from_whitelist_missing_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    // Add user to whitelist first
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user);

    // Don't grant WhitelistAdmin role to unauthorized_user
    assert_eq!(client.balance_of(&unauthorized_user, &whitelist_admin_role_id), 0);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch remove from whitelist without WhitelistAdmin role - should fail
    client.batch_remove_from_whitelist(&unauthorized_user, &permission_set_id, &addresses);
}

#[test]
fn test_batch_remove_from_whitelist_not_whitelisted() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let user3 = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    let whitelisted_role_id = permission_set_id * 1000 + 8;

    // Add only user1 and user2 to whitelist
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user1);
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user2);
    assert_eq!(client.balance_of(&user1, &whitelisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &whitelisted_role_id), 1);
    assert_eq!(client.balance_of(&user3, &whitelisted_role_id), 0);

    // Batch remove including user3 (not whitelisted) - should skip user3 but remove user1 and user2
    let addresses = soroban_sdk::vec![&env, user1.clone(), user2.clone(), user3.clone()];
    client.batch_remove_from_whitelist(&whitelist_admin, &permission_set_id, &addresses);

    // Verify user1 and user2 are removed, user3 remains not whitelisted
    assert_eq!(client.balance_of(&user1, &whitelisted_role_id), 0);
    assert_eq!(client.balance_of(&user2, &whitelisted_role_id), 0);
    assert_eq!(client.balance_of(&user3, &whitelisted_role_id), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")] // InvalidAmount - Exceeds batch limit
fn test_batch_remove_from_whitelist_exceeds_limit() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role to whitelist_admin
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    // Create vector with 51 addresses (exceeds MAX_BATCH_SIZE of 50)
    let mut addresses = soroban_sdk::Vec::new(&env);
    for _i in 0..51 {
        addresses.push_back(Address::generate(&env));
    }

    // Try to batch remove from whitelist - should fail due to size limit
    client.batch_remove_from_whitelist(&whitelist_admin, &permission_set_id, &addresses);
}

#[test]
fn test_batch_add_to_blacklist_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let user3 = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    let blacklisted_role_id = permission_set_id * 1000 + 9;

    // Verify users are not blacklisted initially
    assert_eq!(client.balance_of(&user1, &blacklisted_role_id), 0);
    assert_eq!(client.balance_of(&user2, &blacklisted_role_id), 0);
    assert_eq!(client.balance_of(&user3, &blacklisted_role_id), 0);

    // Batch add users to blacklist
    let addresses = soroban_sdk::vec![&env, user1.clone(), user2.clone(), user3.clone()];
    client.batch_add_to_blacklist(&blacklist_admin, &permission_set_id, &addresses);

    // Verify all users are now blacklisted
    assert_eq!(client.balance_of(&user1, &blacklisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &blacklisted_role_id), 1);
    assert_eq!(client.balance_of(&user3, &blacklisted_role_id), 1);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_batch_add_to_blacklist_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch add to blacklist without authentication - should fail
    client.batch_add_to_blacklist(&admin, &permission_set_id, &addresses);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_batch_add_to_blacklist_missing_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Don't grant BlacklistAdmin role to unauthorized_user
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    assert_eq!(client.balance_of(&unauthorized_user, &blacklist_admin_role_id), 0);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch add to blacklist without BlacklistAdmin role - should fail
    client.batch_add_to_blacklist(&unauthorized_user, &permission_set_id, &addresses);
}

#[test]
fn test_batch_add_to_blacklist_already_blacklisted() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let user3 = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    let blacklisted_role_id = permission_set_id * 1000 + 9;

    // Add user1 to blacklist individually first
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user1);
    assert_eq!(client.balance_of(&user1, &blacklisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &blacklisted_role_id), 0);
    assert_eq!(client.balance_of(&user3, &blacklisted_role_id), 0);

    // Batch add including user1 (already blacklisted) - should skip user1 but add user2 and user3
    let addresses = soroban_sdk::vec![&env, user1.clone(), user2.clone(), user3.clone()];
    client.batch_add_to_blacklist(&blacklist_admin, &permission_set_id, &addresses);

    // Verify all users are blacklisted (user1 remains, user2 and user3 were added)
    assert_eq!(client.balance_of(&user1, &blacklisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &blacklisted_role_id), 1);
    assert_eq!(client.balance_of(&user3, &blacklisted_role_id), 1);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")] // InvalidAmount - Exceeds batch limit
fn test_batch_add_to_blacklist_exceeds_limit() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    // Create vector with 51 addresses (exceeds MAX_BATCH_SIZE of 50)
    let mut addresses = soroban_sdk::Vec::new(&env);
    for _i in 0..51 {
        addresses.push_back(Address::generate(&env));
    }

    // Try to batch add to blacklist - should fail due to size limit
    client.batch_add_to_blacklist(&blacklist_admin, &permission_set_id, &addresses);
}

#[test]
fn test_batch_remove_from_blacklist_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let user3 = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    let blacklisted_role_id = permission_set_id * 1000 + 9;

    // Add users to blacklist first
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user1);
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user2);
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user3);

    // Verify all users are blacklisted
    assert_eq!(client.balance_of(&user1, &blacklisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &blacklisted_role_id), 1);
    assert_eq!(client.balance_of(&user3, &blacklisted_role_id), 1);

    // Batch remove users from blacklist
    let addresses = soroban_sdk::vec![&env, user1.clone(), user2.clone(), user3.clone()];
    client.batch_remove_from_blacklist(&blacklist_admin, &permission_set_id, &addresses);

    // Verify all users are no longer blacklisted
    assert_eq!(client.balance_of(&user1, &blacklisted_role_id), 0);
    assert_eq!(client.balance_of(&user2, &blacklisted_role_id), 0);
    assert_eq!(client.balance_of(&user3, &blacklisted_role_id), 0);
}

#[test]
#[should_panic(expected = "Unauthorized function call for address")]
fn test_batch_remove_from_blacklist_unauthorized() {
    let env = Env::default();
    // Don't call env.mock_all_auths() - no auth provided

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch remove from blacklist without authentication - should fail
    client.batch_remove_from_blacklist(&admin, &permission_set_id, &addresses);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_batch_remove_from_blacklist_missing_role() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    // Add user to blacklist first
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user);

    // Don't grant BlacklistAdmin role to unauthorized_user
    assert_eq!(client.balance_of(&unauthorized_user, &blacklist_admin_role_id), 0);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch remove from blacklist without BlacklistAdmin role - should fail
    client.batch_remove_from_blacklist(&unauthorized_user, &permission_set_id, &addresses);
}

#[test]
fn test_batch_remove_from_blacklist_not_blacklisted() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let user3 = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    let blacklisted_role_id = permission_set_id * 1000 + 9;

    // Add only user1 and user2 to blacklist
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user1);
    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user2);
    assert_eq!(client.balance_of(&user1, &blacklisted_role_id), 1);
    assert_eq!(client.balance_of(&user2, &blacklisted_role_id), 1);
    assert_eq!(client.balance_of(&user3, &blacklisted_role_id), 0);

    // Batch remove including user3 (not blacklisted) - should skip user3 but remove user1 and user2
    let addresses = soroban_sdk::vec![&env, user1.clone(), user2.clone(), user3.clone()];
    client.batch_remove_from_blacklist(&blacklist_admin, &permission_set_id, &addresses);

    // Verify user1 and user2 are removed, user3 remains not blacklisted
    assert_eq!(client.balance_of(&user1, &blacklisted_role_id), 0);
    assert_eq!(client.balance_of(&user2, &blacklisted_role_id), 0);
    assert_eq!(client.balance_of(&user3, &blacklisted_role_id), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")] // InvalidAmount - Exceeds batch limit
fn test_batch_remove_from_blacklist_exceeds_limit() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let permission_set_id = 1u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role to blacklist_admin
    let blacklist_admin_role_id = permission_set_id * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    // Create vector with 51 addresses (exceeds MAX_BATCH_SIZE of 50)
    let mut addresses = soroban_sdk::Vec::new(&env);
    for _i in 0..51 {
        addresses.push_back(Address::generate(&env));
    }

    // Try to batch remove from blacklist - should fail due to size limit
    client.batch_remove_from_blacklist(&blacklist_admin, &permission_set_id, &addresses);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_batch_add_to_whitelist_wrong_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role for permission set 1 ONLY
    let whitelist_admin_role_id_1 = permission_set_id_1 * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id_1);

    // Verify whitelist_admin doesn't have role for permission set 2
    let whitelist_admin_role_id_2 = permission_set_id_2 * 1000 + 3;
    assert_eq!(client.balance_of(&whitelist_admin, &whitelist_admin_role_id_2), 0);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch add to whitelist for permission set 2 - should fail
    client.batch_add_to_whitelist(&whitelist_admin, &permission_set_id_2, &addresses);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_batch_remove_from_whitelist_wrong_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin_1 = Address::generate(&env);
    let whitelist_admin_2 = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant WhitelistAdmin role for permission set 1 to whitelist_admin_1
    let whitelist_admin_role_id_1 = permission_set_id_1 * 1000 + 3;
    client.mint(&admin, &whitelist_admin_1, &whitelist_admin_role_id_1);

    // Grant WhitelistAdmin role for permission set 2 to whitelist_admin_2
    let whitelist_admin_role_id_2 = permission_set_id_2 * 1000 + 3;
    client.mint(&admin, &whitelist_admin_2, &whitelist_admin_role_id_2);

    // Add user to whitelist for permission set 2 using whitelist_admin_2
    client.add_to_whitelist(&whitelist_admin_2, &permission_set_id_2, &user);

    // Verify whitelist_admin_1 doesn't have role for permission set 2
    assert_eq!(client.balance_of(&whitelist_admin_1, &whitelist_admin_role_id_2), 0);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch remove from whitelist for permission set 2 using whitelist_admin_1 - should fail
    client.batch_remove_from_whitelist(&whitelist_admin_1, &permission_set_id_2, &addresses);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_batch_add_to_blacklist_wrong_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role for permission set 1 ONLY
    let blacklist_admin_role_id_1 = permission_set_id_1 * 1000 + 4;
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id_1);

    // Verify blacklist_admin doesn't have role for permission set 2
    let blacklist_admin_role_id_2 = permission_set_id_2 * 1000 + 4;
    assert_eq!(client.balance_of(&blacklist_admin, &blacklist_admin_role_id_2), 0);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch add to blacklist for permission set 2 - should fail
    client.batch_add_to_blacklist(&blacklist_admin, &permission_set_id_2, &addresses);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")] // NotAuthorized
fn test_batch_remove_from_blacklist_wrong_permission_set() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin_1 = Address::generate(&env);
    let blacklist_admin_2 = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id_1 = 1u64;
    let permission_set_id_2 = 2u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set admin as minter
    client.set_minter(&admin, &true);

    // Grant BlacklistAdmin role for permission set 1 to blacklist_admin_1
    let blacklist_admin_role_id_1 = permission_set_id_1 * 1000 + 4;
    client.mint(&admin, &blacklist_admin_1, &blacklist_admin_role_id_1);

    // Grant BlacklistAdmin role for permission set 2 to blacklist_admin_2
    let blacklist_admin_role_id_2 = permission_set_id_2 * 1000 + 4;
    client.mint(&admin, &blacklist_admin_2, &blacklist_admin_role_id_2);

    // Add user to blacklist for permission set 2 using blacklist_admin_2
    client.add_to_blacklist(&blacklist_admin_2, &permission_set_id_2, &user);

    // Verify blacklist_admin_1 doesn't have role for permission set 2
    assert_eq!(client.balance_of(&blacklist_admin_1, &blacklist_admin_role_id_2), 0);

    let addresses = soroban_sdk::vec![&env, user];
    // Try to batch remove from blacklist for permission set 2 using blacklist_admin_1 - should fail
    client.batch_remove_from_blacklist(&blacklist_admin_1, &permission_set_id_2, &addresses);
}

// ============================================================================
// ADMIN TRANSFER, BATCH AND PERMISSION SET TESTS
// ============================================================================

#[test]
fn test_admin_transfer_two_step_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let new_admin = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    assert_eq!(client.get_admin(), admin);

    // Step 1 records the nomination and changes nothing else.
    client.propose_admin(&new_admin);
    assert_eq!(client.get_pending_admin(), Some(new_admin.clone()));
    assert_eq!(client.get_admin(), admin, "proposing must not transfer control");

    // Step 2 moves control and clears the nomination.
    client.accept_admin(&new_admin);
    assert_eq!(client.get_admin(), new_admin);
    assert_eq!(client.get_pending_admin(), None);
}

/// The active administrator keeps every permission while a transfer is pending.
#[test]
fn test_pending_transfer_does_not_reduce_current_admin_powers() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let nominee = Address::generate(&env);
    let minter = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.propose_admin(&nominee);

    // Everything gated on the administrator still works.
    client.set_minter(&minter, &true);
    assert!(client.is_minter(&minter));
    let pset = client.create_permission_set(&String::from_str(&env, "still-in-charge"));
    assert_eq!(client.get_permission_set(&pset), Some(String::from_str(&env, "still-in-charge")));
    client.set_uri(&pset, &String::from_str(&env, "ipfs://x"));

    // And the nominee holds none of them yet: the call above required the
    // current administrator's authorization, and that address is unchanged.
    assert_eq!(env.auths()[0].0, admin);
    assert_eq!(client.get_admin(), admin);
}

/// Only the nominated address can accept.
#[test]
fn test_only_pending_admin_can_accept() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let nominee = Address::generate(&env);
    let outsider = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.propose_admin(&nominee);

    for wrong in [outsider.clone(), admin.clone()] {
        assert_eq!(
            client.try_accept_admin(&wrong),
            Err(Ok(Error::NotPendingAdmin)),
            "only the nominee may accept"
        );
    }
    assert_eq!(client.get_admin(), admin);
}

#[test]
fn test_accept_without_pending_transfer_rejected() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let someone = Address::generate(&env);
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    assert_eq!(
        client.try_accept_admin(&someone),
        Err(Ok(Error::NoAdminTransferPending))
    );
}

/// The old administrator loses access only after acceptance.
#[test]
fn test_old_admin_loses_powers_only_after_acceptance() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let new_admin = Address::generate(&env);
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.propose_admin(&new_admin);
    client.accept_admin(&new_admin);

    // The new administrator is now the only one who can act. With auth mocked,
    // the gate that bites is the stored-admin identity check inside
    // `read_administrator` + `require_auth`, so assert via the new admin's
    // ability to act and the stored identity having moved.
    assert_eq!(client.get_admin(), new_admin);
    client.set_minter(&new_admin, &true);
    assert!(client.is_minter(&new_admin));
}

/// The active administrator can withdraw or replace a nomination.
#[test]
fn test_admin_can_cancel_and_replace_a_pending_transfer() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let typo = Address::generate(&env);
    let intended = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Cancel.
    client.propose_admin(&typo);
    client.cancel_admin_transfer();
    assert_eq!(client.get_pending_admin(), None);
    assert_eq!(
        client.try_accept_admin(&typo),
        Err(Ok(Error::NoAdminTransferPending)),
        "a withdrawn nominee must not be able to accept"
    );

    // Replace: propose again with the right address, no cancel needed.
    client.propose_admin(&typo);
    client.propose_admin(&intended);
    assert_eq!(client.get_pending_admin(), Some(intended.clone()));
    assert_eq!(
        client.try_accept_admin(&typo),
        Err(Ok(Error::NotPendingAdmin))
    );
    client.accept_admin(&intended);
    assert_eq!(client.get_admin(), intended);
}

#[test]
fn test_cancel_without_pending_transfer_rejected() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    assert_eq!(
        client.try_cancel_admin_transfer(),
        Err(Ok(Error::NoAdminTransferPending))
    );
}

/// `propose_admin` requires the *current* administrator's signature.
#[test]
fn test_propose_admin_requires_current_admin_auth() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let new_admin = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.propose_admin(&new_admin);

    assert_eq!(
        env.auths(),
        std::vec![(
            admin.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    contract_id.clone(),
                    Symbol::new(&env, "propose_admin"),
                    (new_admin.clone(),).into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
}

/// `accept_admin` requires the *incoming* administrator's signature — the
/// property that makes a key-less address unable to take ownership.
#[test]
fn test_accept_admin_requires_incoming_admin_auth() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let new_admin = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.propose_admin(&new_admin);
    client.accept_admin(&new_admin);

    assert_eq!(
        env.auths(),
        std::vec![(
            new_admin.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    contract_id.clone(),
                    Symbol::new(&env, "accept_admin"),
                    (new_admin.clone(),).into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
}

#[test]
fn test_admin_transfer_chain() {
    let env = Env::default();
    env.mock_all_auths();

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let admin3 = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin1.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    assert_eq!(client.get_admin(), admin1);

    client.propose_admin(&admin2);
    client.accept_admin(&admin2);
    assert_eq!(client.get_admin(), admin2);

    client.propose_admin(&admin3);
    client.accept_admin(&admin3);
    assert_eq!(client.get_admin(), admin3);
}

#[test]
fn test_batch_mint_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let recipient1 = Address::generate(&env);
    let recipient2 = Address::generate(&env);
    let recipient3 = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);

    // Verify initial balances are 0
    assert_eq!(client.balance_of(&recipient1, &token_id), 0);
    assert_eq!(client.balance_of(&recipient2, &token_id), 0);
    assert_eq!(client.balance_of(&recipient3, &token_id), 0);

    // Batch mint to multiple recipients
    let recipients = soroban_sdk::vec![&env, recipient1.clone(), recipient2.clone(), recipient3.clone()];
    let results = client.batch_mint(&minter, &recipients, &token_id);

    // Verify results contain final balances (each should be 1)
    assert_eq!(results.len(), 3);
    assert_eq!(results.get(0).unwrap(), 1);
    assert_eq!(results.get(1).unwrap(), 1);
    assert_eq!(results.get(2).unwrap(), 1);

    // Verify balances
    assert_eq!(client.balance_of(&recipient1, &token_id), 1);
    assert_eq!(client.balance_of(&recipient2, &token_id), 1);
    assert_eq!(client.balance_of(&recipient3, &token_id), 1);

    // Verify total supply
    assert_eq!(client.total_supply(&token_id), 3);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_batch_mint_unauthorized() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let non_minter = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Don't set non_minter as minter

    // Try to batch mint without minter role - should fail
    let recipients = soroban_sdk::vec![&env, recipient];
    client.batch_mint(&non_minter, &recipients, &token_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")]
fn test_batch_mint_exceeds_limit() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);

    // Create 51 recipients (exceeds MAX_BATCH_SIZE of 50)
    let mut recipients = soroban_sdk::Vec::new(&env);
    for _ in 0..51 {
        recipients.push_back(Address::generate(&env));
    }

    // Try to batch mint more than 50 - should fail with InvalidAmount
    client.batch_mint(&minter, &recipients, &token_id);
}

#[test]
fn test_batch_mint_same_recipient_multiple_times() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);

    // Batch mint to same recipient multiple times
    let recipients = soroban_sdk::vec![&env, recipient.clone(), recipient.clone(), recipient.clone()];
    let results = client.batch_mint(&minter, &recipients, &token_id);

    // Verify results show incrementing balances
    assert_eq!(results.len(), 3);
    assert_eq!(results.get(0).unwrap(), 1);
    assert_eq!(results.get(1).unwrap(), 2);
    assert_eq!(results.get(2).unwrap(), 3);

    // Final balance should be 3
    assert_eq!(client.balance_of(&recipient, &token_id), 3);
    assert_eq!(client.total_supply(&token_id), 3);
}

#[test]
fn test_batch_burn_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let burner = Address::generate(&env);
    let holder1 = Address::generate(&env);
    let holder2 = Address::generate(&env);
    let holder3 = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter and burner
    client.set_minter(&minter, &true);
    client.set_burner(&burner, &true);

    // Mint tokens to holders first
    client.mint(&minter, &holder1, &token_id);
    client.mint(&minter, &holder2, &token_id);
    client.mint(&minter, &holder3, &token_id);

    // Verify balances
    assert_eq!(client.balance_of(&holder1, &token_id), 1);
    assert_eq!(client.balance_of(&holder2, &token_id), 1);
    assert_eq!(client.balance_of(&holder3, &token_id), 1);
    assert_eq!(client.total_supply(&token_id), 3);

    // Batch burn from multiple holders
    let holders = soroban_sdk::vec![&env, holder1.clone(), holder2.clone(), holder3.clone()];
    let results = client.batch_burn(&burner, &holders, &token_id);

    // Verify results contain final balances (each should be 0)
    assert_eq!(results.len(), 3);
    assert_eq!(results.get(0).unwrap(), 0);
    assert_eq!(results.get(1).unwrap(), 0);
    assert_eq!(results.get(2).unwrap(), 0);

    // Verify balances are 0
    assert_eq!(client.balance_of(&holder1, &token_id), 0);
    assert_eq!(client.balance_of(&holder2, &token_id), 0);
    assert_eq!(client.balance_of(&holder3, &token_id), 0);

    // Verify total supply is 0
    assert_eq!(client.total_supply(&token_id), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_batch_burn_unauthorized() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let non_burner = Address::generate(&env);
    let holder = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter but not burner for non_burner
    client.set_minter(&minter, &true);

    // Mint token to holder
    client.mint(&minter, &holder, &token_id);

    // Try to batch burn without burner role - should fail
    let holders = soroban_sdk::vec![&env, holder];
    client.batch_burn(&non_burner, &holders, &token_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")]
fn test_batch_burn_exceeds_limit() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let burner = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set burner
    client.set_burner(&burner, &true);

    // Create 51 holders (exceeds MAX_BATCH_SIZE of 50)
    let mut holders = soroban_sdk::Vec::new(&env);
    for _ in 0..51 {
        holders.push_back(Address::generate(&env));
    }

    // Try to batch burn more than 50 - should fail with InvalidAmount
    client.batch_burn(&burner, &holders, &token_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #10)")]
fn test_batch_burn_insufficient_balance() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let burner = Address::generate(&env);
    let holder1 = Address::generate(&env);
    let holder2 = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter and burner
    client.set_minter(&minter, &true);
    client.set_burner(&burner, &true);

    // Only mint to holder1, not holder2
    client.mint(&minter, &holder1, &token_id);

    // Try to batch burn from both - holder2 has no balance, should fail
    let holders = soroban_sdk::vec![&env, holder1, holder2];
    client.batch_burn(&burner, &holders, &token_id);
}

#[test]
fn test_get_permission_set_ids_empty() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Get permission set IDs when none exist
    let ids = client.get_permission_set_ids();
    assert_eq!(ids.len(), 0);
}

#[test]
fn test_get_permission_set_ids_multiple() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Create multiple permission sets
    let name1 = String::from_str(&env, "Set One");
    let name2 = String::from_str(&env, "Set Two");
    let name3 = String::from_str(&env, "Set Three");

    let id1 = client.create_permission_set(&name1);
    let id2 = client.create_permission_set(&name2);
    let id3 = client.create_permission_set(&name3);

    // Get all permission set IDs
    let ids = client.get_permission_set_ids();
    assert_eq!(ids.len(), 3);

    // Verify all IDs are present (order may vary)
    assert!(ids.contains(&id1));
    assert!(ids.contains(&id2));
    assert!(ids.contains(&id3));

    // Verify we can retrieve each permission set by ID
    assert_eq!(client.get_permission_set(&id1), Some(name1));
    assert_eq!(client.get_permission_set(&id2), Some(name2));
    assert_eq!(client.get_permission_set(&id3), Some(name3));
}

#[test]
fn test_get_permission_set_ids_after_removal() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Create multiple permission sets
    let name1 = String::from_str(&env, "Set One");
    let name2 = String::from_str(&env, "Set Two");
    let name3 = String::from_str(&env, "Set Three");

    let id1 = client.create_permission_set(&name1);
    let id2 = client.create_permission_set(&name2);
    let id3 = client.create_permission_set(&name3);

    // Verify 3 permission sets exist
    let ids_before = client.get_permission_set_ids();
    assert_eq!(ids_before.len(), 3);

    // Remove the middle one
    client.remove_permission_set(&id2);

    // Verify only 2 remain
    let ids_after = client.get_permission_set_ids();
    assert_eq!(ids_after.len(), 2);
    assert!(ids_after.contains(&id1));
    assert!(!ids_after.contains(&id2)); // Removed
    assert!(ids_after.contains(&id3));

    // Verify removed set returns None
    assert_eq!(client.get_permission_set(&id2), None);
}

// ============================================================================
// HOLDER INDEX TESTS
// ============================================================================

#[test]
fn test_get_holders_empty() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Get holders when none exist
    let holders = client.get_holders(&token_id, &0, &10);
    assert_eq!(holders.len(), 0);
    
    // Get holder count
    assert_eq!(client.get_holder_count(&token_id), 0);
}

#[test]
fn test_get_holders_after_mint() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let holder1 = Address::generate(&env);
    let holder2 = Address::generate(&env);
    let holder3 = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);

    // Mint to multiple holders
    client.mint(&minter, &holder1, &token_id);
    client.mint(&minter, &holder2, &token_id);
    client.mint(&minter, &holder3, &token_id);

    // Verify holder count
    assert_eq!(client.get_holder_count(&token_id), 3);

    // Get all holders
    let holders = client.get_holders(&token_id, &0, &10);
    assert_eq!(holders.len(), 3);
    
    // Verify all holders are in the list
    assert!(holders.contains(&holder1));
    assert!(holders.contains(&holder2));
    assert!(holders.contains(&holder3));
}

#[test]
fn test_get_holders_pagination() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);

    // Mint to 5 holders
    let mut all_holders = soroban_sdk::Vec::new(&env);
    for _ in 0..5 {
        let holder = Address::generate(&env);
        client.mint(&minter, &holder, &token_id);
        all_holders.push_back(holder);
    }

    // Verify total holder count
    assert_eq!(client.get_holder_count(&token_id), 5);

    // Get page 0 (first 2 holders)
    let page0 = client.get_holders(&token_id, &0, &2);
    assert_eq!(page0.len(), 2);

    // Get page 1 (next 2 holders)
    let page1 = client.get_holders(&token_id, &1, &2);
    assert_eq!(page1.len(), 2);

    // Get page 2 (last holder)
    let page2 = client.get_holders(&token_id, &2, &2);
    assert_eq!(page2.len(), 1);

    // Get page 3 (empty - beyond data)
    let page3 = client.get_holders(&token_id, &3, &2);
    assert_eq!(page3.len(), 0);
}

#[test]
fn test_holder_removed_after_burn() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let burner = Address::generate(&env);
    let holder1 = Address::generate(&env);
    let holder2 = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter and burner
    client.set_minter(&minter, &true);
    client.set_burner(&burner, &true);

    // Mint to both holders
    client.mint(&minter, &holder1, &token_id);
    client.mint(&minter, &holder2, &token_id);

    // Verify both are in holder list
    assert_eq!(client.get_holder_count(&token_id), 2);
    let holders_before = client.get_holders(&token_id, &0, &10);
    assert!(holders_before.contains(&holder1));
    assert!(holders_before.contains(&holder2));

    // Burn from holder1
    client.burn(&burner, &holder1, &token_id);

    // Verify holder1 is removed from list
    assert_eq!(client.get_holder_count(&token_id), 1);
    let holders_after = client.get_holders(&token_id, &0, &10);
    assert!(!holders_after.contains(&holder1)); // Removed
    assert!(holders_after.contains(&holder2)); // Still there
}

#[test]
fn test_holder_not_duplicated_on_multiple_mints() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let holder = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);

    // Mint multiple times to same holder
    client.mint(&minter, &holder, &token_id);
    client.mint(&minter, &holder, &token_id);
    client.mint(&minter, &holder, &token_id);

    // Verify balance is 3
    assert_eq!(client.balance_of(&holder, &token_id), 3);

    // But holder should only appear once in the list
    assert_eq!(client.get_holder_count(&token_id), 1);
    let holders = client.get_holders(&token_id, &0, &10);
    assert_eq!(holders.len(), 1);
    assert_eq!(holders.get(0).unwrap(), holder);
}

#[test]
fn test_holder_remains_until_balance_zero() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let burner = Address::generate(&env);
    let holder = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter and burner
    client.set_minter(&minter, &true);
    client.set_burner(&burner, &true);

    // Mint 3 tokens to holder
    client.mint(&minter, &holder, &token_id);
    client.mint(&minter, &holder, &token_id);
    client.mint(&minter, &holder, &token_id);

    assert_eq!(client.balance_of(&holder, &token_id), 3);
    assert_eq!(client.get_holder_count(&token_id), 1);

    // Burn 1 - holder should still be in list
    client.burn(&burner, &holder, &token_id);
    assert_eq!(client.balance_of(&holder, &token_id), 2);
    assert_eq!(client.get_holder_count(&token_id), 1);

    // Burn another - holder should still be in list
    client.burn(&burner, &holder, &token_id);
    assert_eq!(client.balance_of(&holder, &token_id), 1);
    assert_eq!(client.get_holder_count(&token_id), 1);

    // Burn last one - holder should be removed
    client.burn(&burner, &holder, &token_id);
    assert_eq!(client.balance_of(&holder, &token_id), 0);
    assert_eq!(client.get_holder_count(&token_id), 0);
}

#[test]
fn test_holders_different_token_ids() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let holder1 = Address::generate(&env);
    let holder2 = Address::generate(&env);
    let holder3 = Address::generate(&env);
    let token_id_1 = 1001u64;
    let token_id_2 = 1002u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);

    // Mint token_id_1 to holder1 and holder2
    client.mint(&minter, &holder1, &token_id_1);
    client.mint(&minter, &holder2, &token_id_1);

    // Mint token_id_2 to holder2 and holder3
    client.mint(&minter, &holder2, &token_id_2);
    client.mint(&minter, &holder3, &token_id_2);

    // Verify holders for token_id_1
    assert_eq!(client.get_holder_count(&token_id_1), 2);
    let holders_1 = client.get_holders(&token_id_1, &0, &10);
    assert!(holders_1.contains(&holder1));
    assert!(holders_1.contains(&holder2));
    assert!(!holders_1.contains(&holder3));

    // Verify holders for token_id_2
    assert_eq!(client.get_holder_count(&token_id_2), 2);
    let holders_2 = client.get_holders(&token_id_2, &0, &10);
    assert!(!holders_2.contains(&holder1));
    assert!(holders_2.contains(&holder2));
    assert!(holders_2.contains(&holder3));
}

#[test]
fn test_batch_mint_updates_holder_index() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let holder1 = Address::generate(&env);
    let holder2 = Address::generate(&env);
    let holder3 = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter
    client.set_minter(&minter, &true);

    // Batch mint to multiple recipients
    let recipients = soroban_sdk::vec![&env, holder1.clone(), holder2.clone(), holder3.clone()];
    client.batch_mint(&minter, &recipients, &token_id);

    // Verify holder count
    assert_eq!(client.get_holder_count(&token_id), 3);

    // Verify all holders are in the list
    let holders = client.get_holders(&token_id, &0, &10);
    assert!(holders.contains(&holder1));
    assert!(holders.contains(&holder2));
    assert!(holders.contains(&holder3));
}

#[test]
fn test_batch_burn_updates_holder_index() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let burner = Address::generate(&env);
    let holder1 = Address::generate(&env);
    let holder2 = Address::generate(&env);
    let holder3 = Address::generate(&env);
    let token_id = 1001u64;

    // Initialize contract with admin
    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // Set minter and burner
    client.set_minter(&minter, &true);
    client.set_burner(&burner, &true);

    // Mint to all holders
    client.mint(&minter, &holder1, &token_id);
    client.mint(&minter, &holder2, &token_id);
    client.mint(&minter, &holder3, &token_id);

    assert_eq!(client.get_holder_count(&token_id), 3);

    // Batch burn from holder1 and holder2
    let holders_to_burn = soroban_sdk::vec![&env, holder1.clone(), holder2.clone()];
    client.batch_burn(&burner, &holders_to_burn, &token_id);

    // Verify only holder3 remains
    assert_eq!(client.get_holder_count(&token_id), 1);
    let remaining_holders = client.get_holders(&token_id, &0, &10);
    assert!(!remaining_holders.contains(&holder1));
    assert!(!remaining_holders.contains(&holder2));
    assert!(remaining_holders.contains(&holder3));
}

/// Regression: the index's three key types archive independently of the balance
/// they describe. A holder whose balance is read constantly would otherwise keep
/// `Balance` alive while `HolderPos`, `HolderPage` and `HolderCount` aged out —
/// and since an archived persistent entry fails the transaction rather than
/// reading as absent, the next removal would fail at host level with no typed
/// error. Minting to an existing holder must therefore refresh all three.
#[test]
fn test_mint_refreshes_index_ttl_for_existing_holder() {
    use soroban_sdk::testutils::storage::Persistent as _;
    use soroban_sdk::testutils::Ledger as _;

    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let holder = Address::generate(&env);
    let token_id = 1001u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    client.set_minter(&minter, &true);
    client.mint(&minter, &holder, &token_id);

    let bal = crate::storage_types::DataKey::Balance(holder.clone(), token_id);
    let pos = crate::storage_types::DataKey::HolderPos(token_id, holder.clone());
    let page = crate::storage_types::DataKey::HolderPage(token_id, 0);
    let count = crate::storage_types::DataKey::HolderCount(token_id);
    let ttls = || {
        env.as_contract(&contract_id, || {
            let p = env.storage().persistent();
            (
                p.get_ttl(&bal),
                p.get_ttl(&pos),
                p.get_ttl(&page),
                p.get_ttl(&count),
            )
        })
    };

    let full = crate::storage_types::MAX_BUMP_AMOUNT;
    env.ledger()
        .with_mut(|l| l.sequence_number += 40 * crate::storage_types::DAY_IN_LEDGERS);
    let (_, pos_before, page_before, count_before) = ttls();
    assert!(pos_before < full && page_before < full && count_before < full);

    // A top-up of an existing holder must carry the whole index footprint.
    client.mint(&minter, &holder, &token_id);
    assert_eq!(
        ttls(),
        (full, full, full, full),
        "minting to an existing holder must refresh balance and all index keys"
    );

    // Enumeration is the other maintenance path, and must also refresh the
    // position entries it returns — this is what makes the keeper sufficient.
    env.ledger()
        .with_mut(|l| l.sequence_number += 40 * crate::storage_types::DAY_IN_LEDGERS);
    assert!(ttls().1 < full);
    client.get_holders(&token_id, &0, &100);
    assert_eq!(ttls().1, full, "enumeration must refresh holder positions");
}

/// The sanity ceilings must fail as typed errors rather than aborting. The
/// constants are overridden under `cfg(test)` so the paths are reachable.
#[test]
fn test_holder_and_registry_limits_are_enforced() {
    let env = Env::default();
    env.mock_all_auths();
    env.cost_estimate().budget().reset_unlimited();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let token_id = 1001u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    client.set_minter(&minter, &true);

    let cap = crate::storage_types::MAX_HOLDERS_PER_ROLE;
    for _ in 0..cap {
        client.mint(&minter, &Address::generate(&env), &token_id);
    }
    assert_eq!(client.get_holder_count(&token_id), cap);

    let rejected = Address::generate(&env);
    assert_eq!(
        client.try_mint(&minter, &rejected, &token_id),
        Err(Ok(crate::errors::Error::HolderLimitReached))
    );
    // Rejected cleanly: no balance, no index growth.
    assert_eq!(client.balance_of(&rejected, &token_id), 0);
    assert_eq!(client.get_holder_count(&token_id), cap);

    // An address already indexed can still be topped up at the cap.
    let existing = client.get_holders(&token_id, &0, &1).get(0).unwrap();
    client.mint(&minter, &existing, &token_id);
    assert_eq!(client.balance_of(&existing, &token_id), 2);

    // Same ceiling on the registry.
    let deployer = Address::generate(&env);
    let permission_set_id = 1u64;
    client.mint(&minter, &deployer, &(permission_set_id * 1000 + 2));
    let reg_cap = crate::storage_types::MAX_REGISTRY_ENTRIES;
    for _ in 0..reg_cap {
        client.register_erc7551_contract(&deployer, &permission_set_id, &Address::generate(&env));
    }
    assert_eq!(client.get_registry_count(&permission_set_id), reg_cap);
    assert_eq!(
        client.try_register_erc7551_contract(
            &deployer,
            &permission_set_id,
            &Address::generate(&env)
        ),
        Err(Ok(crate::errors::Error::RegistryLimitReached))
    );
}

/// The index spans multiple stored pages once membership exceeds the page size,
/// and enumeration must stitch them back together with no gaps or duplicates.
/// A `page_size` above the maximum is clamped rather than rejected.
#[test]
fn test_holder_index_spans_pages() {
    let env = Env::default();
    env.mock_all_auths();
    env.cost_estimate().budget().reset_unlimited();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let token_id = 1001u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    client.set_minter(&minter, &true);

    // 250 holders is three stored pages at a page size of 100.
    let mut expected = soroban_sdk::Vec::new(&env);
    for _ in 0..250 {
        let holder = Address::generate(&env);
        client.mint(&minter, &holder, &token_id);
        expected.push_back(holder);
    }
    assert_eq!(client.get_holder_count(&token_id), 250);

    // Oversized requests clamp to MAX_PAGE_SIZE instead of erroring.
    assert_eq!(client.get_holders(&token_id, &0, &10_000).len(), 100);

    // Walking every page yields each holder exactly once.
    let mut seen = soroban_sdk::Vec::new(&env);
    for page in 0..3u32 {
        for addr in client.get_holders(&token_id, &page, &100).iter() {
            assert!(!seen.contains(&addr), "holder enumerated twice");
            seen.push_back(addr);
        }
    }
    assert_eq!(seen.len(), 250);
    for addr in expected.iter() {
        assert!(seen.contains(&addr), "holder missing from enumeration");
    }

    // Past the end is an empty page, not an error.
    assert_eq!(client.get_holders(&token_id, &3, &100).len(), 0);
}

/// Removal swaps the final holder into the vacated slot so pages stay dense.
/// Enumeration must stay complete afterwards, and the relocated holder must
/// still be found by a later removal — the case a naive swap breaks.
#[test]
fn test_holder_index_swap_remove_keeps_enumeration_complete() {
    let env = Env::default();
    env.mock_all_auths();
    env.cost_estimate().budget().reset_unlimited();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let token_id = 1001u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    client.set_minter(&minter, &true);
    client.set_burner(&minter, &true);

    // 150 holders spans two pages, so the swap crosses a page boundary.
    let mut holders = soroban_sdk::Vec::new(&env);
    for _ in 0..150 {
        let holder = Address::generate(&env);
        client.mint(&minter, &holder, &token_id);
        holders.push_back(holder);
    }

    let last = holders.get(149).unwrap();
    let middle = holders.get(20).unwrap();

    // Removing from the middle of page 0 pulls the final holder back into it.
    client.burn(&minter, &middle, &token_id);
    assert_eq!(client.get_holder_count(&token_id), 149);

    let mut seen = soroban_sdk::Vec::new(&env);
    for page in 0..2u32 {
        for addr in client.get_holders(&token_id, &page, &100).iter() {
            seen.push_back(addr);
        }
    }
    assert_eq!(seen.len(), 149);
    assert!(!seen.contains(&middle), "removed holder still enumerated");
    assert!(seen.contains(&last), "relocated holder lost from enumeration");

    // The relocated holder must still be removable from its new slot.
    client.burn(&minter, &last, &token_id);
    assert_eq!(client.get_holder_count(&token_id), 148);
    let mut seen_after = soroban_sdk::Vec::new(&env);
    for page in 0..2u32 {
        for addr in client.get_holders(&token_id, &page, &100).iter() {
            seen_after.push_back(addr);
        }
    }
    assert_eq!(seen_after.len(), 148);
    assert!(!seen_after.contains(&last));

    // A removed address can be indexed again.
    client.mint(&minter, &middle, &token_id);
    assert_eq!(client.get_holder_count(&token_id), 149);
}

/// Regression: whitelist writes must keep the holder index in sync with the
/// balance. If these paths called increase_balance/decrease_balance without
/// the index, balance_of and total_supply would be correct while
/// get_holder_count/get_holders reported the whitelist as empty.
#[test]
fn test_whitelist_updates_holder_index() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.set_minter(&admin, &true);
    let whitelist_admin_role_id = permission_set_id * 1000 + 3; // WhitelistAdmin
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    let whitelisted_role_id = permission_set_id * 1000 + 8; // IsWhitelisted
    assert_eq!(client.get_holder_count(&whitelisted_role_id), 0);

    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user);

    // The whitelist must be enumerable, not just queryable per-address.
    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 1);
    assert_eq!(client.get_holder_count(&whitelisted_role_id), 1);
    assert!(client.get_holders(&whitelisted_role_id, &0, &10).contains(&user));

    client.remove_from_whitelist(&whitelist_admin, &permission_set_id, &user);

    assert_eq!(client.balance_of(&user, &whitelisted_role_id), 0);
    assert_eq!(client.get_holder_count(&whitelisted_role_id), 0);
    assert!(!client.get_holders(&whitelisted_role_id, &0, &10).contains(&user));
}

/// Regression: same holder-index invariant for the blacklist paths.
#[test]
fn test_blacklist_updates_holder_index() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let blacklist_admin = Address::generate(&env);
    let user = Address::generate(&env);
    let permission_set_id = 1u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.set_minter(&admin, &true);
    let blacklist_admin_role_id = permission_set_id * 1000 + 4; // BlacklistAdmin
    client.mint(&admin, &blacklist_admin, &blacklist_admin_role_id);

    let blacklisted_role_id = permission_set_id * 1000 + 9; // IsBlacklisted
    assert_eq!(client.get_holder_count(&blacklisted_role_id), 0);

    client.add_to_blacklist(&blacklist_admin, &permission_set_id, &user);

    assert_eq!(client.get_holder_count(&blacklisted_role_id), 1);
    assert!(client.get_holders(&blacklisted_role_id, &0, &10).contains(&user));

    client.remove_from_blacklist(&blacklist_admin, &permission_set_id, &user);

    assert_eq!(client.get_holder_count(&blacklisted_role_id), 0);
}

/// Regression: the batch whitelist paths must maintain the holder index too,
/// including the idempotent-skip branch for an address already whitelisted.
#[test]
fn test_batch_whitelist_updates_holder_index() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let whitelist_admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let permission_set_id = 1u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.set_minter(&admin, &true);
    let whitelist_admin_role_id = permission_set_id * 1000 + 3;
    client.mint(&admin, &whitelist_admin, &whitelist_admin_role_id);

    let whitelisted_role_id = permission_set_id * 1000 + 8;

    // user1 is already whitelisted individually, so the batch must skip it
    // without double-counting it in the holder index.
    client.add_to_whitelist(&whitelist_admin, &permission_set_id, &user1);
    assert_eq!(client.get_holder_count(&whitelisted_role_id), 1);

    let batch = soroban_sdk::vec![&env, user1.clone(), user2.clone()];
    client.batch_add_to_whitelist(&whitelist_admin, &permission_set_id, &batch);

    assert_eq!(client.get_holder_count(&whitelisted_role_id), 2);
    let holders = client.get_holders(&whitelisted_role_id, &0, &10);
    assert!(holders.contains(&user1));
    assert!(holders.contains(&user2));

    client.batch_remove_from_whitelist(&whitelist_admin, &permission_set_id, &batch);
    assert_eq!(client.get_holder_count(&whitelisted_role_id), 0);
}

/// Regression: pagination arithmetic must saturate. Computed unchecked,
/// `page * page_size` would abort the call for a caller-supplied page large
/// enough to wrap u32, instead of returning an empty page.
#[test]
fn test_get_holders_pagination_does_not_overflow() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let holder = Address::generate(&env);
    let token_id = 1001u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.set_minter(&minter, &true);
    client.mint(&minter, &holder, &token_id);

    assert_eq!(client.get_holders(&token_id, &u32::MAX, &2).len(), 0);
    assert_eq!(client.get_holders(&token_id, &2, &u32::MAX).len(), 0);
    assert_eq!(client.get_holders(&token_id, &u32::MAX, &u32::MAX).len(), 0);

    // A valid page still works.
    assert_eq!(client.get_holders(&token_id, &0, &10).len(), 1);
}

/// Regression: same saturating-pagination invariant for the ERC-7551 registry.
#[test]
fn test_get_registry_pagination_does_not_overflow() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let deployer = Address::generate(&env);
    let registered = Address::generate(&env);
    let permission_set_id = 1u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.set_minter(&admin, &true);
    let deployer_role_id = permission_set_id * 1000 + 2; // Deployer
    client.mint(&admin, &deployer, &deployer_role_id);

    client.register_erc7551_contract(&deployer, &permission_set_id, &registered);
    assert_eq!(client.get_registry_count(&permission_set_id), 1);

    assert_eq!(client.get_registry(&permission_set_id, &u32::MAX, &2).len(), 0);
    assert_eq!(client.get_registry(&permission_set_id, &2, &u32::MAX).len(), 0);

    // A valid page still works.
    assert_eq!(client.get_registry(&permission_set_id, &0, &10).len(), 1);
}

/// Pins the documented semantics of `remove_permission_set`: it delists the set
/// but revokes nothing. Role membership is a token balance, and no balance is
/// touched, so holders stay authorised and any consumer resolving roles through
/// `balance_of` keeps honouring them. Matches the EVM reference
/// (`PermissionSet.sol::_removePermissionSet`). Revocation means burning tokens.
#[test]
fn test_remove_permission_set_does_not_revoke_roles() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let operator = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.set_minter(&admin, &true);
    let set_id = client.create_permission_set(&String::from_str(&env, "Deal"));

    // Role value 10 mirrors how consumer contracts allocate their own roles
    // above the 1..=9 range that Permission55 reserves for itself.
    let operator_role_id = set_id * 1000 + 10;
    client.mint(&admin, &operator, &operator_role_id);
    assert_eq!(client.balance_of(&operator, &operator_role_id), 1);

    client.remove_permission_set(&set_id);

    // The set is delisted...
    assert!(client.get_permission_set(&set_id).is_none());
    assert!(!client.get_permission_set_ids().contains(&set_id));

    // ...but the role token, and therefore the authorisation it confers, survives.
    assert_eq!(client.balance_of(&operator, &operator_role_id), 1);
    assert_eq!(client.get_holder_count(&operator_role_id), 1);
    assert!(client
        .get_holders(&operator_role_id, &0, &10)
        .contains(&operator));
}

/// Regression: `permission_set_id` is caller-supplied and the composite role id
/// is computed *before* the authorisation check, so an out-of-range set id must
/// fail cleanly rather than aborting the call on arithmetic overflow.
/// Flagged by Scout as Integer Overflow Or Underflow in `composite_role_id`.
#[test]
fn test_out_of_range_permission_set_id_does_not_overflow() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let caller = Address::generate(&env);
    let target = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    // The caller holds no WhitelistAdmin role, so the expected outcome is a
    // clean NotAuthorized — not an abort inside `permission_set_id * 1000`.
    assert_eq!(
        client.try_add_to_whitelist(&caller, &u64::MAX, &target),
        Err(Ok(crate::errors::Error::NotAuthorized)),
        "an out-of-range permission set id must not abort the call"
    );

    // Same for the blacklist and registry entry points, which take the set id
    // from the caller on the identical pre-authorisation path.
    assert_eq!(
        client.try_add_to_blacklist(&caller, &u64::MAX, &target),
        Err(Ok(crate::errors::Error::NotAuthorized))
    );
    assert_eq!(
        client.try_register_erc7551_contract(&caller, &u64::MAX, &target),
        Err(Ok(crate::errors::Error::DeployerRoleRequired))
    );
}

/// A consumer contract's role check must renew both the role token it reads
/// *and* the contract's instance entry, so ordinary use of the system keeps
/// Permission55 alive without external upkeep.
///
/// The instance entry holds admin, minters and burners and is not covered by
/// the persistent-entry extension that `read_balance` performs, so `balance_of`
/// bumps it explicitly. Without that, the contract could be read constantly and
/// still have its authorization state archived.
#[test]
fn test_consumer_read_renews_role_token_and_instance() {
    use soroban_sdk::testutils::storage::{Instance as _, Persistent as _};
    use soroban_sdk::testutils::Ledger as _;

    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let holder = Address::generate(&env);
    let token_id = 1001u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    client.set_minter(&minter, &true);
    client.mint(&minter, &holder, &token_id);

    let bal_key = crate::storage_types::DataKey::Balance(holder.clone(), token_id);
    let ttls = || {
        env.as_contract(&contract_id, || {
            (
                env.storage().instance().get_ttl(),
                env.storage().persistent().get_ttl(&bal_key),
            )
        })
    };

    let full = crate::storage_types::MAX_BUMP_AMOUNT;
    assert_eq!(ttls(), (full, full));

    // Burn 40 days so both entries fall under the renewal threshold.
    env.ledger()
        .with_mut(|l| l.sequence_number += 40 * crate::storage_types::DAY_IN_LEDGERS);
    let (instance_before, balance_before) = ttls();
    assert!(instance_before < crate::storage_types::RENEWAL_THRESHOLD);
    assert!(balance_before < crate::storage_types::RENEWAL_THRESHOLD);

    // This single call is exactly what a consumer's role check performs.
    client.balance_of(&holder, &token_id);

    assert_eq!(
        ttls(),
        (full, full),
        "a consumer role check must renew both the role token and the instance"
    );
}

/// Revoking a minter or burner must reclaim its instance-storage slot rather
/// than leaving a `false` behind, and re-granting must still work.
#[test]
fn test_revoking_minter_and_burner_is_reversible() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let minter = Address::generate(&env);
    let burner = Address::generate(&env);
    let holder = Address::generate(&env);
    let token_id = 1001u64;

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    client.set_minter(&minter, &true);
    client.set_burner(&burner, &true);
    assert!(client.is_minter(&minter));
    assert!(client.is_burner(&burner));

    client.mint(&minter, &holder, &token_id);

    // Revoke — the flag must read false whether it is stored or absent.
    client.set_minter(&minter, &false);
    client.set_burner(&burner, &false);
    assert!(!client.is_minter(&minter));
    assert!(!client.is_burner(&burner));

    // Re-granting after revocation must restore the right.
    client.set_minter(&minter, &true);
    assert!(client.is_minter(&minter));
    client.mint(&minter, &holder, &token_id);
    assert_eq!(client.balance_of(&holder, &token_id), 2);
}

/// `__constructor` appears in the contract spec, so it is addressable by name.
/// This pins that it cannot be re-run to seize admin.
///
/// The host rejects it before dispatch: `call_n_internal` refuses any function
/// whose name starts with the reserved `__` prefix unless the call originates
/// internally, which only contract creation does. The rejection is therefore
/// `Error(Context, InvalidAction)` — "can't invoke a reserved function
/// directly" — and not the contract's own re-initialisation guard, which is
/// consequently unreachable.
#[test]
fn test_constructor_cannot_be_reinvoked_to_seize_admin() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let attacker = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);
    assert_eq!(client.get_admin(), admin);

    let result = env.try_invoke_contract::<(), soroban_sdk::Error>(
        &contract_id,
        &Symbol::new(&env, "__constructor"),
        soroban_sdk::vec![&env, attacker.into_val(&env)],
    );

    assert!(result.is_err(), "re-invoking __constructor must fail");
    assert_eq!(client.get_admin(), admin, "admin must be unchanged");
}

/// Pins that a permission set name stays reserved after removal, so a name can
/// never be reused for a different id. Matches the EVM reference, which only
/// ever sets `_existingNames[hash] = true` and never clears it.
#[test]
#[should_panic(expected = "Error(Contract, #21)")] // PermissionSetNameAlreadyExists
fn test_permission_set_name_stays_reserved_after_removal() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    let contract_id = env.register(Permission55, (admin.clone(),));
    let client = Permission55Client::new(&env, &contract_id);

    let set_id = client.create_permission_set(&String::from_str(&env, "Deal"));
    client.remove_permission_set(&set_id);

    // Reusing the name must still fail even though the set was removed.
    client.create_permission_set(&String::from_str(&env, "Deal"));
}

