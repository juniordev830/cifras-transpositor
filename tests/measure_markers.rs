use std::{io::Write, process::{Command, Output, Stdio}};

fn transpose(input: &str, format: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cifras-transpositor"))
        .args(["2", "-", format])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn text_and_chordpro_transpose_the_measure_without_moving_repeat_markers() {
    let input = "|: C   G/B :|: Am   F ||\r\nC |: frase de teste :|\r\n";
    let expected = "|: D   A/C# :|: Bm  G ||\r\nC |: frase de teste :|\r\n";
    for format in ["--formato=texto", "--formato=chordpro"] {
        let out = transpose(input, format);
        assert!(out.status.success(), "{:?}", out.stderr);
        assert_eq!(String::from_utf8(out.stdout).unwrap(), expected);
    }
}

#[test]
fn report_counts_chords_but_not_bars_or_repeats() {
    let out = transpose("{key: C}\n|: C F | G :|\n|| :|:\n", "--formato=relatorio");
    assert!(out.status.success(), "{:?}", out.stderr);
    let report = String::from_utf8(out.stdout).unwrap();
    assert!(report.contains("Ocorrências de acordes: 3"), "{report}");
    assert!(report.contains("Acordes distintos: 3"), "{report}");
}

#[test]
fn transposes_compact_measures_without_inserting_spaces_around_bars() {
    let input = "|:C G/B|Am F:|\r\n||C7(♭9):|:D|\r\nC| frase inventada |\r\n";
    let expected = "|:D A/C#|Bm G:|\r\n||D7(♭9):|:E|\r\nC| frase inventada |\r\n";
    for format in ["--formato=texto", "--formato=chordpro"] {
        let out = transpose(input, format);
        assert!(out.status.success(), "{:?}", out.stderr);
        assert_eq!(String::from_utf8(out.stdout).unwrap(), expected);
    }
}

#[test]
fn report_counts_compact_measures_without_counting_lyric_words_or_bars() {
    let out = transpose("{key: C}\n|:C F|G:|\nC| frase inventada |\n", "--formato=relatorio");
    assert!(out.status.success(), "{:?}", out.stderr);
    let report = String::from_utf8(out.stdout).unwrap();
    assert!(report.contains("Ocorrências de acordes: 3"), "{report}");
    assert!(report.contains("Acordes distintos: 3"), "{report}");
}
