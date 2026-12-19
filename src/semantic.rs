use crate::ast::Program;
use crate::error::PhotonError;

pub struct SemanticAnalyzer;

impl SemanticAnalyzer {
    pub fn new() -> Self {
        Self
    }

    pub fn analyze(&self, program: &Program) -> Result<(), PhotonError> {
        let mut main_found = false;

        for function in &program.functions {
            if function.name == "main" {
                if main_found {
                    return Err(PhotonError::new(
                        "Duplicate main function",
                        1,
                        1,
                    ));
                }

                main_found = true;
            }
        }

        if !main_found {
            return Err(PhotonError::new(
                "Main function not found",
                1,
                1,
            ));
        }

        Ok(())
    }
}
