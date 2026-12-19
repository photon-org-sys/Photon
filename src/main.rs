use std::env;
use std::fs;
use std::process;

use Photon::type_checker::TypeChecker;
use Photon::lexer::Lexer;
use Photon::parser::Parser;
use Photon::semantic::SemanticAnalyzer;
use Photon::interpreter::Interpreter;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: photon <file.ph>");
        process::exit(1);
    }

    let filename = &args[1];

    let source = match fs::read_to_string(filename) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("Failed to read file: {}", error);
            process::exit(1);
        }
    };

    // Step 1: Lexer
    let mut lexer = Lexer::new(&source);

    let tokens = match lexer.tokenize() {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    // Step 2: Parser
    let mut parser = Parser::new(tokens);

    let program = match parser.parse() {
        Ok(program) => program,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    // Step 3: Semantic Analysis
    let analyzer = SemanticAnalyzer::new();

    if let Err(error) = analyzer.analyze(&program) {
        eprintln!("{}", error);
        process::exit(1);
    }
    
    let mut type_checker = TypeChecker::new();

    if let Err(error) = type_checker.analyze(&program) {
        eprintln!("{}", error);
        process::exit(1);
    }
    
    // Step 4: Interpreter
    let mut interpreter = Interpreter::new();

    if let Err(error) = interpreter.run(&program) {
        eprintln!("{}", error);
        process::exit(1);
    }
}
