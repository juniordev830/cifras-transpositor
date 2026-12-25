# Cifras Transpositor

**Navegação** · [Primeira versão](#primeira-versão) · [Executar](#executar) · [Limites e próximos passos](#limites-e-próximos-passos) · [Código e estudo](docs/ENGENHARIA_REVERSA.md)

CLI em **Rust** para mudar o tom de linhas de cifras, incluindo acidentes, extensões e baixo invertido. Exemplo: `C#m7/G#` transposto dois semitons abaixo resulta em `Bm7/F#`.

## Mapa de arquitetura

<!-- mapa-arquitetura: referencia-2026-12-17 -->

A CLI aceita arquivo ou entrada padrão. O modo texto preserva a disposição da música; os demais formatos usam o modelo de canção.

```mermaid
flowchart TD
  subgraph APP["Componentes do projeto"]
    CLI("Entrada, opções e saída padrão<br/>src/main.rs")
    T("Transposição no texto original<br/>src/main.rs")
    S("Modelo e exportação<br/>src/songbook.rs")
    V("Pilha de validação de seções<br/>src/songbook.rs")
    M("Notas, acordes e semitons<br/>src/music.rs")
    CLI -->|"mantém o formato do texto"| T
    CLI -->|"valida / exporta"| S
    T -->|"interpreta e transpõe acordes"| M
    S -->|"interpreta acordes e tonalidade"| M
    S -->|"confere aninhamento"| V
  end
  classDef card fill:#f1f3ff,stroke:#8b80ad,color:#222440;
  class CLI,T,S,M,V card;
  style APP fill:#e4e8fb,stroke:#9b8cba,color:#232642;
  linkStyle default stroke:#51466e,stroke-width:2px
```

Código: [`src/main.rs`](src/main.rs) · [`src/songbook.rs`](src/songbook.rs) · [`src/music.rs`](src/music.rs).

## Primeira versão

- Transposição positiva e negativa, com nomes em sustenidos ou bemóis.
- Leitura de acidentes na raiz e no baixo com símbolos musicais (`♯` e `♭`) ou com `#` e `b`.
- As alterações da cifra são preservadas na transposição, como em `C7(♭9)`, `Bø7` e `D°7`.
- Letras preservadas: linhas compostas inteiramente de cifras e barras são transpostas; em linhas com texto, acordes delimitados por colchetes como `[Am]` e `[G/B]` também são transpostos sem alterar a letra. No formato texto, diretivas ChordPro em linhas próprias (como `{title: Estudo [C]}`) não são alteradas.
- Mantém as colunas iniciais quando há espaço; se um acorde cresce, conserva ao menos um espaço antes do próximo.
- Leitura de arquivo ou entrada padrão; o original nunca é regravado.
- Testes de domínio para acidentes enarmônicos, baixos invertidos, finais CRLF, cifras embutidas e cabeçalhos que não são acordes.

## Executar

Instale Rust com Cargo a partir de [rust-lang.org](https://www.rust-lang.org/tools/install). Não há dependências externas.

```sh
cargo run --offline -- 2 examples/cancao.txt
cargo run --offline -- -2 examples/cancao.txt --bemol
printf '[Am]Cantarei [G/B]com alegria\n' | cargo run --offline -- 2
cargo test --offline
```

Em linhas de cifras, barras e repetições (`|`, `||`, `|:`, `:|` e `:|:`) são
preservadas, com ou sem espaço junto aos acordes. Por exemplo, subir dois
semitons transforma `|:C G/B|Am F:|` em `|:D A/C#|Bm G:|`. Os marcadores não
contam como acordes no relatório. Veja os [critérios](docs/specs/barras-compactas.md).

A extensão `6/9` é preservada na cifra; por exemplo, ao subir dois semitons, `C6/9/E` vira `D6/9/F#`. O mesmo vale para as formas menores `m6/9` e `min6/9`: `Am6/9/E` sobe para `Bm6/9/F#`. Quando há uma segunda barra, ela indica o baixo.

Cifras suspensas também aceitam `7`, `9`, `11` ou `13` antes de
`sus`, `sus2` ou `sus4`. Por exemplo, `C7sus4/G` sobe dois
semitons para `D7sus4/A` e aparece como suspenso no relatório.
Veja os [critérios](docs/specs/suspensoes-com-extensao.md).

A grafia de sétima maior com `7M` também é reconhecida em cifras maiores
e menores: ao subir dois semitons, `C7M/E` vira `D7M/F#` e `Am7M` vira `Bm7M`.
A grafia original é mantida na transposição e no relatório. Para a tríade
menor com sétima maior, também são aceitas as grafias `Cm(maj7)` e `CmMaj7`,
inclusive com baixo invertido: `Cm(maj7)/Eb` sobe dois semitons para
`Dm(maj7)/F`.

A entrada (arquivo ou stdin) deve estar em UTF-8 e ter até 2 MiB (2.097.152 bytes). Acima desse limite, o comando termina com erro sem produzir saída parcial.

No formato texto, as quebras de linha LF e CRLF podem coexistir no mesmo
arquivo e são preservadas. Um retorno de carro fora da quebra CRLF também
é mantido, inclusive no fim de um trecho sem quebra de linha.

Opções desconhecidas são rejeitadas antes de ler a cifra. Para um arquivo cujo nome começa com `--`, informe o caminho como `./--nome.txt`.

O resultado vai para a saída padrão. Para salvar, redirecione para **outro arquivo**, evitando substituir a entrada.

## Estrutura e validação

[`src/main.rs`](src/main.rs) contém o parser de cifras, a transformação pura e a CLI; [`src/songbook.rs`](src/songbook.rs) interpreta ChordPro e gera formatos; [`src/music.rs`](src/music.rs) reúne notas, acordes e heurísticas de análise. `examples/` traz conteúdo fictício/autoral. O workflow em `.github/workflows/ci.yml` compila, testa e executa o exemplo em Rust 1.85.

O GitHub Actions usa Rust 1.85.0. Execute `cargo test --offline` também localmente para conferir a mesma suíte.

## Limites e próximos passos

Esta versão aceita cifras latinas de A a G, acidentes simples e os sufixos descritos no parser. Acordes **entre colchetes** são transpostos dentro de linhas de letra, mantendo palavras e marcações inválidas, como `[Refrão]`, intactas. Em linhas mistas, somente os acordes entre colchetes são transpostos. Ainda não interpreta tablaturas, notação em graus ou cifras embutidas sem colchetes. Uma linha de letra formada somente por nomes de acordes também seria interpretada como cifras. O alinhamento conta caracteres em vez de bytes.

`nom`, `clap`, editor gráfico e importação de formatos são possibilidades futuras, ainda não instaladas. A [arquitetura implementada](ARQUITETURA.md) distingue as capacidades atuais das propostas.

Licença: ainda não definida.

## Leitura de ChordPro e análise musical

O CLI mantém o modo original de transposição e acrescenta três formatos de saída
sem dependências externas. As cifras entre colchetes podem aparecer no meio da
letra; o texto original e os finais de linha CRLF são preservados no modo ChordPro.

| Formato | Uso |
| --- | --- |
| texto | Saída compatível com o comportamento original |
| chordpro | Reconhece acordes entre colchetes e normaliza diretivas conhecidas |
| html | Gera documento HTML estático com metadados e cifras acessíveis |
| relatorio | Conta acordes, estima tonalidade, sugere capotraste e mostra graus |

Exemplos com conteúdo autoral ou fictício:

~~~sh
printf '{title: Canção}\n{key: Am}\n[Am]Canto [G/B]com alegria\n' | cargo run --offline -- 2 - --formato=chordpro
printf '{title: Canção}\n[Am]Canto [G]hoje\n' | cargo run --offline -- 0 - --formato=html > cancao.html
printf '{key: C}\n[C]Luz [G]paz [Am]vida\n' | cargo run --offline -- 0 - --formato=relatorio
cargo test --offline
~~~

Diretivas reconhecidas: title/t, subtitle/st, artist/a, key/k, capo,
comment/c, start_of_chorus/soc, end_of_chorus/eoc, start_of_verse/sov e
end_of_verse/eov. Diretivas desconhecidas que ocupam toda a linha
permanecem intactas em ChordPro, mesmo se o valor tiver colchetes ou a linha
estiver indentada, e não contam como acordes no relatório. Diretivas conhecidas
são reconhecidas mesmo com espaços ou tabulações nas bordas e normalizadas
no formato ChordPro.
A validação avisa sobre tom inválido, capo fora de 0 a 12, títulos duplicados
e seções sem fechamento.

A análise harmônica é **heurística**: a tonalidade estimada não substitui a
análise de um músico. O ranking de capotraste considera um conjunto simples
de formas comuns de violão; não garante facilidade de execução. A cifra
Nashville é calculada por graus e acidentes cromáticos. O HTML aplica escape
de caracteres especiais à letra e aos metadados, sem executar scripts.

**Segurança e compatibilidade:** o comando lê o arquivo ou stdin e escreve
somente em stdout. Redirecione para um arquivo de saída diferente da entrada.
O modo padrão continua aceitando as mesmas opções da primeira versão.

A transposição reconhece acordes menores com notas adicionadas escritas como
`madd` ou `minadd` (seguidos de 2, 4, 6, 9, 11 ou 13). Por exemplo,
`Cmadd9/Eb` sobe dois semitons para `Dmadd9/F`: preserva a extensão e transpõe
também o baixo. O relatório reconhece esses símbolos como acordes menores.

## Sequência harmônica simplificada

O relatório musical (`--formato=relatorio`) apresenta agora **Sequência simplificada**, removendo apenas as repetições consecutivas de um mesmo acorde. A sequência original e a saída da transposição permanecem intactas; cifras com baixo invertido, como `C` e `C/E`, continuam distintas. A representação normaliza notas enarmônicas no relatório, e os testes verificam repetições, inversões e notas com bemóis. É uma visão auxiliar para ensaio e arranjo, não uma análise automática do ritmo.

## Validar ChordPro sem transpor

Em um clone limpo, use Cargo para rodar a validação sem instalar o binário
globalmente. Este exemplo fictício tem metadados e seções válidos:

```sh
printf '{title: Ensaio}\n{key: Am}\n{soc}\n[Am]Luz\n{eoc}\n' |
  cargo run --quiet --offline -- --validar -
```

A validação bem-sucedida imprime `Cifra válida.`, termina com código 0 e não imprime a letra ou o
resultado da transposição. Para validar seu arquivo local, troque o `-`
por um caminho, por exemplo `cargo run --quiet --offline -- --validar minha-cifra.cho`. O diagnóstico de tom inválido indica a linha sem repetir o conteúdo do metadado.
Metadados inválidos, seções sem fechamento ou fechadas fora da ordem de abertura
produzem diagnóstico no stderr e código 2. Seções distintas podem ser aninhadas,
mas a última aberta precisa ser fechada primeiro (como ocorre na saída HTML). A validação não verifica teoria musical.

## Roteiro de qualidade

Consulte o [guia de validação e manutenção](docs/GUIA_DE_VALIDACAO.md) para reproduzir testes, entender as limitações e revisar mudanças com segurança.

## Código e roteiro de estudo

Como manter a extensão e o baixo de um acorde durante uma mudança de tom? O [guia de engenharia reversa](docs/ENGENHARIA_REVERSA.md) reúne o mapa dos módulos e uma pergunta técnica baseada no projeto.

Mantido por [João Junior](https://github.com/juniordev830).

## Distribuição

A versão 0.1.0 é uma CLI local, sem dependências de terceiros no Cargo.toml.
Para verificar o pacote local sem publicar, use `cargo package --offline --locked`
em uma árvore limpa. O CI reconstrói o pacote duas vezes, compara os hashes e
executa a suíte a partir do pacote extraído.
Não existe licença autoral explícita neste repositório; autorização de
redistribuição comercial precisa ser definida pelo proprietário. Use apenas
material musical próprio ou autorizado. Não há catálogo externo nem publicação
automática de conteúdo.
