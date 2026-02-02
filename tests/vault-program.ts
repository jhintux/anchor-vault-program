import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { VaultProgram } from "../target/types/vault_program";
import { expect } from "chai";

describe("vault-program", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.vaultProgram as Program<VaultProgram>;
  const user = provider.wallet.publicKey;

  const [userVaultPda, user_vault_bump] =
    anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("user_vault"), user.toBuffer()],
      program.programId
    );

  const [vaultPda, vault_bump] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("vault"), userVaultPda.toBuffer()],
    program.programId
  );

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods
      .initializeVault()
      .accountsStrict({
        user,
        userVault: userVaultPda,
        vault: vaultPda,
        systemProgram: anchor.web3.SystemProgram.programId
      })
      .rpc();

    console.log("Your transaction signature", tx);

    const user_vault_acc = await program.account.userVault.fetch(userVaultPda);
    expect(user_vault_acc.vaultBump).to.equal(vault_bump);
    expect(user_vault_acc.userVaultBump).to.equal(user_vault_bump);

    const vault_balance = await provider.connection.getBalance(vaultPda);
    const rentExempt =
      await provider.connection.getMinimumBalanceForRentExemption(0);
    expect(vault_balance).to.equal(rentExempt);
  });

  it("Deposit SOL into the vault", async () => {
    const depositAmount = 1 * anchor.web3.LAMPORTS_PER_SOL; // 1 SOL

    const initialVaultBalance = await provider.connection.getBalance(vaultPda);
    const initialUserBalance = await provider.connection.getBalance(user);

    await program.methods
      .deposit(new anchor.BN(depositAmount))
      .accountsStrict({
        user: user,
        vault: vaultPda,
        userVault: userVaultPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const finalVaultBalance = await provider.connection.getBalance(vaultPda);
    const finalUserBalance = await provider.connection.getBalance(user);

    expect(finalVaultBalance).to.equal(initialVaultBalance + depositAmount);
    // User balance decreases by amount - fees
    expect(finalUserBalance).to.equal(initialUserBalance - depositAmount - 5000);
  });

  it("Withdraw SOL from the vault", async () => {
    const withdrawAmount = 0.5 * anchor.web3.LAMPORTS_PER_SOL; // 0.5 SOL

    const initialVaultBalance = await provider.connection.getBalance(vaultPda);
    const initialUserBalance = await provider.connection.getBalance(user);

    await program.methods
      .withdraw(new anchor.BN(withdrawAmount))
      .accountsStrict({
        user: user,
        vault: vaultPda,
        userVault: userVaultPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const finalVaultBalance = await provider.connection.getBalance(vaultPda);
    const finalUserBalance = await provider.connection.getBalance(user);

    expect(finalVaultBalance).to.equal(initialVaultBalance - withdrawAmount);
    // User balance increases by amount - fees
    expect(finalUserBalance).to.equal(initialUserBalance + withdrawAmount - 5000);
  });

  it("Close the vault", async () => {
    const initialVaultBalance = await provider.connection.getBalance(vaultPda);
    const initialuserVaultBalance = await provider.connection.getBalance(userVaultPda);
    const initialUserBalance = await provider.connection.getBalance(user);

    await program.methods
      .close()
      .accountsStrict({
        user: user,
        vault: vaultPda,
        userVault: userVaultPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const finalUserBalance = await provider.connection.getBalance(user);

    // Vault should be 0
    expect(await provider.connection.getBalance(vaultPda)).to.equal(0);

    // userVault should be closed (null)
    const userVaultInfo = await provider.connection.getAccountInfo(userVaultPda);
    expect(userVaultInfo).to.be.null;

    // User gets back the remaining balance - fees
    expect(finalUserBalance).to.equal(initialUserBalance + initialVaultBalance + initialuserVaultBalance - 5000);
  });
});
