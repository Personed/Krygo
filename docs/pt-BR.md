# Primeiros passos com Krygo

A Krygo compila arquivos `.kg` para executáveis nativos e WebAssembly. O compilador verifica tipos e efeitos antes de gerar código. Para construir o próprio compilador a partir dos fontes, use Rust 1.80 ou superior, Cargo e um linker.

Baixe a [versão estável mais recente](https://github.com/Personed/Krygo/releases/latest) para **Linux x86-64**, **Windows x86-64** ou **macOS ARM64**. Confira o ZIP com o `SHA256SUMS` da release, extraia o pacote e siga o `INSTALL.txt`. O `SHA256SUMS` dentro do ZIP permite conferir o executável. O destino padrão usa `rustc` e o linker para compilar programas.

## Candidata 1.4.0

Compile esta revisão com `cargo build --release --locked`. Rode `krygo doctor` e `krygo test examples/vertice/commands.kg --target native`. O [guia da 1.4](1.4.md) mostra como depurar uma gravação pelo terminal ou VS Code, salvar a análise de tipos entre sessões e gerar cobertura LCOV. Confira também as [regras de memória e os formatos nativos](native14.md) e os [sete módulos novos](services14.md). Os downloads estáveis abaixo continuam na 1.3.0.

[Veja os resultados da 1.4.0 contra a 1.3.0](../benchmarks/results/v1.4.0/README.md) em Linux, Windows e macOS. O tempo para compilar o exemplo de mapas caiu de 95,8% a 99,2%. A compilação limpa do próprio Krygo levou de 13,2% a 17,0% mais tempo. O relatório inclui os alertas de desempenho, as repetições e as amostras originais.

## Krygo 1.3.0

Para compilar a partir dos fontes, use `cargo build --release --locked`. O executável fica em `target/release`. Use um diretório de cache novo e recompile seus programas. Os arquivos de projeto e as gravações da versão 1 continuam válidos.

- Inicie `krygo check-server examples/session.kg` e digite `check` a cada edição. A resposta em JSON indica quantas funções foram verificadas. O comando `wasm` reutiliza o código intermediário quando o programa é compatível.
- Inspecione uma gravação com `krygo trace stats sessao.ktr` e `krygo trace timeline sessao.ktr`. Para avançar por evento, use `krygo replay examples/session.kg sessao.ktr --step`. Só o replay completo valida a gravação inteira.
- Gere um relatório com `krygo trace export sessao.ktr --redacted -o resumo.json`. O arquivo original pode conter senhas, variáveis de ambiente e cabeçalhos de autenticação. Mantenha-o em local privado.
- Defina `KRYGO_HTTP_WORKERS=4` para atender conexões concorrentes. Os handlers continuam em ordem, com fila limitada e prazo de inatividade configurável. O [exemplo de autenticação](../examples/guard.kg) usa uma permissão específica para ler a variável de ambiente do token.
- A biblioteca padrão ganhou datas, temporizadores, caminhos, bytes, codificações e registros estruturados. Nos geradores diretos, strings dinâmicas e listas usam uma área de 64 MiB que recupera temporários em retornos escalares e laços compatíveis. Para serviços de longa duração, consulte as [opções de runtime](backends.md).

Veja o [guia da 1.3](1.3.md), os [resultados em Linux, Windows e macOS](../benchmarks/results/v1.3.0/final-check/README.md) e a [metodologia de medição](../benchmarks/scale.md).

### Downloads

[Linux x86-64](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0-linux-x86_64.zip) · [Windows x86-64](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0-windows-x86_64.zip) · [macOS ARM64](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0-macos-arm64.zip) · [VS Code](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0.vsix) · [Benchmarks](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0-benchmarks-linux-x86_64.zip) · [SHA256SUMS](https://github.com/Personed/Krygo/releases/download/v1.3.0/SHA256SUMS) · [Sigstore](https://github.com/Personed/Krygo/releases/download/v1.3.0/SHA256SUMS.sigstore.json) · [SBOM](https://github.com/Personed/Krygo/releases/download/v1.3.0/krygo-1.3.0.spdx.json)

[Veja as notas da versão](https://github.com/Personed/Krygo/releases/tag/v1.3.0), [confira a assinatura](1.1.md#reproduce-and-verify) e [recompile seus programas](compatibility.md). A versão 1.3 mantém os formatos de arquivos, pacotes e gravações da série 1.2.

## Krygo 1.2.0

[Baixar a versão 1.2.0](https://github.com/Personed/Krygo/releases/tag/v1.2.0). Grave uma sessão com `krygo run examples/session.kg --target host --record volta.ktr`. Verifique a estrutura com `krygo trace verify volta.ktr` e reproduza com `krygo replay examples/session.kg volta.ktr --target rust`. A inspeção com `krygo trace inspect volta.ktr` oculta os valores, mas o arquivo original contém os dados da sessão.

Para gerar um executável C11 que grave e reproduza sessões, use `krygo build examples/session.kg --target host --with-replay -o session`.

O [guia da 1.2](1.2.md) mostra como usar os novos recursos de UTF-8, registros e arrays nos destinos diretos, conexões HTTP persistentes, respostas em blocos, cancelamento de tarefas e edição de vários arquivos sem salvar. Veja a [comparação com a 1.1.0](../benchmarks/results/v1.2.0/README.md) nos três sistemas.

## Krygo 1.1.0

O [guia da versão 1.1](1.1.md) cobre a checagem por função, os diagnósticos incrementais e os comandos para pacotes e monorepos. Use `krygo lsp` com Node.js 20 ou superior. A extensão do VS Code já inclui o serviço de linguagem.

Nos [testes com 60 pares de edições por sistema](../benchmarks/results/v1.1.0-perf/README.md) da revisão `5dc627f`, o tempo mediano para verificar uma alteração em um módulo de 1.936 funções caiu **74,9% no Linux, 42,2% no Windows e 45,9% no macOS** em relação à v1.0.2. O cache desse projeto caiu de 237.892 bytes na primeira candidata para 16.318 bytes. Na v1.0.2, ocupava 9.083 bytes. O relatório inclui o tamanho do compilador, o tempo de compilação, a repetição em máquinas independentes e a latência HTTP.

## Krygo 1.0.2

[Baixe a 1.0.2](https://github.com/Personed/Krygo/releases/tag/v1.0.2).

Em relação à v1.0.1, a redução no tempo para atualizar e somar uma lista de 2.097.152 itens variou **de 22,5% a 65,9%** nos testes em Linux, Windows e macOS. O campeonato do Vértice com 720 corridas levou de 14,9% a 21,4% menos tempo. O tempo do `fib` caiu 11,2% no Linux e o do `race` caiu 41,3% no macOS ARM64. As medições usam o backend padrão e incluem a inicialização do processo. [Veja as comparações com a PR #13 e a v1.0.1, os custos de compilação e as amostras](../benchmarks/results/pr-14/README.md).

## Krygo 1.0.1

[Baixe a 1.0.1](https://github.com/Personed/Krygo/releases/tag/v1.0.1) e recompile seus programas. Os projetos e as gravações da 1.0.0 continuam compatíveis. O compilador ocupa menos espaço e o backend Rust evita cópias de listas e buscas repetidas em mapas.

Na [comparação com a 1.0.0](../benchmarks/results/v1.0.1/README.md), a redução mediana do tempo de compilação dos dez programas foi de **8,8% no Linux, 6,9% no Windows e 6,5% no macOS**. Na execução, as reduções foram de 9,5%, 1,9% e 4,9%, respectivamente. O comando `krygo check` levou de 13,4% a 30,7% menos tempo em um projeto de 49 módulos.

## Krygo 1.0.0

Recompile seus projetos da 0.9.2 para usar as otimizações. Os arquivos `.kg`, o manifesto, as versões travadas em `krygo.lock` e as gravações `krygo-trace 1` mantêm os formatos anteriores. Confira a [migração para a 1.0](compatibility.md) e reproduza uma sessão conhecida antes de trocar o executável em uso.

O backend Rust expande chamadas recursivas pequenas, aproveita uma única busca para ler e atualizar uma entrada do mapa e evita cópias desnecessárias de textos e coleções. O diagnóstico de estouro de inteiro continua indicando a operação original.

Nos dez programas com o backend padrão, a redução mediana do tempo de compilação foi de **15,8% no Linux, 14,2% no Windows e 14,5% no macOS**. Na execução, a redução mediana foi de 21,1% no Linux, 10,1% no Windows e 17,4% no macOS. No Linux com Intel Xeon 6973P-C, Fibonacci levou 57,1% menos tempo e Map, 35,5% menos. Veja os [tempos, as amostras e o método](../benchmarks/results/v1.0/README.md).

## Krygo 0.9.2 · Compilação mais rápida e menos cópias

O backend Rust padrão ignora módulos de execução que o projeto não importa. As funções podem ler listas, mapas e registros sem copiá-los. Ao atualizar um item da lista, o programa pode reutilizar a memória e preservar cópias anteriores.

Na [comparação final com a 0.9.1](https://github.com/Personed/Krygo/pull/10), os dez programas compilaram em menos tempo com o backend padrão. A redução mediana por programa foi de **21,4% no Linux, 16,7% no Windows e 19,2% no macOS**. O [campeonato do Vértice](../examples/vertice/README.md) levou de 35,3% a 41,5% menos tempo para executar as 720 corridas. No Linux, os testes de Fibonacci e de mapas levaram mais tempo. [Veja como repetir a comparação](../benchmarks/README.md#compare-two-c11-builds).

## Krygo 0.9.1 · Verificação incremental mais rápida e compilador menor

Execute `krygo check --incremental target/checks` antes e depois de editar uma função. Se só mudarem os corpos de funções ou testes, o Krygo verifica os módulos editados e reaproveita os demais. Ele relê os arquivos e confere as declarações. Uma mudança fora desses corpos, até em um comentário, exige verificação completa. Erros preservam o último resultado válido. O modo `--stdin` também aceita edições ainda não salvas no VS Code.

Em um projeto com 49 módulos, a verificação após editar uma função em uma dependência indireta levou **56,8% menos tempo no Linux**, **46,1% menos no Windows** e **36,8% menos no macOS** em relação à 0.9.0. O compilador ficou de 28,9% a 42,2% menor. Veja as [amostras, o custo do cache e o tempo para compilar o próprio Krygo](../benchmarks/results/incremental/README.md).

## Pacotes e ferramentas da 0.9.0

O [catálogo Git](projects.md#package-registry) permite buscar bibliotecas pelo nome ou pela descrição. Em um projeto novo, experimente os comandos abaixo. Para consultar o catálogo da versão 1.3.0, acrescente `--rev v1.3.0` a `search` e `add`.

```sh
krygo search championship
krygo add scoring
krygo tree --json
krygo fetch --locked
krygo check --incremental target/checks
krygo symbols --json
```

A biblioteca de exemplo exporta `scoring::score([1, 2, 1])`, que devolve 68. Use o backend padrão Rust nesse exemplo, pois ele executa tarefas em paralelo. Em redes com certificados próprios, defina `GIT_SSL_CAINFO` com o caminho absoluto do arquivo de certificados. Salve `krygo.toml` e `krygo.lock` no Git. Duas dependências da mesma origem e subpasta com faixas `^1.2.4` e `~1.2.0` compartilham uma revisão em `~1.2.4`. Um conflito interrompe a operação antes da alteração dos arquivos. Depois de restaurar o cache, o projeto pode ser verificado sem consultar a rede.

A [verificação incremental](tooling.md#incremental-checks) reutiliza o último resultado válido se o código e os módulos importados permanecerem idênticos. Na versão 0.9.0, alterar uma dependência exige uma nova verificação completa. No VS Code, ative `krygo.incrementalChecks` para usar esse cache. A busca de símbolos inclui arquivos abertos e projetos com manifesto. O comando **Krygo: Show Package Dependencies** exibe o grafo de dependências da pasta atual.

No projeto com 24 pacotes, a verificação incremental sem alterações levou **91,5% menos tempo no Linux**, **63,4% menos no Windows** e **55,9% menos no macOS** em relação à verificação completa da 0.8.0. Veja os [tempos após uma edição, tamanhos de executáveis e amostras brutas](../benchmarks/results/v0.9/README.md).

## Execução nativa após a 0.8.0

Em relação ao merge da [PR #6](https://github.com/Personed/Krygo/pull/6), o tempo de execução caiu **23,1% no Windows x86-64**, **29,1% no macOS ARM64** e **30,9% no Linux x86-64**. Os percentuais usam a média geométrica das razões entre as medianas de quatro programas no GitHub Actions. Cada versão gerou código nativo diretamente e executou cada programa 20 vezes após o aquecimento.

No Windows, a simulação de corrida passou de 24,318 para 14,913 ms. No macOS, a contagem de primos passou de 75,663 para 46,405 ms. No Windows, essa contagem ainda terminou antes com C11. Veja os [relatórios, as amostras e os comandos de reprodução](../benchmarks/results/native-runtime/README.md).

## Novidades da versão 0.8.0

O compilador pronto gera executáveis escalares para Linux, Windows e macOS sem chamar `rustc`, um compilador C, um montador ou um linker. Para experimentar uma versão ainda em desenvolvimento, compile o código da branch correspondente. O Cargo usa `sha2` para a assinatura local do Mach-O.

```sh
krygo build examples/native/main.kg --target elf
krygo build examples/native/main.kg --target pe
krygo build examples/native/main.kg --target macho
krygo run examples/native/main.kg --target native
```

| Destino | Arquivo | Sistema de execução |
| --- | --- | --- |
| `elf` | `main.elf` | Linux x86-64 |
| `pe` | `main.exe` | Windows x86-64 |
| `macho` | `main.macho` | macOS 11 ou posterior em Apple silicon |

Os três comandos de compilação funcionam em qualquer uma dessas plataformas. Execute cada arquivo em um sistema compatível. O Mach-O recebe uma assinatura ad hoc local, sem identidade de desenvolvedor ou notarização da Apple.

Com `native`, o Krygo escolhe o formato local para inteiros, booleanos, laços, funções e saída de texto literal ou interpolado. Para recursos como mapas, listas e arquivos, o compilador seleciona C11. Para forçar esse caminho, use `host`. O destino padrão continua sendo `rust`.

O otimizador substitui chamadas pequenas dentro de laços e transforma uma chamada à própria função imediatamente antes do retorno em um laço. No C11, uma função que lê uma lista e devolve um inteiro pode evitar a cópia da lista na atualização seguinte. Atualizações de pontuação com a mesma chave reaproveitam a posição no mapa. Os [benchmarks da versão 0.8](../benchmarks/results/v0.8/README.md) medem esses casos separadamente.

Nos quatro programas escalares, a média geométrica dos tempos medianos de compilação caiu **94,1% no Windows** e **94,4% no macOS**. O tempo de execução aumentou **24,7%** e **49,3%**, respectivamente, em relação aos executáveis anteriores em C11. No Linux do GitHub Actions, o programa com seis milhões de chamadas passou de 16,732 para 7,957 ms. Na leitura de listas pelo C11, as chamadas ao alocador caíram de 4.097 para 44. Os [dados e o procedimento de reprodução](../benchmarks/results/v0.8/README.md#reproduce-and-verify) incluem as duas rodadas.

## Novidades da versão 0.7.1

O backend C11 reutiliza literais UTF-8, reduz as alocações temporárias e gera código mais simples para operações escalares. Em duas máquinas Linux, o filtro de 100 mil registros de voltas ficou **1,89 a 2,25 vezes mais rápido** que na versão 0.7.0 e fez **69,2% menos chamadas ao alocador**. Os dois programas de texto levaram de 10% a 19% mais tempo para compilar. Veja os [resultados e as amostras](../benchmarks/results/c11/README.md).

## Aplicações nativas

O destino `native` gera executáveis para o sistema atual. Para jogar o [campeonato do Vértice](../examples/vertice/README.md) sem `rustc`, instale GCC ou Clang no Linux ou macOS e GCC do MinGW-w64 no Windows. O compilador Krygo gera C11 temporário e chama essa ferramenta durante a compilação. Use `CC` para indicar o caminho do compilador C.

```sh
krygo test examples/vertice --target native
krygo run examples/collections.kg --target native
krygo run examples/data.kg --target host
```

O destino `host` sempre usa a ferramenta C. Ele aceita strings UTF-8, floats, arrays, listas, mapas ordenados, estruturas, genéricos, enums, JSON e arquivos com permissões explícitas. O coletor da Krygo percorre os valores vivos e libera blocos sem referências. Defina `KRYGO_MEMORY_STATS=1` para conferir a memória gerenciada e o número de coletas. Com `KRYGO_GC_STATS=1`, também é possível ver quantos blocos foram reutilizados, o pico de memória com o cache e os bytes que ficaram em cache ao encerrar.

O compilador simplifica constantes e desvios, preserva erros de aritmética e usa registradores para os valores mais lidos. Rede, tarefas e TLS usam o destino padrão `rust`. O destino `host` também suporta relógio, gravação e replay para console e arquivos.

### Testar no Windows, Linux ou macOS

A partir da raiz do repositório, use o Node.js para executar o placar em WebAssembly.

```sh
krygo build examples/native/cup.kg --target wasm
node examples/native/host.mjs cup.wasm
krygo test examples/native/main.kg --target wasm
```

O primeiro resultado é `68`. A função pública `cup_total` recebe três colocações e devolve os pontos do campeonato. Você também pode importar esse módulo em um navegador. No VS Code, a configuração `krygo.target` permite escolher `rust`, `wasm`, `elf`, `pe`, `macho`, `host` ou `native`.

### Gerar código de máquina no Linux x86-64

```sh
krygo run examples/native/main.kg --target native
krygo build examples/native/main.kg --target native --incremental .krygo/code -o temporada
krygo build examples/native/main.kg --target native --incremental .krygo/code -o temporada2
```

O segundo build reaproveita o código das funções inalteradas. Escolha uma pasta de cache privada e confiável. O compilador verifica todos os tipos e efeitos mesmo quando há código em cache.

### Usar uma biblioteca C

```sh
cc -c examples/native/award.c -o award.o
krygo run examples/native/foreign.kg --target native --link award.o
```

A declaração `extern "C"` exige o efeito `Foreign`. O exemplo calcula 6.800 créditos. Código C pode acessar os recursos do processo, então use somente bibliotecas confiáveis. Para chamar Krygo a partir de C, gere o objeto e o cabeçalho com `krygo build examples/native/cup.kg --target object --header cup.h`.

Consulte o [guia dos destinos](backends.md) para escolher como gerar o executável.

### Comparar a Krygo com Kotlin, Rust, Python, Go e C++

Veja os [resultados e as amostras brutas](../benchmarks/results/README.md) e a [metodologia](../benchmarks/README.md). A suíte verifica a saída dos programas em uma simulação de corrida, no cálculo recursivo de Fibonacci, na contagem de primos e na leitura de 100 mil registros de voltas em UTF-8.

Em Linux x86-64, instale Rust com Cargo, GCC, G++, Go, Python 3.12, Node.js, JDK 21 e Kotlin com `kotlinc`. Na raiz do repositório, execute

```sh
cargo build --release --locked
python3 -m unittest discover -s benchmarks
python3 benchmarks/run.py --samples 9
```

O tempo de execução inclui a inicialização de cada processo, inclusive da JVM e do Node.js. A coluna MAD indica a variação típica em torno da mediana. Em `laps`, o destino `native` usa C11 para processar o texto. Nos outros casos, ele gera ELF diretamente. O destino padrão da Krygo continua sendo `rust`.

Para compartilhar uma medição, informe o commit e o ambiente e anexe os arquivos `summary.md` e `samples.json` de `target/benchmarks/`. A CI publica os dois no artefato `krygo-benchmarks-linux-x64`.

### Compilação, strings e coleta de lixo no C11

O [relatório com nove programas](../benchmarks/results/text-gc/README.md) compara os commits `7211ac3` e `baa8ea9`. Ambos usam a versão 0.7.1. No Linux do GitHub Actions, o tempo de compilação caiu 12,0% na média geométrica. As 80 mil mensagens multilíngues passaram de 34,667 para 10,941 ms. O teste de 250 mil atualizações de telemetria passou de 19,822 para 15,592 ms.

Na telemetria, as chamadas ao alocador caíram de 500.335 para 6.809. O pico de memória com o cache subiu de 165.568 para 166.624 bytes. O coletor pode manter até 128 KiB em blocos pequenos até a próxima coleta. No macOS, o programa de mensagens rodou 4,63 vezes mais rápido, mas levou 22,2% a mais para compilar. A tabela completa traz as medições por plataforma.

Para reproduzir a comparação, execute estes comandos na raiz do projeto. Use uma pasta nova para a segunda cópia do repositório.

```sh
git worktree add --detach ../krygo-collections 7211ac38744e9ca78104b54a83d6c1787030acfa
python3 -m unittest discover -s benchmarks
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-collections
```

### Atualizações de listas e mapas no C11

A [comparação de coleções](../benchmarks/results/collections/README.md) usa como base o commit `4ce6140`, que já inclui as melhorias posteriores à 0.7.1. O programa `list` registra uma sessão de 4.096 voltas. O programa conserva os tempos originais e aplica penalidades a uma segunda versão. Em `map`, são distribuídas 16.384 pontuações a 1.024 pilotos. A classificação anterior continua disponível depois de 256 remoções. Nos quatro ambientes, `list` rodou de 6,71 a 31,84 vezes mais rápido e `map` de 4,72 a 19,69 vezes mais rápido. A compilação de `map` levou de 4,1% a 17,7% mais tempo.

Para comparar com essa base, use `git worktree add --detach ../krygo-base 4ce61402621b2ede693afd14e3d234fe58dee455` e passe `--baseline ../krygo-base` ao script abaixo.

### Comparar o backend C11 com a versão 0.7.1

Veja os [tempos de compilação, tamanhos e tempos de execução](../benchmarks/results/c11-builds/README.md) no Linux, Windows e macOS. A comparação com a [versão 0.7.0](../benchmarks/results/c11/README.md) continua disponível.

Use a mesma máquina para as duas versões. O script atual compila dez programas com `--target host` e quatro com `--target native`, alterna a ordem das versões e verifica a saída de cada execução. Use GCC no Linux, Clang no macOS ou GCC do MinGW-w64 no Windows. No Windows, substitua `python3` por `python` se necessário.

```sh
cargo fetch --locked
git worktree add --detach ../krygo-071 v0.7.1
python3 -X utf8 benchmarks/compare_host.py --baseline ../krygo-071 --build-samples 12 --samples 60
```

A pasta `target/host-comparison/` recebe o relatório e as amostras. O tempo de compilação inclui a inicialização do compilador, a geração do C e a linkedição. No Linux x86-64, um executável separado mede as chamadas ao alocador com um linker compatível com GNU `--wrap`.

## Recursos da versão 0.5.0

- **Tarefas paralelas** podem consultar o relógio, ler arquivos e fazer requisições nas origens autorizadas. `task::batch` mantém a ordem de entrada. `task::try_map` espera o grupo atual e cancela os grupos seguintes ao encontrar um erro.
- **HTTPS** usa TLS 1.3. Compile com `krygo build examples/server.kg --tls -o servidor`. Inicie com `./servidor --allow-listen 127.0.0.1:8080 --tls-cert cadeia.pem --tls-key chave.pem`. Essa opção requer Rust 1.85 ou superior, Cargo e ferramentas de compilação C. Mantenha as chaves privadas fora das pastas que o programa pode ler.
- **Dependências transitivas** aparecem em `krygo info`. O gerenciador verifica os manifestos, bloqueia ciclos e exige uma única origem por nome de pacote. Use `krygo fetch --locked` para restaurar as versões registradas.
- **F12 no VS Code** abre a declaração de funções, variáveis, tipos e módulos. A extensão lê o arquivo atual em edição e as dependências salvas em disco.

### Leitura paralela com reprodução offline

```sh
mkdir placares
printf 'Azul 68\n' > placares/blue.txt
printf 'Vermelho 61\n' > placares/red.txt
krygo run examples/batch.kg --allow-read placares --record placares.ktr
krygo replay examples/batch.kg placares.ktr
```

A reprodução usa os dados gravados e dispensa acesso aos arquivos originais. As gravações de HTTPS também contêm os dados da aplicação em texto recuperável. Guarde os arquivos `.ktr` em local privado.

## Recursos da versão 0.4.0

- **Concorrência** — `task::spawn` inicia um cálculo puro, `task::join` espera o resultado e `task::map` distribui uma lista entre threads, preservando a ordem. A quantidade de tarefas simultâneas é limitada.
- **Pacotes Git** — Instale uma biblioteca pública por HTTPS e mantenha o `krygo.lock` no repositório. O compilador confere o cache local e funciona sem rede depois da instalação.
- **Formatação** — `krygo fmt` formata o projeto e `krygo fmt --check` apenas lista arquivos fora do padrão. O formatador reconhece os comentários e a sintaxe da linguagem.
- **VS Code** — Baixe a [extensão do Krygo](https://github.com/Personed/Krygo/releases) e escolha **Instalar do VSIX**. A extensão usa o compilador local e mostra erros durante a edição. Se precisar, configure `krygo.compilerPath`.
- **Servidor HTTP** — `http::serve` recebe uma função em Krygo. A permissão `Listen` controla a abertura da porta. A [API do Vértice](../examples/vertice/README.md) registra corridas e recupera perfis sem abrir o jogo no navegador.

```sh
krygo test examples/tasks.kg
krygo fmt --check examples
krygo run examples/server.kg --allow-listen 127.0.0.1:8080
```

Abra `http://127.0.0.1:8080/health` enquanto o servidor estiver ativo. Use Ctrl+C para encerrar. Para gravar uma sessão completa, use uma contagem positiva de conexões em `serve`.

### Instalar uma biblioteca pelo GitHub

```sh
krygo new corrida
cd corrida
krygo add cup --git https://github.com/Personed/Krygo.git --rev main --subdir examples/scoring
krygo fetch --locked
```

Salve o programa abaixo em `main.kg` e execute `krygo run`. O resultado é `68`. Para atualizar a biblioteca, execute `krygo update cup`.

```rust
import cup

fn main() uses Console {
    print(cup::score([1, 2, 1]))
}
```

## Projetos e biblioteca padrão

Um projeto pode ter um `krygo.toml`, uma entrada própria e bibliotecas locais. Para criar uma aplicação com uma biblioteca de exemplo, execute

```sh
krygo new liga
cd liga
krygo new --lib placar
krygo add pontos placar
krygo info
```

Em `main.kg`, importe a biblioteca e a função de texto que converte o nome para maiúsculas.

```rust
import pontos as p
import std::text

fn main() uses Console {
    let piloto = text::upper("João")
    let total = p::double(25)
    print("{piloto} fez {total} pontos")
}
```

`krygo run` imprime `JOÃO fez 50 pontos`. `krygo test` inclui o teste da biblioteca. Use `krygo init` em um projeto existente. `krygo remove pontos` retira o registro do manifesto e preserva a pasta.

Os módulos `std::json`, `std::math` e `std::text` têm funções puras. Para acessar o disco ou a rede, a função declara o efeito e quem executa o programa escolhe a permissão. Elas vêm desativadas por padrão.

| Módulo | Efeito declarado | Permissão de execução |
| --- | --- | --- |
| `std::fs` para ler ou verificar um arquivo | `FileRead` | `--allow-read PASTA` |
| `std::fs` para criar ou substituir um arquivo | `FileWrite` | `--allow-write PASTA` |
| `std::http` para GET e POST | `Network` | `--allow-net https://exemplo.com` |
| `std::http` para servir requisições | `Listen` | `--allow-listen 127.0.0.1:8080` |

O cliente HTTP usa o `curl` do sistema. O limite de cada arquivo, documento JSON ou corpo HTTP é de 1 MiB. O [guia do Vértice](../examples/vertice/README.md) mostra como salvar, migrar e recuperar um perfil.

## Coleções e campeonatos

A linguagem tem listas, arrays de tamanho fixo, mapas ordenados, funções e tipos genéricos, enums, `match`, `Option` e `Result`. O operador `?` propaga uma ausência ou um erro. As declarações `import` e `pub` permitem dividir um projeto em módulos.

Para testar os três campeonatos, consulte o [guia do Vértice](../examples/vertice/README.md). O exemplo inclui pontuação, créditos por colocação, desempate, configurações fixas e retomada de uma temporada.

```sh
krygo run examples/collections.kg
krygo test examples/vertice/main.kg
```

## Rode um exemplo

Na pasta do projeto, execute os comandos abaixo.

```sh
cargo fetch --locked
cargo install --path . --locked --offline
krygo run examples/podium.kg
krygo test examples/podium.kg
```

O programa imprime `Maya earned 600 credits`. Os dois testes verificam a premiação do primeiro lugar e o limite do pódio.

## Escreva seu primeiro programa

Salve este código em `pista.kg`.

```rust
fn pontos(voltas: Int) -> Int {
    return voltas * 10
}

fn main() uses Console {
    let piloto = "Maya"
    let total = pontos(5)
    print("{piloto} marcou {total} pontos.")
}

test "cinco voltas" {
    assert_eq(pontos(5), 50)
}
```

```sh
krygo check pista.kg
krygo test pista.kg
krygo run pista.kg
krygo build pista.kg
```

O executável será `pista` ou `pista.exe`. Para gerar outra versão sem substituir a anterior, escolha um novo arquivo com `-o`.

A função `pontos` só faz a conta. O acesso ao terminal fica em `main`, que declara `uses Console`. Se você inserir um `print` em `pontos`, o compilador aponta a chamada que precisa da permissão. Os testes só podem chamar funções sem efeitos externos.

## Reproduza uma sessão

```sh
krygo run examples/session.kg --record volta.ktr
krygo replay examples/session.kg volta.ktr
```

Digite um nome fictício na primeira execução. O replay reaproveita o nome e o horário e verifica as saídas. Troque `Welcome` por `Olá` no programa e repita o último comando. A Krygo aponta a primeira diferença no quarto evento.

Gravações contêm todos os dados lidos e impressos, sem criptografia. Evite informações sensíveis. O replay confere os argumentos das operações e reaproveita os resultados. Ele não grava os arquivos outra vez nem repete as requisições HTTP. As gravações também incluem os caminhos, os endereços e o conteúdo transferido.

[Guia da linguagem](language.md) · [Biblioteca padrão](stdlib.md) · [Projetos](projects.md) · [Formato das sessões](replay.md) · [Planos para as próximas versões](roadmap.md)
