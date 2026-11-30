use crate::constructor::*;

#[derive(Debug)]
pub struct Compiler {}
impl Compiler {
    pub fn new() -> Self {
        return Compiler {};
    }

    pub fn executable_byte_vec_from_ProgramState(self, ps: ProgramState) -> Vec<u8> {
        todo!("Return executable byte vector from ProgramState");
        return Vec::new();
    }
}
