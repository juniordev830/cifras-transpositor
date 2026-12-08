# Cifras com barras junto aos acordes

Uma linha de cifras pode usar barras sem espaços entre as barras e os acordes,
como `|:C G/B|Am F:|`. As barras continuam marcando compasso e repetição;
só os acordes mudam de tom.

- Reconhece `|`, `||`, `|:`, `:|` e `:|:` com ou sem espaço ao redor.
- Preserva a adjacência de cifras e barras e as quebras CRLF nos modos
  texto e ChordPro. Mantém o alinhamento existente quando há espaço.
- Não modifica linhas de letra sem acordes entre colchetes, mesmo se
  contiverem barras. O relatório conta os acordes, não as barras.

Verificação: `cargo test --offline --test measure_markers`, com cifras inventadas.
