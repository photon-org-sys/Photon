use Photon::lexer::Lexer;
use Photon::parser::Parser;
use Photon::semantic::SemanticAnalyzer;

#[test]
fn test_main_function_exists() {
    let source = r#"
        func main() {
            pultin("Hello Photon");
        }
    "#;

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    let mut parser = Parser::new(tokens);
    let program = parser.parse().unwrap();

    let analyzer = SemanticAnalyzer::new();

    assert!(analyzer.analyze(&program).is_ok());
}
