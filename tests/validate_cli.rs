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

#[test]
fn invalid_key_diagnostic_does_not_echo_private_metadata() {
    let bad = validate(&[], "{key: RASCUNHO_PRIVADO}\n[C]Texto fictício\n");
    assert_eq!(bad.status.code(), Some(2));
    assert!(bad.stdout.is_empty());
    let error = String::from_utf8(bad.stderr).unwrap();
    assert!(error.contains("Linha 1: tom inválido"), "{error}");
    assert!(!error.contains("RASCUNHO_PRIVADO") && !error.contains("Texto fictício"));
}

#[test]
fn validates_file_without_echoing_multiple_invalid_metadata_or_changing_bytes() {
    let dir = std::env::temp_dir().join(format!("cifras-validacao-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("sintetico.cho");
    let content = "{title: TITULO_PRIVADO}\r\n{key: TOM_PRIVADO}\r\n{capo: CAPO_PRIVADO}\r\n[C]LETRA_PRIVADA\r\n";
    std::fs::write(&file, content).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_cifras-transpositor"))
        .arg("--validar").arg(&file).output().unwrap();
    let after = std::fs::read(&file).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(stderr.contains("Linha 2: tom inválido") && stderr.contains("Linha 3: capotraste"));
    assert!(!stderr.contains("PRIVADO"), "{stderr}");
    assert_eq!(after, content.as_bytes());
}

#[test]
fn section_validation_rejects_crossing_closures_and_accepts_proper_nesting() {
    for (text, line) in [
        ("{soc}\n{sov}\n{eoc}\n{eov}\n", 3),
        ("{sov}\r\n{soc}\r\n{eov}\r\n{eoc}\r\n", 3),
    ] {
        let bad = validate(&["-"], text);
        assert_eq!(bad.status.code(), Some(2));
        assert!(bad.stdout.is_empty());
        assert!(String::from_utf8(bad.stderr).unwrap()
            .contains(&format!("Linha {line}: fechamento fora de ordem")));
    }
    for text in [
        "{soc}\n{sov}\n{eov}\n{eoc}\n",
        "{sov}\n{soc}\n{eoc}\n{eov}\n",
        "{soc}\n{eoc}\n{sov}\n{eov}\n",
    ] {
        assert!(validate(&["-"], text).status.success());
    }
}
