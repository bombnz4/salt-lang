use ariadne::{Label, Report, ReportKind, Source};
use lexer::Lexer;
use span::Span;

fn main() {
    let input = std::env::args()
        .nth(1)
        .unwrap_or_else(|| panic!("Missing file path"));
    let file = std::fs::read(&input).expect("Failed to read file");

    let source = String::from_utf8(file).expect("File is not valid UTF-8");

    let mut lexer = Lexer::new(&source);

    let output = lexer.tokenize();

    println!("{:#?}", output);

    let mut parser = parser::Parser::new(output.unwrap());

    match parser.parse() {
        Ok(parsed) => println!("{:#?}", parsed),

        Err(errors) => {
            let relevant_location = Span::new(
                errors.first().unwrap().span.start(),
                errors.last().unwrap().span.end(),
            );

            let mut report = Report::build(
                ReportKind::Error,
                (
                    input.clone(),
                    relevant_location.start()..relevant_location.end(),
                ),
            )
            .with_message("An error occured while parsing:");

            for err in errors.iter() {
                report = report.with_label(
                    Label::new((input.clone(), err.span.start()..err.span.end()))
                        .with_message(format!("{:?}", err.error)),
                );
            }

            report
                .finish()
                .print((input, Source::from(source)))
                .unwrap();
        }
    };
}
