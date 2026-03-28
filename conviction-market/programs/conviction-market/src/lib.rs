use anchor_lang::prelude::*;

declare_id!("BPkCAwTEsg3GQ44RATkiZLWx5GT7kqsw2zuBiY4UuWcr");

#[program]
pub mod conviction_market {
    use super::*;

    pub fn create_market(
        ctx: Context<CreateMarket>,
        question: String,
        resolution_time: i64,
    ) -> Result<()> {
        let market = &mut ctx.accounts.market;
        market.question          = question;
        market.creator           = ctx.accounts.creator.key();
        market.resolution_time   = resolution_time;
        market.total_stake       = 0;
        market.total_weight      = 0;
        market.weighted_prob_sum = 0;
        market.aggregate_prob    = 50;
        market.resolved          = false;
        market.outcome           = false;
        market.total_winner_weight = 0;
        market.bump              = ctx.bumps.market;
        Ok(())
    }

    pub fn submit_position(
        ctx: Context<SubmitPosition>,
        probability: u8,
        conviction: u8,
        stake_lamports: u64,
    ) -> Result<()> {
        require!(probability >= 1 && probability <= 99, ConvictionError::InvalidProbability);
        require!(conviction >= 1 && conviction <= 10,  ConvictionError::InvalidConviction);
        require!(stake_lamports >= 1_000_000,          ConvictionError::StakeTooSmall);

        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.user.to_account_info(),
                    to:   ctx.accounts.escrow.to_account_info(),
                },
            ),
            stake_lamports,
        )?;

        let position            = &mut ctx.accounts.position;
        position.user           = ctx.accounts.user.key();
        position.market         = ctx.accounts.market.key();
        position.probability    = probability;
        position.stake_lamports = stake_lamports;
        position.conviction     = conviction;
        position.accuracy_score = 50;
        position.claimed        = false;
        position.bump           = ctx.bumps.position;

        let market = &mut ctx.accounts.market;
        let weight = (stake_lamports / 1_000_000)
            .saturating_mul(conviction as u64)
            .saturating_mul(position.accuracy_score as u64);

        market.total_weight      = market.total_weight.saturating_add(weight);
        market.weighted_prob_sum = market.weighted_prob_sum
            .saturating_add(weight.saturating_mul(probability as u64));
        market.total_stake       = market.total_stake.saturating_add(stake_lamports);

        if market.total_weight > 0 {
            market.aggregate_prob = (market.weighted_prob_sum / market.total_weight) as u8;
        }
        Ok(())
    }

    pub fn resolve_market(
        ctx: Context<ResolveMarket>,
        outcome: bool,
    ) -> Result<()> {
        let market = &mut ctx.accounts.market;
        require!(!market.resolved, ConvictionError::AlreadyResolved);
        require!(ctx.accounts.creator.key() == market.creator, ConvictionError::Unauthorized);
        market.resolved = true;
        market.outcome  = outcome;
        Ok(())
    }

    pub fn claim_payout(ctx: Context<ClaimPayout>) -> Result<()> {
        let market   = &ctx.accounts.market;
        let position = &mut ctx.accounts.position;

        require!(market.resolved,   ConvictionError::NotResolved);
        require!(!position.claimed, ConvictionError::AlreadyClaimed);

        let won = if market.outcome {
            position.probability >= 50
        } else {
            position.probability < 50
        };

        position.claimed = true;

        if won {
            let weight = (position.stake_lamports / 1_000_000)
                .saturating_mul(position.conviction as u64)
                .saturating_mul(position.accuracy_score as u64);

            let payout = if market.total_winner_weight > 0 {
                (market.total_stake as u128)
                    .saturating_mul(weight as u128)
                    .checked_div(market.total_winner_weight as u128)
                    .unwrap_or(0) as u64
            } else {
                position.stake_lamports
            };

            **ctx.accounts.escrow.try_borrow_mut_lamports()? -= payout;
            **ctx.accounts.user.try_borrow_mut_lamports()?   += payout;
        }
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(question: String)]
pub struct CreateMarket<'info> {
    #[account(
        init,
        payer  = creator,
        space  = 8 + Market::SIZE,
        seeds  = [b"market", creator.key().as_ref(), &question.as_bytes()[..question.len().min(32)]],
        bump
    )]
    pub market: Account<'info, Market>,

    /// CHECK: escrow PDA to hold funds
    #[account(
        mut,
        seeds = [b"escrow", market.key().as_ref()],
        bump
    )]
    pub escrow: UncheckedAccount<'info>,

    #[account(mut)]
    pub creator: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SubmitPosition<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,

    #[account(
        init,
        payer = user,
        space = 8 + Position::SIZE,
        seeds = [b"position", market.key().as_ref(), user.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,

    /// CHECK: escrow PDA to hold funds
    #[account(
        mut,
        seeds = [b"escrow", market.key().as_ref()],
        bump
    )]
    pub escrow: UncheckedAccount<'info>,

    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ResolveMarket<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
    pub creator: Signer<'info>,
}

#[derive(Accounts)]
pub struct ClaimPayout<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,

    #[account(mut, has_one = user)]
    pub position: Account<'info, Position>,

    /// CHECK: escrow PDA to hold funds
    #[account(
        mut,
        seeds = [b"escrow", market.key().as_ref()],
        bump
    )]
    pub escrow: UncheckedAccount<'info>,

    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Market {
    pub question:            String,
    pub creator:             Pubkey,
    pub resolution_time:     i64,
    pub total_stake:         u64,
    pub total_weight:        u64,
    pub weighted_prob_sum:   u64,
    pub aggregate_prob:      u8,
    pub resolved:            bool,
    pub outcome:             bool,
    pub total_winner_weight: u64,
    pub bump:                u8,
}

impl Market {
    pub const SIZE: usize = 4 + 200 + 32 + 8 + 8 + 8 + 8 + 1 + 1 + 1 + 8 + 1;
}

#[account]
pub struct Position {
    pub user:             Pubkey,
    pub market:           Pubkey,
    pub probability:      u8,
    pub stake_lamports:   u64,
    pub conviction:       u8,
    pub accuracy_score:   u8,
    pub claimed:          bool,
    pub bump:             u8,
}

impl Position {
    pub const SIZE: usize = 32 + 32 + 1 + 8 + 1 + 1 + 1 + 1;
}

#[error_code]
pub enum ConvictionError {
    #[msg("Probability must be between 1 and 99")]
    InvalidProbability,
    #[msg("Conviction must be between 1 and 10")]
    InvalidConviction,
    #[msg("Minimum stake is 0.001 SOL")]
    StakeTooSmall,
    #[msg("Market already resolved")]
    AlreadyResolved,
    #[msg("Market not resolved yet")]
    NotResolved,
    #[msg("Payout already claimed")]
    AlreadyClaimed,
    #[msg("Only the market creator can resolve")]
    Unauthorized,
}
