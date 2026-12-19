use std::collections::HashMap;

use crate::ast::{Expression, Program, Statement};
use crate::error::PhotonError;

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    String,
    Integer,
    Float,
    Boolean,
    Unknown,
}

pub struct TypeChecker {
    variables: HashMap<String, Type>,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn check(&self, expression: &Expression) -> Type {
        match expression {
            Expression::String(_) => Type::String,
            Expression::Integer(_) => Type::Integer,
            Expression::Float(_) => Type::Float,
            Expression::Boolean(_) => Type::Boolean,

            Expression::Variable(name) => {
                self.variables
                    .get(name)
                    .cloned()
                    .unwrap_or(Type::Unknown)
            }
        }
    }

    pub fn analyze(&mut self, program: &Program) -> Result<(), PhotonError> {
        for function in &program.functions {
            for statement in &function.body {
                match statement {
                    Statement::VariableDeclaration { name, value } => {
                        if self.variables.contains_key(name) {
                            return Err(PhotonError::new(
                                format!("Variable '{}' already declared", name),
                                1,
                                1,
                            ));
                        }

                        let variable_type = self.check(value);

                        if variable_type == Type::Unknown {
                            return Err(PhotonError::new(
                                format!("Unknown variable in declaration '{}'", name),
                                1,
                                1,
                            ));
                        }

                        self.variables.insert(name.clone(), variable_type);
                    }

                    Statement::Print(expression) => {
                        let variable_type = self.check(expression);

                        if variable_type == Type::Unknown {
                            return Err(PhotonError::new(
                                "Undefined variable",
                                1,
                                1,
                            ));
                        }
                    }
                }
            }
        }

        Ok(())
    }
}
