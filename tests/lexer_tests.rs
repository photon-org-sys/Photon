use Photon::lexer::Lexer;
use Photon::token::TokenKind;

#[test]
fn test_function_tokens() {
    let mut lexer = Lexer::new("func main()");
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[0].kind, TokenKind::Func);
    assert_eq!(tokens[1].kind, TokenKind::Main);
}

#[test]
fn test_invalid_character() {
    let mut lexer = Lexer::new("@");
    assert!(lexer.tokenize().is_err());
}

#[test]
fn test_string_token() {
    let mut lexer = Lexer::new("\"Hello\"");
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(
        tokens[0].kind,
        TokenKind::String("Hello".to_string())
    );
}

#[test]
fn test_unterminated_string() {
    let mut lexer = Lexer::new("\"Hello");
    assert!(lexer.tokenize().is_err());
}
