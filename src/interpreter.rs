use std::collections::HashMap;

use crate::ast::{Expression, Program, Statement};
use crate::error::PhotonError;

pub struct Interpreter {
    variables: HashMap<String, Expression>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn run(&mut self, program: &Program) -> Result<(), PhotonError> {
        for function in &program.functions {
            if function.name == "main" {
                for statement in &function.body {
                    self.execute(statement)?;
                }

                return Ok(());
            }
        }

        Err(PhotonError::new("Main function not found", 1, 1))
    }

    fn execute(&mut self, statement: &Statement) -> Result<(), PhotonError> {
        match statement {
            Statement::VariableDeclaration { name, value } => {
                let resolved = self.resolve_expression(value)?;
                self.variables.insert(name.clone(), resolved);
            }

            Statement::Print(expression) => {
                let resolved = self.resolve_expression(expression)?;
                self.print_expression(&resolved);
            }
        }

        Ok(())
    }

    fn resolve_expression(
        &self,
        expression: &Expression,
    ) -> Result<Expression, PhotonError> {
        match expression {
            Expression::String(value) => Ok(Expression::String(value.clone())),
            Expression::Integer(value) => Ok(Expression::Integer(*value)),
            Expression::Float(value) => Ok(Expression::Float(*value)),
            Expression::Boolean(value) => Ok(Expression::Boolean(*value)),

            Expression::Variable(name) => {
                self.variables.get(name).cloned().ok_or_else(|| {
                    PhotonError::new(
                        format!("Undefined variable '{}'", name),
                        1,
                        1,
                    )
                })
            }
        }
    }

    fn print_expression(&self, expression: &Expression) {
        match expression {
            Expression::String(value) => println!("{}", value),
            Expression::Integer(value) => println!("{}", value),
            Expression::Float(value) => println!("{}", value),
            Expression::Boolean(value) => println!("{}", value),
            Expression::Variable(_) => unreachable!(),
        }
    }
}
