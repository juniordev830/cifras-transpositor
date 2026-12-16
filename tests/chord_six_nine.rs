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
fn six_nine_remains_an_extension_while_real_bass_transposes() {
    let out = transpose("[C6/9/E]Verso [G/B] [C6/99]\r\n", &["2", "-", "--bemol"]);
    assert!(out.status.success(), "{:?}", out.stderr);
    assert_eq!(out.stdout, b"[D6/9/Gb]Verso [A/Db] [C6/99]\r\n");
}

#[test]
fn chordpro_and_report_accept_six_nine() {
    let music = "{key: C}\n[C6/9]Verso [G6/9/B]fim\n";
    let out = transpose(music, &["2", "-", "--formato=chordpro"]);
    assert!(out.status.success(), "{:?}", out.stderr);
    assert_eq!(out.stdout, b"{key: D}\n[D6/9]Verso [A6/9/C#]fim\n");
    let report = transpose(music, &["2", "-", "--formato=relatorio"]);
    assert!(report.status.success(), "{:?}", report.stderr);
    let report = String::from_utf8(report.stdout).unwrap();
    assert!(report.contains("Ocorrências de acordes: 2"), "{report}");
    assert!(report.contains("D6/9"), "{report}");
}

#[test]
fn minor_six_nine_preserves_quality_and_transposes_real_bass() {
    let music = "[Am6/9/E]Verso [Cmin6/9]fim [Am6/99] [Am6/9/E/B]\n";
    for arguments in [&["2", "-"][..], &["2", "-", "--formato=chordpro"]] {
        let out = transpose(music, arguments);
        assert!(out.status.success(), "{:?}", out.stderr);
        assert_eq!(out.stdout, b"[Bm6/9/F#]Verso [Dmin6/9]fim [Am6/99] [Am6/9/E/B]\n");
    }
    let report = transpose("{key: Am}\n[Am6/9/E]Verso\n", &["0", "-", "--formato=relatorio"]);
    assert!(report.status.success(), "{:?}", report.stderr);
    let report = String::from_utf8(report.stdout).unwrap();
    assert!(report.contains("Ocorrências de acordes: 1"), "{report}");
    assert!(report.contains("Am6/9/E"), "{report}");
}
