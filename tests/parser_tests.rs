use Photon::lexer::Lexer;
use Photon::parser::Parser;
use Photon::ast::{Expression, Statement};

#[test]
fn test_parse_main_function() {
    let source = r#"
        func main() {
            pultin("Hello Photon");
        }
    "#;

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    let mut parser = Parser::new(tokens);
    let program = parser.parse().unwrap();

    assert_eq!(program.functions.len(), 1);
    assert_eq!(program.functions[0].name, "main");

    assert_eq!(
        program.functions[0].body[0],
        Statement::Print(
            Expression::String("Hello Photon".to_string())
        )
    );
}
