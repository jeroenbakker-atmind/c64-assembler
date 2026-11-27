use c64_assembler::{
    builder::{ApplicationBuilder, InstructionBuilder, ModuleBuilder},
    validator::{AssemblerResult, Error, Validator},
};

fn branch_with_padding(padding: usize) -> AssemblerResult<c64_assembler::Application> {
    let mut instructions = InstructionBuilder::default();
    instructions.bne_addr("far");
    for _ in 0..padding {
        instructions.nop();
    }
    instructions.label("far");
    ApplicationBuilder::default()
        .module(ModuleBuilder::default().instructions(instructions.build()).build())
        .build()
}

#[test]
fn relative_branch_within_range_is_valid() -> AssemblerResult<()> {
    let application = branch_with_padding(127)?;
    assert!(application.validate().is_ok());
    Ok(())
}

#[test]
fn relative_branch_outside_range_is_rejected() -> AssemblerResult<()> {
    let application = branch_with_padding(128)?;
    match application.validate() {
        Err(Error::RelativeAddressOutOfRange(label)) => assert_eq!(&label, "far"),
        other => panic!("expected out-of-range branch error, got {other:?}"),
    }
    Ok(())
}
