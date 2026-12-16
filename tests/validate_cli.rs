use std::{io::Write, process::{Command, Stdio}};

fn validate(args: &[&str], text: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cifras-transpositor"))
        .arg("--validar").args(args).stdin(Stdio::piped())
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(text.as_bytes());
    child.wait_with_output().unwrap()
}

#[test]
fn validates_chordpro_without_printing_lyrics() {
    let good = validate(&["-"], "\u{feff}{key: C}\n[C]Letra fictícia\n");
    assert!(good.status.success(), "{:?}", good);
    assert_eq!(String::from_utf8(good.stdout).unwrap(), "Cifra válida.\n");
    let bad = validate(&[], "{key: Hm}\n{capo: 30}\n[C]Letra fictícia\n");
    assert_eq!(bad.status.code(), Some(2));
    assert!(bad.stdout.is_empty());
    let error = String::from_utf8(bad.stderr).unwrap();
    assert!(error.contains("tom inválido") && error.contains("capotraste"), "{error}");
    assert!(!error.contains("Letra fictícia"));
}

#[test]
fn validates_only_one_source_without_transposition_flags() {
    for args in [&["-", "extra"][..], &["--bemol"][..]] {
        let result = validate(args, "");
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8(result.stderr).unwrap().contains("--validar"));
    }
}

#[test]
fn rejects_unknown_transposition_options_before_reading_a_file() {
    for args in [&["2", "--bemoll"][..], &["2", "ausente.txt", "--formato"][..]] {
        let result = Command::new(env!("CARGO_BIN_EXE_cifras-transpositor"))
            .args(args).output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        let error = String::from_utf8(result.stderr).unwrap();
        assert!(error.contains(&format!("Opção desconhecida: {}", args[args.len() - 1])));
        assert!(error.contains("--help"));
    }
}
