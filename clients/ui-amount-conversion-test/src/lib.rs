//! Checks token amount conversions using CPI return data.
//!
//! Accounts: mint, token program. Instruction data: `[0]` for an interest-bearing
//! mint after interest accrues, or `[1]` for a scaled mint with multiplier 5.
//! Both cases use 9 decimals and check conversions of 10 whole tokens.

use {
    solana_account_info::{next_account_info, AccountInfo},
    solana_address::Address,
    solana_cpi::{get_return_data, invoke},
    solana_program_error::{ProgramError, ProgramResult},
    spl_token_2022_interface::instruction::{amount_to_ui_amount, ui_amount_to_amount},
};

solana_program_entrypoint::entrypoint!(process_instruction);

fn process_instruction(
    _program_id: &Address,
    accounts: &[AccountInfo],
    input: &[u8],
) -> ProgramResult {
    let scaled = match input {
        [0] => false,
        [1] => true,
        _ => return Err(ProgramError::InvalidInstructionData),
    };
    let account_info_iter = &mut accounts.iter();
    let mint = next_account_info(account_info_iter)?;
    let token_program = next_account_info(account_info_iter)?;
    let test_amount = 10_000_000_000;
    invoke(
        &ui_amount_to_amount(
            token_program.key,
            mint.key,
            if scaled { "50" } else { "10" },
        )?,
        &[mint.clone(), token_program.clone()],
    )?;
    let (return_program, return_data) =
        get_return_data().ok_or(ProgramError::InvalidInstructionData)?;
    let amount = u64::from_le_bytes(
        return_data
            .as_slice()
            .try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?,
    );
    if return_program != *token_program.key
        || (scaled && amount != test_amount)
        || (!scaled && amount >= test_amount)
    {
        return Err(ProgramError::InvalidInstructionData);
    }

    invoke(
        &amount_to_ui_amount(token_program.key, mint.key, test_amount)?,
        &[mint.clone(), token_program.clone()],
    )?;
    let (return_program, return_data) =
        get_return_data().ok_or(ProgramError::InvalidInstructionData)?;
    let ui_amount = core::str::from_utf8(&return_data)
        .map_err(|_| ProgramError::InvalidInstructionData)?
        .parse::<f64>()
        .map_err(|_| ProgramError::InvalidInstructionData)?;
    if return_program != *token_program.key
        || (scaled && ui_amount != 50.0)
        || (!scaled && (ui_amount.is_nan() || ui_amount <= 10.0))
    {
        return Err(ProgramError::InvalidInstructionData);
    }
    Ok(())
}
