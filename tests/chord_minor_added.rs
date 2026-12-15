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
fn minor_added_intervals_transpose_without_treating_words_as_chords() {
    let input = "[Cmadd9/Eb]Verso [Gminadd11] fim [Cmadd] [Cmadd9x]\r\n";
    for format in ["--formato=texto", "--formato=chordpro"] {
        let out = transpose(input, &["2", "-", "--bemol", format]);
        assert!(out.status.success(), "{:?}", out.stderr);
        assert_eq!(out.stdout, b"[Dmadd9/F]Verso [Aminadd11] fim [Cmadd] [Cmadd9x]\r\n");
    }
    let out = transpose("[Cmadd9]Canto [Gminadd11]fim\n", &["2", "-", "--formato=relatorio"]);
    assert!(out.status.success(), "{:?}", out.stderr);
    let report = String::from_utf8(out.stdout).unwrap();
    assert!(report.contains("Ocorrências de acordes: 2"), "{report}");
    assert!(report.contains("Dmadd9"), "{report}");
}
