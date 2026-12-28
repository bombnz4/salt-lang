use analyzer::Analyzer;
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

    let mut parser = parser::Parser::new(output.as_ref().unwrap().to_vec());

    let parsed = match parser.parse() {
        Ok(parsed) => parsed,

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

            panic!()
        }
    };

    let mut analyzer = Analyzer::new(&parsed);

    analyzer.collect_types();

    if analyzer.errors.len() > 0 {
        let relevant_location = Span::new(
            output.as_ref().unwrap().get(analyzer.errors.first().unwrap().span.start()).and_then(|e| Some(e.span.start())).unwrap_or(analyzer.errors.first().unwrap().span.start()),
            output.as_ref().unwrap().get(analyzer.errors.last().unwrap().span.end()).and_then(|e| Some(e.span.end())).unwrap_or(analyzer.errors.last().unwrap().span.end()),
        );

        let mut report = Report::build(
            ReportKind::Error,
            (
                input.clone(),
                relevant_location.start()..relevant_location.end(),
            ),
        )
        .with_message("An error occured while parsing:");

        //err.span.start()

        for err in analyzer.errors.iter() {
            report = report.with_label(
                Label::new((
                    input.clone(),
                    output.as_ref().unwrap().get(err.span.start()).and_then(|e| Some(e.span.start())).unwrap_or(err.span.start())
                        ..output.as_ref().unwrap().get(err.span.end()).and_then(|e| Some(e.span.start())).unwrap_or(err.span.end()),
                ))
                .with_message(format!("{:?}", err.error)),
            );
        }

        report
            .finish()
            .print((input, Source::from(source)))
            .unwrap();

        panic!()
    }
}
