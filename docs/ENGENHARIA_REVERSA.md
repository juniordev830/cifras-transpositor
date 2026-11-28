# Engenharia reversa e estudo — Cifras Transpositor

## Objetivo e fluxo

Transposição de acordes e organização de repertório. src/music.rs separa nota, qualidade e baixo de um acorde. src/songbook.rs organiza trechos e diretivas, e src/main.rs trata a sequência da CLI.

**Tecnologias identificadas** · Rust.

**Revisão de referência** · `b089923e1753`.

## Mapa do código

| Caminho | Papel de leitura | Símbolos selecionados |
| --- | --- | --- |
| [src/main.rs](../src/main.rs) | Ponto de leitura para entrada ou composição | `note`, `chord`, `bracketed_line`, `line`, `transpose`, `render`, `run`, `main`, `bom_does_not_hide_first_chord_or_directive` |
| [src/music.rs](../src/music.rs) | Implementação | `Quality`, `label`, `ChordSymbol`, `pitch`, `parse_chord`, `transpose_option`, `name`, `chord_pitches`, `Mode` |
| [src/songbook.rs](../src/songbook.rs) | Implementação | `Segment`, `DirectiveKind`, `canonical`, `Line`, `ending`, `Song`, `split_ending`, `parse_directive`, `push_text` |

## Configuração e referências

Ambiente e dependências: [Cargo.toml](../Cargo.toml).

Referências existentes: [ARQUITETURA.md](../ARQUITETURA.md), [docs/GUIA_DE_VALIDACAO.md](GUIA_DE_VALIDACAO.md).

## Roteiro de estudo e desenvolvimento

1. Comece pelo fluxo descrito acima e localize seus pontos de entrada no mapa. Acompanhe uma entrada válida até a transformação ou a resposta.
2. Abra um teste relacionado ao fluxo e descreva qual regra ele protege. Compare o tratamento esperado para entradas válidas, inválidas e nos limites.
3. Ao adicionar uma regra, determine qual módulo controla o dado e cubra o caso nesse nível. Em seguida, confira o efeito no comando, na API ou na interface de entrada.

**Pergunta de entrevista**

Como manter a extensão e o baixo de um acorde durante uma mudança de tom?

## Testes versionados

Os comandos e versões de runtime usados no CI ficam em [.github/workflows/ci.yml](../.github/workflows/ci.yml).

[Voltar ao README](../README.md).
