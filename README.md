## Anchor Vault Program

An Anchor program that lets users create per-user vaults, deposit SOL, withdraw SOL, and close their vault. Each user has a PDA-backed vault account and a `UserVault` state account that stores bump seeds.

### How to run and test

#### Running Ts tests
```
surfpool start
anchor test --skip-local-validator
```

#### Running Rust tests
`cargo test`

### Program methods

| Method | Description |
|--------|-------------|
| **`initialize_vault`** | Creates a new vault for the signer: initializes a `UserVault` PDA (seeded by `user_vault` + user pubkey) and a vault system account (seeded by `vault` + user_vault key), and funds the vault with rent-exempt lamports. |
| **`deposit`** | Transfers SOL from the signer to their vault. Requires an existing vault (must call `initialize_vault` first). |
| **`withdraw`** | Transfers SOL from the vault back to the signer. Uses the vault PDA as a signer to authorize the transfer. |
| **`close`** | Closes the vault: transfers all remaining lamports from the vault to the user and closes the `UserVault` account (rent is returned to the user). |

### Capture of tests running

![Tests of the Vault program](./assets/tests_pass.png)