use Photon::ast::Expression;
use Photon::type_checker::{Type, TypeChecker};

#[test]
fn test_string_type() {
    let expression = Expression::String("Hello".to_string());
    let checker = TypeChecker::new();

    assert_eq!(checker.check(&expression), Type::String);
}

#[test]
fn test_integer_type() {
    let expression = Expression::Integer(100);
    let checker = TypeChecker::new();

    assert_eq!(checker.check(&expression), Type::Integer);
}

#[test]
fn test_float_type() {
    let expression = Expression::Float(10.5);
    let checker = TypeChecker::new();

    assert_eq!(checker.check(&expression), Type::Float);
}

#[test]
fn test_boolean_type() {
    let expression = Expression::Boolean(true);
    let checker = TypeChecker::new();

    assert_eq!(checker.check(&expression), Type::Boolean);
}
