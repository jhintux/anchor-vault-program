use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

declare_id!("j6poXqqQ5hct2yqigUWr5qnXK7uDrbNLPVhPv4v4mnx");

#[program]
pub mod vault_program {
    use super::*;

    pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()> {
        ctx.accounts.initialize_vault(&ctx.bumps)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        ctx.accounts.deposit(amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        ctx.accounts.withdraw(amount)
    }

    pub fn close(ctx: Context<Close>) -> Result<()> {
        ctx.accounts.close()
    }
}

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(
        init,
        seeds = [b"user_vault", user.key().as_ref()],
        bump,
        space = UserVault::DISCRIMINATOR.len() + UserVault::INIT_SPACE,
        payer = user
    )]
    user_vault: Account<'info, UserVault>,
    #[account(
        mut,
        seeds = [b"vault", user_vault.key().as_ref()],
        bump
    )]
    vault: SystemAccount<'info>,
    #[account(mut)]
    user: Signer<'info>,
    system_program: Program<'info, System>,
}

impl<'info> InitializeVault<'info> {
    pub fn initialize_vault(&mut self, bumps: &InitializeVaultBumps) -> Result<()> {
        let rent_exempt = Rent::get()?.minimum_balance(self.vault.to_account_info().data_len());

        let cpi_context = CpiContext::new(
            self.system_program.to_account_info(),
            Transfer {
                from: self.user.to_account_info(),
                to: self.vault.to_account_info(),
            },
        );

        transfer(cpi_context, rent_exempt)?;

        self.user_vault.vault_bump = bumps.vault;
        self.user_vault.user_vault_bump = bumps.user_vault;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        seeds = [b"user_vault", user.key().as_ref()],
        bump = user_vault.user_vault_bump,
    )]
    user_vault: Account<'info, UserVault>,
    #[account(
        mut,
        seeds = [b"vault", user_vault.key().as_ref()],
        bump = user_vault.vault_bump
    )]
    vault: SystemAccount<'info>,
    #[account(mut)]
    user: Signer<'info>,
    system_program: Program<'info, System>,
}

impl<'info> Deposit<'info> {
    pub fn deposit(&mut self, amount: u64) -> Result<()> {
        let cpi_context = CpiContext::new(
            self.system_program.to_account_info(),
            Transfer {
                from: self.user.to_account_info(),
                to: self.vault.to_account_info(),
            },
        );

        transfer(cpi_context, amount)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        seeds = [b"user_vault", user.key().as_ref()],
        bump = user_vault.user_vault_bump,
    )]
    user_vault: Account<'info, UserVault>,
    #[account(
        mut,
        seeds = [b"vault", user_vault.key().as_ref()],
        bump = user_vault.vault_bump
    )]
    vault: SystemAccount<'info>,
    #[account(mut)]
    user: Signer<'info>,
    system_program: Program<'info, System>,
}

impl<'info> Withdraw<'info> {
    pub fn withdraw(&mut self, amount: u64) -> Result<()> {
        let user_vault_key = &self.user_vault.key();
        let vault_bump = self.user_vault.vault_bump;

        let seeds = &[b"vault", user_vault_key.as_ref(), &[vault_bump]];
        let signer_seeds = &[&seeds[..]];
        let cpi_context = CpiContext::new_with_signer(
            self.system_program.to_account_info(),
            Transfer {
                from: self.vault.to_account_info(),
                to: self.user.to_account_info(),
            },
            signer_seeds,
        );

        transfer(cpi_context, amount)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(
        mut,
        seeds = [b"user_vault", user.key().as_ref()],
        bump = user_vault.user_vault_bump,
        close = user
    )]
    user_vault: Account<'info, UserVault>,
    #[account(
        mut,
        seeds = [b"vault", user_vault.key().as_ref()],
        bump = user_vault.vault_bump,
    )]
    vault: SystemAccount<'info>,
    #[account(mut)]
    user: Signer<'info>,
    system_program: Program<'info, System>,
}

impl<'info> Close<'info> {
    pub fn close(&mut self) -> Result<()> {
        let user_vault_key = &self.user_vault.key();
        let vault_bump = self.user_vault.vault_bump;
        let seeds = &[b"vault", user_vault_key.as_ref(), &[vault_bump]];
        let signer_seeds = &[&seeds[..]];

        let cpi_context = CpiContext::new_with_signer(
            self.system_program.to_account_info(),
            Transfer {
                from: self.vault.to_account_info(),
                to: self.user.to_account_info(),
            },
            signer_seeds,
        );

        transfer(cpi_context, self.vault.lamports())?;

        Ok(())
    }
}

#[derive(InitSpace)]
#[account]
pub struct UserVault {
    vault_bump: u8,
    user_vault_bump: u8,
}
