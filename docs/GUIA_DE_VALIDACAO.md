# Desenvolvimento e validação — Cifras Transpositor

## Estado implementado

CLI Rust que transpõe cifras A–G com acidentes simples e baixos invertidos; também interpreta ChordPro, valida metadados e emite HTML e relatório harmônico heurístico. Não processa tablaturas completas.

## Estrutura relevante

`src/main.rs` (CLI e transposição), `src/songbook.rs` (ChordPro e formatos), `src/music.rs` (análise), `tests/` (regressões da CLI), `examples/cancao.txt`, `Cargo.toml` e `ARQUITETURA.md`.

## Como reproduzir verificações

`cargo test --offline`; `cargo run --offline -- -2 examples/cancao.txt --bemol`.

Os exemplos devem usar entradas fictícias. Registrar explicitamente o que foi de fato executado no ambiente e comparar com o CI.

## Regressão prioritária

Verificar equivalência enarmônica, acordes com baixo, entradas inválidas, linhas de letras interpretadas incorretamente e preservação de quebras de linha.

## Próximos limites a resolver

O parser de cifras, o modelo ChordPro e a análise já têm responsabilidades separadas. A gramática permanece limitada aos símbolos descritos no README; valide casos musicais adicionais antes de ampliar as afirmações de compatibilidade. Interface gráfica, tablaturas e testes de uso com músicos são possíveis evoluções.

## Revisão de contribuição

- [ ] Mudança melhora uma regra, teste ou integração real.
- [ ] Cenários de entrada, saída e erro estão documentados.
- [ ] Nada de dados pessoais, credenciais ou arquivos gerados versionados.
- [ ] PR separado antes de alterar a principal.
