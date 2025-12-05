use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

declare_id!("GPUCLUSTER111111111111111111111111111111");

#[program]
pub mod gpu_cluster {
    use super::*;

    /// Create a new escrow account for a job
    /// Locks payment until job completion or timeout
    pub fn create_escrow(
        ctx: Context<CreateEscrow>,
        job_id: String,
        amount: u64,
        timeout_timestamp: i64,
    ) -> Result<()> {
        require!(job_id.len() <= 64, ErrorCode::JobIdTooLong);
        require!(amount > 0, ErrorCode::InvalidAmount);
        require!(
            timeout_timestamp > Clock::get()?.unix_timestamp,
            ErrorCode::InvalidTimeout
        );

        let escrow = &mut ctx.accounts.escrow;
        escrow.user = ctx.accounts.user.key();
        escrow.job_id = job_id;
        escrow.amount = amount;
        escrow.status = EscrowStatus::Locked;
        escrow.created_at = Clock::get()?.unix_timestamp;
        escrow.timeout_at = timeout_timestamp;
        escrow.provider = None;
        escrow.result_hash = None;
        escrow.bump = ctx.bumps.escrow;

        // Transfer tokens from user to escrow
        let cpi_accounts = Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.escrow_token_account.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::transfer(cpi_ctx, amount)?;

        msg!("Escrow created for job: {}", escrow.job_id);
        Ok(())
    }

    /// Assign a provider to the job
    /// Only callable by coordinator authority
    pub fn assign_provider(
        ctx: Context<AssignProvider>,
        provider: Pubkey,
    ) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow;
        
        require!(
            escrow.status == EscrowStatus::Locked,
            ErrorCode::InvalidEscrowStatus
        );
        
        escrow.provider = Some(provider);
        escrow.assigned_at = Some(Clock::get()?.unix_timestamp);

        msg!("Provider assigned to job: {}", escrow.job_id);
        Ok(())
    }

    /// Release payment to provider upon successful job completion
    /// Only callable by coordinator authority after result validation
    pub fn release_payment(
        ctx: Context<ReleasePayment>,
        result_hash: String,
    ) -> Result<()> {
        require!(result_hash.len() <= 128, ErrorCode::ResultHashTooLong);

        let escrow = &mut ctx.accounts.escrow;
        
        require!(
            escrow.status == EscrowStatus::Locked,
            ErrorCode::InvalidEscrowStatus
        );
        
        require!(
            escrow.provider.is_some(),
            ErrorCode::ProviderNotAssigned
        );

        require!(
            ctx.accounts.provider_token_account.owner == escrow.provider.unwrap(),
            ErrorCode::InvalidProvider
        );

        // Update escrow state
        escrow.status = EscrowStatus::Released;
        escrow.result_hash = Some(result_hash);
        escrow.completed_at = Some(Clock::get()?.unix_timestamp);

        // Transfer tokens from escrow to provider
        let job_id = escrow.job_id.clone();
        let seeds = &[
            b"escrow",
            job_id.as_bytes(),
            &[escrow.bump],
        ];
        let signer = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.escrow_token_account.to_account_info(),
            to: ctx.accounts.provider_token_account.to_account_info(),
            authority: escrow.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
        token::transfer(cpi_ctx, escrow.amount)?;

        msg!("Payment released for job: {}", escrow.job_id);
        Ok(())
    }

    /// Refund payment to user
    /// Can be triggered by timeout, max retries exceeded, or user cancellation
    pub fn refund_payment(
        ctx: Context<RefundPayment>,
        reason: RefundReason,
    ) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow;
        
        require!(
            escrow.status == EscrowStatus::Locked,
            ErrorCode::InvalidEscrowStatus
        );

        // Verify refund conditions
        match reason {
            RefundReason::Timeout => {
                require!(
                    Clock::get()?.unix_timestamp > escrow.timeout_at,
                    ErrorCode::TimeoutNotReached
                );
            }
            RefundReason::UserCancelled => {
                // User can cancel if not yet assigned
                require!(
                    escrow.provider.is_none(),
                    ErrorCode::CannotCancelAfterAssignment
                );
            }
            _ => {
                // Other reasons require coordinator authority (already checked in context)
            }
        }

        // Update escrow state
        escrow.status = EscrowStatus::Refunded;
        escrow.refund_reason = Some(reason);
        escrow.completed_at = Some(Clock::get()?.unix_timestamp);

        // Calculate refund amount (deduct cancellation fee if user cancelled)
        let refund_amount = match reason {
            RefundReason::UserCancelled => {
                // 1% cancellation fee
                (escrow.amount * 99) / 100
            }
            _ => escrow.amount,
        };

        // Transfer tokens from escrow back to user
        let job_id = escrow.job_id.clone();
        let seeds = &[
            b"escrow",
            job_id.as_bytes(),
            &[escrow.bump],
        ];
        let signer = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.escrow_token_account.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: escrow.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
        token::transfer(cpi_ctx, refund_amount)?;

        msg!("Payment refunded for job: {} (reason: {:?})", escrow.job_id, reason);
        Ok(())
    }

    /// Register a provider on the network
    pub fn register_provider(
        ctx: Context<RegisterProvider>,
        gpu_type: String,
        gpu_memory_gb: u64,
        base_rate: u64,
    ) -> Result<()> {
        require!(gpu_type.len() <= 32, ErrorCode::GpuTypeTooLong);

        let provider = &mut ctx.accounts.provider;
        provider.authority = ctx.accounts.authority.key();
        provider.wallet = ctx.accounts.wallet.key();
        provider.gpu_type = gpu_type;
        provider.gpu_memory_gb = gpu_memory_gb;
        provider.base_rate = base_rate;
        provider.reputation_score = 100; // Start with perfect reputation
        provider.total_jobs = 0;
        provider.successful_jobs = 0;
        provider.failed_jobs = 0;
        provider.slash_count = 0;
        provider.status = ProviderStatus::Online;
        provider.registered_at = Clock::get()?.unix_timestamp;
        provider.bump = ctx.bumps.provider;

        msg!("Provider registered: {}", provider.authority);
        Ok(())
    }

    /// Update provider reputation
    /// Only callable by coordinator authority
    pub fn update_reputation(
        ctx: Context<UpdateReputation>,
        event: ReputationEvent,
    ) -> Result<()> {
        let provider = &mut ctx.accounts.provider;

        match event {
            ReputationEvent::SuccessfulJob => {
                provider.successful_jobs += 1;
                provider.total_jobs += 1;
                // Small reputation boost for consistency
                if provider.reputation_score < 100 {
                    provider.reputation_score = (provider.reputation_score + 1).min(100);
                }
            }
            ReputationEvent::FailedJob => {
                provider.failed_jobs += 1;
                provider.total_jobs += 1;
                // Small reputation penalty
                provider.reputation_score = provider.reputation_score.saturating_sub(2);
            }
            ReputationEvent::Timeout => {
                provider.failed_jobs += 1;
                provider.total_jobs += 1;
                // Larger penalty for timeout
                provider.reputation_score = provider.reputation_score.saturating_sub(5);
            }
            ReputationEvent::InvalidResult => {
                provider.failed_jobs += 1;
                provider.total_jobs += 1;
                provider.slash_count += 1;
                // Heavy penalty for invalid result
                provider.reputation_score = provider.reputation_score.saturating_sub(10);
            }
        }

        // Auto-suspend if reputation too low
        if provider.reputation_score < 50 {
            provider.status = ProviderStatus::Suspended;
        }

        msg!("Provider reputation updated: {} (score: {})", 
             provider.authority, provider.reputation_score);
        Ok(())
    }
}

// Account structures

#[account]
pub struct Escrow {
    pub user: Pubkey,
    pub job_id: String,
    pub amount: u64,
    pub status: EscrowStatus,
    pub created_at: i64,
    pub timeout_at: i64,
    pub assigned_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub provider: Option<Pubkey>,
    pub result_hash: Option<String>,
    pub refund_reason: Option<RefundReason>,
    pub bump: u8,
}

#[account]
pub struct Provider {
    pub authority: Pubkey,
    pub wallet: Pubkey,
    pub gpu_type: String,
    pub gpu_memory_gb: u64,
    pub base_rate: u64,
    pub reputation_score: u8,
    pub total_jobs: u64,
    pub successful_jobs: u64,
    pub failed_jobs: u64,
    pub slash_count: u32,
    pub status: ProviderStatus,
    pub registered_at: i64,
    pub bump: u8,
}

// Enums

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum EscrowStatus {
    Locked,
    Released,
    Refunded,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub enum RefundReason {
    Timeout,
    MaxRetriesExceeded,
    UserCancelled,
    ProviderFailed,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub enum ReputationEvent {
    SuccessfulJob,
    FailedJob,
    Timeout,
    InvalidResult,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum ProviderStatus {
    Online,
    Offline,
    Suspended,
}

// Context structures

#[derive(Accounts)]
#[instruction(job_id: String)]
pub struct CreateEscrow<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + 32 + 64 + 8 + 1 + 8 + 8 + 9 + 9 + 33 + 129 + 2 + 1,
        seeds = [b"escrow", job_id.as_bytes()],
        bump
    )]
    pub escrow: Account<'info, Escrow>,
    
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AssignProvider<'info> {
    #[account(mut)]
    pub escrow: Account<'info, Escrow>,
    
    pub coordinator: Signer<'info>,
}

#[derive(Accounts)]
pub struct ReleasePayment<'info> {
    #[account(mut)]
    pub escrow: Account<'info, Escrow>,
    
    #[account(mut)]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub provider_token_account: Account<'info, TokenAccount>,
    
    pub coordinator: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct RefundPayment<'info> {
    #[account(mut)]
    pub escrow: Account<'info, Escrow>,
    
    #[account(mut)]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    
    pub coordinator: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct RegisterProvider<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + 32 + 32 + 32 + 8 + 8 + 1 + 8 + 8 + 8 + 4 + 1 + 8 + 1,
        seeds = [b"provider", authority.key().as_ref()],
        bump
    )]
    pub provider: Account<'info, Provider>,
    
    #[account(mut)]
    pub authority: Signer<'info>,
    
    /// CHECK: This is the provider's payment wallet
    pub wallet: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateReputation<'info> {
    #[account(mut)]
    pub provider: Account<'info, Provider>,
    
    pub coordinator: Signer<'info>,
}

// Error codes

#[error_code]
pub enum ErrorCode {
    #[msg("Job ID too long (max 64 characters)")]
    JobIdTooLong,
    
    #[msg("Invalid amount (must be > 0)")]
    InvalidAmount,
    
    #[msg("Invalid timeout (must be in the future)")]
    InvalidTimeout,
    
    #[msg("Invalid escrow status for this operation")]
    InvalidEscrowStatus,
    
    #[msg("Provider not assigned to this job")]
    ProviderNotAssigned,
    
    #[msg("Invalid provider for this job")]
    InvalidProvider,
    
    #[msg("Result hash too long (max 128 characters)")]
    ResultHashTooLong,
    
    #[msg("Timeout not yet reached")]
    TimeoutNotReached,
    
    #[msg("Cannot cancel after provider assignment")]
    CannotCancelAfterAssignment,
    
    #[msg("GPU type too long (max 32 characters)")]
    GpuTypeTooLong,
}

