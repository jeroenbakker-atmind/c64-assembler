//! Check if all relative jumps are reachable from their instruction.

use crate::{
    memory::{address_mode::AddressMode, Address},
    Application, Instructions,
};

use super::{AssemblerResult, Error};

pub fn validate_relative_addressing(application: &Application) -> AssemblerResult<()> {
    let mut current_address = application.entry_point;
    for module in &application.modules {
        validate_instructions(application, &module.instructions, &mut current_address)?;
        for function in &module.functions {
            validate_instructions(application, &function.instructions, &mut current_address)?;
        }
    }
    Ok(())
}

fn validate_instructions(
    application: &Application,
    instructions: &Instructions,
    current_address: &mut Address,
) -> AssemblerResult<()> {
    for instruction in &instructions.instructions {
        let instruction_size = instruction.byte_size(application)?;
        if let AddressMode::Relative(address_reference) = &instruction.address_mode {
            let next_instruction = *current_address + instruction_size;
            let target = application.address(address_reference);
            let offset = target as i32 - next_instruction as i32;
            if !(-128..=127).contains(&offset) {
                return Err(Error::RelativeAddressOutOfRange(address_reference.name.clone()));
            }
        }
        *current_address += instruction_size;
    }
    Ok(())
}
