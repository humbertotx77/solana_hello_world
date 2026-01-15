use solana_program::{
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    pubkey::Pubkey,
    account_info::AccountInfo,
};

// Punto de entrada obligatorio
entrypoint!(process_instruction);

// Función principal del programa
fn process_instruction(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo],
    _instruction_data: &[u8],
) -> ProgramResult {
    msg!("Hola Mundo desde Solana 🪐");
    Ok(())
}
