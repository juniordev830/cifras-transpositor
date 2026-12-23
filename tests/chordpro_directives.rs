use std::{io::Write, process::{Command, Output, Stdio}};

fn transpose(input: &str, arguments: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cifras-transpositor"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn chordpro_preserves_unrecognized_directives_with_brackets() {
    let input = "{custom_label: [C] referência}\r\n{k: C}\r\n[C]Verso\r\n{custom_note: [Am]}";
    let output = transpose(input, &["2", "-", "--formato=chordpro"]);
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "{custom_label: [C] referência}\r\n{key: D}\r\n[D]Verso\r\n{custom_note: [Am]}"
    );

    let report = transpose(input, &["2", "-", "--formato=relatorio"]);
    assert!(report.status.success(), "{:?}", report.stderr);
    let report = String::from_utf8(report.stdout).unwrap();
    assert!(report.contains("Acordes encontrados: 1"), "{report}");
}

#[test]
fn html_keeps_unknown_metadata_escaped_and_out_of_chord_markup() {
    let input = "{custom: [C] <ênfase>}\n[C]Verso\n";
    let output = transpose(input, &["2", "-", "--formato=html"]);
    assert!(output.status.success(), "{:?}", output.stderr);
    let html = String::from_utf8(output.stdout).unwrap();
    assert!(html.contains("{custom: [C] &lt;ênfase&gt;}"), "{html}");
    assert_eq!(html.matches("class=\"chord\"").count(), 1, "{html}");
    assert!(html.contains("aria-label=\"Acorde D\""), "{html}");
}

#[test]
fn plain_text_does_not_strip_carriage_returns_outside_the_line_ending() {
    let input = "[C]Verso\r\r\n[C]Outro\n[Am]Fim\r";
    let output = transpose(input, &["2", "-"]);
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(output.stdout, b"[D]Verso\r\r\n[D]Outro\n[Bm]Fim\r");
}

#[test]
fn indented_directives_are_metadata_not_lyrics_in_all_formats() {
    let input = "  {custom_label: [C] referência}  \r\n\t{k: C} \r\n[C]Verso\r\n";
    let chordpro = transpose(input, &["2", "-", "--formato=chordpro"]);
    assert!(chordpro.status.success());
    assert_eq!(String::from_utf8(chordpro.stdout).unwrap(),
        "  {custom_label: [C] referência}  \r\n{key: D}\r\n[D]Verso\r\n");
    let report = transpose(input, &["2", "-", "--formato=relatorio"]);
    let report = String::from_utf8(report.stdout).unwrap();
    assert!(report.contains("Tom: D") && report.contains("Acordes encontrados: 1"), "{report}");
    let html = String::from_utf8(transpose(input, &["2", "-", "--formato=html"]).stdout).unwrap();
    assert_eq!(html.matches("class=\"chord\"").count(), 1, "{html}");
}

#[test]
fn indented_invalid_key_is_rejected_without_echoing_metadata() {
    let result = transpose("  {key: DADO_PRIVADO} \n", &["--validar", "-"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(stderr.contains("Linha 1: tom inválido"));
    assert!(!stderr.contains("DADO_PRIVADO"));
}
