use lexer::Lexer;

fn main() {
    println!("What do you want to lex?: ");
    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    let mut lexer = Lexer::new(&input);

    let output = lexer.tokenize();

    println!("{:#?}", output);

    let mut parser = parser::Parser::new(output.unwrap());

    println!("{:#?}", parser.parse());
}