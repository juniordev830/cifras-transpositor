# Arquitetura implementada — Cifras Transpositor

## Objetivo e stack
CLI Rust sem dependências externas, validada no CI com Rust 1.85.0. O manifesto declara 1.70 como versão mínima. Transpõe cifras por semitons, preserva
letras e disponibiliza texto, ChordPro, HTML estático e relatório musical.
Não é um editor gráfico ou reprodutor musical.

## Responsabilidades

| Componente | Responsabilidade |
| --- | --- |
| [src/main.rs](src/main.rs) | Argumentos, leitura UTF-8 limitada, reconhecimento de linhas de cifras, transposição e seleção de formato |
| [src/songbook.rs](src/songbook.rs) | Diretivas, segmentos de letra/acorde, validação e renderização dos formatos |
| [src/music.rs](src/music.rs) | Classes de altura, símbolos e heurísticas de tonalidade, graus e capotraste |
| [tests](tests) | Testes de CLI com stdin e arquivos fictícios |

O [mapa do README](README.md#mapa-de-arquitetura) apresenta o fluxo.

## Contratos e limites
Entrada UTF-8 de até 2 MiB. A CLI não grava na origem; o usuário controla a
saída do terminal. Diretivas completas desconhecidas são preservadas, acordes
entre colchetes são transpostos e o restante da letra não é interpretado como
acorde, salvo linhas inteiramente reconhecíveis como cifras. HTML escapa
metadados e letras. A validação exige fechamento das seções em ordem inversa à
abertura, coerente com a pilha usada na renderização HTML. O relatório é heurístico e não substitui análise musical
profissional; não há acesso a serviços externos.

## Validação e evolução
`cargo test --offline` executa testes do núcleo e da CLI. O CI usa Rust 1.85.0.
`nom`, `clap` e interface gráfica são opções futuras, não dependências já usadas.
