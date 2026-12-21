mod music;
mod songbook;

use std::{env, fs::File, io::{self, Read}, process};

const MAX_INPUT_BYTES: usize = 2 * 1024 * 1024;

fn note(input: &str, shift: i32, flats: bool) -> Option<(String, usize)> {
    let (pitch, used) = music::pitch(input)?;
    let shifted = (i32::from(pitch) + shift.rem_euclid(12)).rem_euclid(12) as u8;
    Some((music::name(shifted, flats).to_owned(), used))
}

// The slash in the 6/9 extension is not an inversion separator.
fn chord_parts(tail: &str) -> Option<(&str, Option<&str>)> {
    for extension in ["6/9", "m6/9", "min6/9"] {
        if let Some(rest) = tail.strip_prefix(extension) {
            if rest.is_empty() { return Some((extension, None)); }
            if let Some(bass) = rest.strip_prefix('/') {
                if !bass.contains('/') { return Some((extension, Some(bass))); }
                return None;
            }
        }
    }
    let (suffix, bass) = if let Some((suffix, bass)) = tail.split_once('/') {
        (suffix, Some(bass))
    } else {
        (tail, None)
    };
    if bass.is_some_and(|b| b.contains('/')) { return None; }
    Some((suffix, bass))
}

fn chord(token: &str, shift: i32, flats: bool) -> Option<String> {
    let (name, used) = note(token, shift, flats)?;
    let (suffix, bass) = chord_parts(&token[used..])?;
    // Explicit grammar prevents treating arbitrary words as chords.
    let mut rest = suffix;
    if let Some(s) = ["maj", "min", "dim", "aug", "sus", "add", "m", "°", "ø"].iter().find(|s| rest.starts_with(**s)) {
        rest = &rest[s.len()..];
    }
    // Keep explicit major-seventh spellings without accepting trailing text.
    let major_seventh = matches!(suffix, "7M" | "m7M" | "min7M" | "m(maj7)" | "mMaj7");
    let minor_added = suffix.strip_prefix("madd").or_else(|| suffix.strip_prefix("minadd"))
        .is_some_and(|interval| matches!(interval, "2" | "4" | "6" | "9" | "11" | "13"));
    if !major_seventh && !minor_added && !matches!(suffix, "6/9" | "m6/9" | "min6/9")
        && music::extended_suspension(suffix).is_none()
        && !rest.chars().all(|c| c.is_ascii_digit() || "#b♯♭()+-".contains(c))
    {
        return None;
    }
    let bass = match bass {
        Some(b) => { let (transposed, n) = note(b, shift, flats)?; if n != b.len() { return None; } format!("/{transposed}") },
        None => String::new()
    };
    Some(format!("{name}{suffix}{bass}"))
}

/// Transpose [C#m7/G#] chords embedded in lyrics without touching the lyrics.
fn bracketed_line(input: &str, shift: i32, flats: bool) -> Option<String> {
    let mut output = String::with_capacity(input.len());
    let mut remaining = input;
    let mut changed = false;
    while let Some(open) = remaining.find('[') {
        output.push_str(&remaining[..open]);
        let after_open = &remaining[open + 1..];
        let Some(close) = after_open.find(']') else {
            output.push_str(&remaining[open..]);
            remaining = "";
            break;
        };
        let inside = &after_open[..close];
        match chord(inside, shift, flats) {
            Some(transposed) => {
                output.push('[');
                output.push_str(&transposed);
                output.push(']');
                changed = true;
            }
            None => {
                // Preserve section headings and malformed bracketed text exactly.
                output.push_str(&remaining[open..open + close + 2]);
            }
        }
        remaining = &after_open[close + 1..];
    }
    output.push_str(remaining);
    changed.then_some(output)
}

const MEASURE_MARKERS: [&str; 5] = [":|:", "||", "|:", ":|", "|"];

fn measure_marker_prefix(text: &str) -> Option<&'static str> {
    MEASURE_MARKERS.into_iter().find(|marker| text.starts_with(marker))
}

fn is_measure_marker(token: &str) -> bool {
    MEASURE_MARKERS.contains(&token)
}

// Recognize both spaced and compact barlines without interpreting mixed lyrics.
fn chord_line_tokens(input: &str) -> Option<Vec<&str>> {
    let mut tokens = Vec::new();
    for word in input.split_whitespace() {
        let mut remaining = word;
        while !remaining.is_empty() {
            let end = if let Some(marker) = measure_marker_prefix(remaining) {
                marker.len()
            } else {
                let end = remaining.char_indices().skip(1)
                    .find(|(idx, _)| measure_marker_prefix(&remaining[*idx..]).is_some())
                    .map_or(remaining.len(), |(idx, _)| idx);
                chord(&remaining[..end], 0, false)?;
                end
            };
            tokens.push(&remaining[..end]);
            remaining = &remaining[end..];
        }
    }
    (!tokens.is_empty()).then_some(tokens)
}

fn line(input: &str, shift: i32, flats: bool) -> String {
    // Whole-line ChordPro metadata can contain bracketed text, not chords.
    let trimmed = input.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') {
        return input.to_owned();
    }
    if let Some(transposed) = bracketed_line(input, shift, flats) {
        return transposed;
    }
    let Some(tokens) = chord_line_tokens(input) else {
        return input.to_owned();
    };
    // Keep chord starting columns when there is enough whitespace; never join chords.
    let mut output = String::new();
    let mut input_offset = 0;
    let mut input_column = 0;
    let mut output_column = 0;
    for token in tokens {
        let start = input_offset + input[input_offset..].find(token).unwrap();
        let original_gap = input[input_offset..start].chars().count();
        input_column += original_gap;
        let needed = input_column.saturating_sub(output_column);
        let padding = if original_gap == 0 { 0 } else if output.is_empty() { needed } else { needed.max(1) };
        let rendered = chord(token, shift, flats).unwrap_or_else(|| token.to_owned());
        output.push_str(&" ".repeat(padding));
        output.push_str(&rendered);
        output_column += padding + rendered.chars().count();
        input_column += token.chars().count();
        input_offset = start + token.len();
    }
    output.push_str(&input[input_offset..]);
    output
}

fn transpose(text: &str, shift: i32, flats: bool) -> String {
    text.split_inclusive('\n').map(|part| {
        let (body, ending) = songbook::split_ending(part);
        format!("{}{}", line(body, shift, flats), ending)
    }).collect()
}

fn render(input: &str, shift: i32, flats: bool, format: &str) -> String {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    if format == "texto" {
        return transpose(input, shift, flats);
    }
    let song = songbook::Song::parse(input).transpose(shift, flats);
    match format {
        "chordpro" => song.chordpro(),
        "html" => song.html(),
        "relatorio" => song.report(),
        _ => unreachable!(),
    }
}

fn read_input(reader: impl Read) -> io::Result<String> {
    // Read at most one byte beyond the limit, including on stdin and pipes.
    let mut bytes = Vec::new();
    reader.take((MAX_INPUT_BYTES + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "A entrada excede 2 MiB"));
    }
    String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "A entrada deve ser UTF-8"))
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("Uso: cifras-transpositor SEMITONS [ARQUIVO|-] [--bemol] [--formato=texto|chordpro|html|relatorio]\nSem arquivo, lê stdin. Aceita até 2 MiB em UTF-8. Reconhece linhas de cifras e acordes [C] embutidos na letra.\nFormatos adicionais: ChordPro, HTML escapado e relatório de análise musical.\nUse --validar [ARQUIVO|-] para conferir metadados e estrutura ChordPro.");
        return Ok(());
    }
    if args[0] == "--validar" {
        if args.len() > 2 || args.get(1).is_some_and(|path| path.starts_with("--")) {
            return Err("Uso: --validar [ARQUIVO|-]".into());
        }
        let input = match args.get(1) {
            Some(path) if path != "-" => read_input(File::open(path)?)?,
            _ => read_input(io::stdin().lock())?,
        };
        let song = songbook::Song::parse(input.strip_prefix('\u{feff}').unwrap_or(&input));
        let warnings = song.validate();
        if !warnings.is_empty() {
            return Err(warnings.join("\n").into());
        }
        println!("Cifra válida.");
        return Ok(());
    }
    let shift: i32 = args[0].parse().map_err(|_| "SEMITONS deve ser inteiro")?;
    if let Some(option) = args[1..].iter().find(|arg| {
        arg.starts_with("--") && arg.as_str() != "--bemol" && !arg.starts_with("--formato=")
    }) {
        return Err(format!("Opção desconhecida: {option}. Consulte --help; para arquivos iniciados por --, use ./ARQUIVO.").into());
    }
    let flats = args.iter().any(|a| a == "--bemol");
    let mut formats = args[1..].iter().filter_map(|arg| arg.strip_prefix("--formato="));
    let format = formats.next().unwrap_or("texto");
    if formats.next().is_some() {
        return Err("Informe --formato somente uma vez".into());
    }
    if !["texto", "chordpro", "html", "relatorio"].contains(&format) {
        return Err(format!("Formato inválido: {format}").into());
    }
    let paths: Vec<_> = args[1..].iter()
        .filter(|a| a.as_str() != "--bemol" && !a.starts_with("--formato=")).collect();
    if paths.len() > 1 { return Err("Informe somente um arquivo".into()); }
    let input = match paths.first() {
        Some(p) if p.as_str() != "-" => read_input(File::open(p)?)?,
        _ => read_input(io::stdin().lock())?,
    };
    print!("{}", render(&input, shift, flats, format));
    Ok(())
}
fn main() { if let Err(error) = run() { eprintln!("Erro: {error}"); process::exit(2); } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_input_counts_bytes_and_stops_at_first_byte_over_limit() {
        let exact = "á".repeat(MAX_INPUT_BYTES / 2);
        assert_eq!(read_input(exact.as_bytes()).unwrap(), exact);

        let oversized = vec![b'a'; MAX_INPUT_BYTES * 2];
        let mut input = io::Cursor::new(oversized);
        let failure = read_input(&mut input).unwrap_err();
        assert_eq!(failure.kind(), io::ErrorKind::InvalidData);
        assert_eq!(failure.to_string(), "A entrada excede 2 MiB");
        assert_eq!(input.position(), (MAX_INPUT_BYTES + 1) as u64);
    }

    #[test]
    fn bounded_input_rejects_invalid_utf8_and_preserves_bom_for_renderer() {
        let failure = read_input(&[b'C', 0xff][..]).unwrap_err();
        assert_eq!(failure.to_string(), "A entrada deve ser UTF-8");
        assert_eq!(read_input("\u{feff}C\r\n".as_bytes()).unwrap(), "\u{feff}C\r\n");
    }

    #[test]
    fn bom_does_not_hide_first_chord_or_directive() {
        assert_eq!(render("\u{feff}C  F\r\n", 2, false, "texto"), "D  G\r\n");
        let chordpro = "\u{feff}{title: Noite}\r\n{key: C}\r\n[C]Verso\r\n";
        assert_eq!(
            render(chordpro, 2, false, "chordpro"),
            "{title: Noite}\r\n{key: D}\r\n[D]Verso\r\n"
        );
        assert!(render(chordpro, 2, false, "html").contains("<h1>Noite</h1>"));
        assert!(render(chordpro, 2, false, "relatorio").contains("D"));
    }

    #[test] fn slash_and_negative() { assert_eq!(chord("C#m7/G#",-2,false).unwrap(),"Bm7/F#"); }
    #[test] fn enharmonic_and_overflow() { assert_eq!(chord("B#",i32::MAX,true).unwrap(),"G"); assert_eq!(chord("Cb",1,false).unwrap(),"C"); }
    #[test] fn preserve_lyrics_and_columns() { assert_eq!(transpose("C    G/B   Am\nA vida segue\n",2,false),"D    A/C#  Bm\nA vida segue\n"); }
    #[test] fn flat_output_and_crlf() { assert_eq!(transpose("C  F\r\n",1,true),"Db Gb\r\n"); }
    #[test] fn preserves_alterations_in_text_and_chordpro() {
        assert_eq!(transpose("[C7(♭9)]Letra [F♯m7♭5]\n", 2, false), "[D7(♭9)]Letra [G#m7♭5]\n");
        let song = songbook::Song::parse("[Bø7]Letra [D°7]\n");
        assert_eq!(song.transpose(2, false).chordpro(), "[C#ø7]Letra [E°7]\n");
    }
    #[test] fn transposes_unicode_accidentals_in_text_and_chordpro() {
        assert_eq!(transpose("C♯m7/G♯   B♭\n", -2, false), "Bm7/F#    G#\n");
        assert_eq!(transpose("[B♭]Verso [F♯/A♯]\n", 1, true), "[B]Verso [G/B]\n");
        let song = songbook::Song::parse("{key: B♭m}\n[B♭m]Verso\n");
        assert_eq!(song.transpose(2, true).chordpro(), "{key: Cm}\n[Cm]Verso\n");
    }
    #[test] fn transpose_inline_lyrics_and_bass_chords() {
        assert_eq!(
            transpose("[Am]Cantarei [G/B]com alegria\n", 2, false),
            "[Bm]Cantarei [A/C#]com alegria\n"
        );
    }
    #[test] fn preserve_headings_unmatched_brackets_and_crlf() {
        assert_eq!(
            transpose("[Refrão]\r\n[Am]Eu canto [F]sempre\r\n[sem fechamento\n", -2, true),
            "[Refrão]\r\n[Gm]Eu canto [Eb]sempre\r\n[sem fechamento\n"
        );
    }
    #[test] fn valid_inline_chord_does_not_modify_surrounding_words() {
        assert_eq!(
            transpose("Acordes [C] e [???] e texto\n", 2, false),
            "Acordes [D] e [???] e texto\n"
        );
    }
    #[test]
    fn plain_text_preserves_chordpro_directives_with_brackets() {
        let input = "{title: Estudo [C]}\r\n  {custom: [F]}  \r\n[C]Verso";
        assert_eq!(
            transpose(input, 2, false),
            "{title: Estudo [C]}\r\n  {custom: [F]}  \r\n[D]Verso"
        );
    }

    #[test] fn reject_ambiguous_words() { assert!(chord("Deus",2,false).is_none()); assert_eq!(transpose("Canta ao Senhor",2,false),"Canta ao Senhor"); }
}
