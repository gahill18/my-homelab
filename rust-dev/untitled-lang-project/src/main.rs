mod compiler;
mod constructor;
mod parser;

fn main() {
    let tokens = parser::tokens_from_str(&"Hello world!");
    dbg!("{:?}", &tokens);

    let program_state = constructor::ProgramState::state_from_tokens(&tokens);
    dbg!("{:?}", &program_state);

    let compiler = compiler::Compiler::new();
    let compiled_program = compiler.executable_byte_vec_from_ProgramState(program_state);
    dbg!("{:?}", &compiled_program);
}
