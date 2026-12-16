use php_om::program::{parse, token_spans, execute_program, Mode, Fault, TokenSpan};
#[test]
fn utf8_spans() {
    let s = "<?php echo 'ä';";
    let spans = token_spans(s, Mode::PhpSubset).unwrap();
    assert_eq!(spans.iter().map(|t| &s[t.start..t.end]).collect::<Vec<_>>(), vec!["echo", "'ä'", ";", ""]);
    assert_eq!(spans.last(), Some(&TokenSpan { start: s.len(), end: s.len() }));
}
#[test]
fn precedence_and_rejection() {
    assert_eq!(execute_program("<?php echo 2+3*4;", Mode::PhpSubset), Ok("14".into()));
    assert_eq!(parse("<?php echo 1", Mode::PhpSubset), Err(Fault::Syntax));
    assert_eq!(parse("<?php echo 1; @", Mode::PhpSubset), Err(Fault::Syntax));
}
