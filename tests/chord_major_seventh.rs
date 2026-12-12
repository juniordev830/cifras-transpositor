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
fn transposes_major_seventh_spelling_with_a_slash_bass() {
    let out = transpose("[C7M/E]Verso [Am7M]fim [C7Mtexto]\r\n", &["2", "-", "--bemol"]);
    assert!(out.status.success(), "{:?}", out.stderr);
    assert_eq!(out.stdout, b"[D7M/Gb]Verso [Bm7M]fim [C7Mtexto]\r\n");
}

#[test]
fn includes_major_seventh_in_chordpro_and_harmonic_analysis() {
    let input = "{key: C}\n[C7M]Verso [Am7M/E]fim\n";
    let chordpro = transpose(input, &["2", "-", "--formato=chordpro"]);
    assert!(chordpro.status.success(), "{:?}", chordpro.stderr);
    assert_eq!(chordpro.stdout, b"{key: D}\n[D7M]Verso [Bm7M/F#]fim\n");

    let report = transpose(input, &["0", "-", "--formato=relatorio"]);
    assert!(report.status.success(), "{:?}", report.stderr);
    let report = String::from_utf8(report.stdout).unwrap();
    for fragment in ["Acordes encontrados: 2", "C7M: 1", "Am7M/E: 1", "maior: 1", "menor: 1"] {
        assert!(report.contains(fragment), "{report}");
    }
}
