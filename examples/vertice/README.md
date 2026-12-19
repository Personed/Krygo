# Vértice · Campeonatos em Krygo

Programa de terminal para registrar as chegadas e acompanhar a classificação de três campeonatos. A lógica de calendário, grid, premiação, desempate e retomada está nos arquivos `.kg`. O programa recebe os resultados de cada prova. A física da corrida, o perfil do navegador e o servidor do jogo continuam separados.

## Jogar sem Rust com a Krygo 0.7

Instale o compilador Krygo pré-compilado e GCC ou Clang. No Windows, use GCC do MinGW-w64. A variável `CC` permite indicar o caminho do compilador C. O executável gerado roda sem essas ferramentas.

No Linux ou macOS, execute na raiz do repositório.

```sh
mkdir saves-native
krygo test examples/vertice --target native
krygo build examples/vertice --target native -o vertice
./vertice --allow-read saves-native --allow-write saves-native < examples/vertice/season.txt
```

No PowerShell, use os mesmos arquivos de entrada.

```powershell
New-Item -ItemType Directory saves-native
krygo test examples/vertice --target native
krygo build examples/vertice --target native -o vertice.exe
Get-Content examples/vertice/season.txt | .\vertice.exe --allow-read saves-native --allow-write saves-native
```

O campeão soma 68 pontos e 13.350 créditos. O comando `save` grava `saves-native/profile.json`. Para retomar, execute o binário com as duas permissões, digite `table 0` e depois `end`. Para recuperar um backup, use `krygo run examples/vertice/recover.kg --target native --allow-read saves-native --allow-write saves-native`. O perfil é compatível com o destino padrão.

## Salvar um perfil em JSON com gravação e replay

Com o destino padrão `rust`, use uma pasta nova para cada perfil. O pacote seleciona [profile.kg](profile.kg) pelo [manifesto](krygo.toml). Execute na raiz do repositório em Bash ou Zsh.

```sh
mkdir saves
krygo test examples/vertice
krygo run examples/vertice --allow-read saves --allow-write saves --record perfil.ktr < examples/vertice/season.txt
krygo replay examples/vertice perfil.ktr
krygo run examples/vertice --allow-read saves --allow-write saves
```

No PowerShell, para a primeira corrida, use `Get-Content examples/vertice/season.txt | krygo run examples/vertice --allow-read saves --allow-write saves --record perfil.ktr`.

Na última execução, digite `table 0` e depois `end`. O perfil já terá **68 pontos e 13.350 créditos**. Use `save` depois das próximas corridas. O comando `end` encerra sem salvar mudanças pendentes. O replay usa apenas a gravação para reproduzir as operações do perfil.

### Migrar e recuperar

- Para migrar uma sessão anterior, grave o histórico aceito em `saves/profile.v1`. Os marcadores `BEGIN VERTICE 1` e `END VERTICE 1` são opcionais como par. O histórico deve conter apenas operações `start`, `restart` e `race`. Abra o pacote e digite `save`. A migração preserva o arquivo antigo.
- O programa abre `profile.json` primeiro, verifica o formato e a versão 2, reprocessa os comandos e compara o saldo calculado com o gravado. Ele recusa consultas, operações inválidas, linhas acima de 512 caracteres e históricos com mais de 1.024 operações. As três copas, os prêmios já pagos e as medalhas são reconstruídos.
- Ao salvar um perfil modificado, o último arquivo válido vai para `profile.backup.json`. Se houver um problema, feche o jogo e rode o comando abaixo. Ele valida a cópia, preserva o arquivo atual como `profile.before-restore.json` e restaura a versão anterior. Se o arquivo de preservação já existir, mova-o para um local seguro antes de uma nova recuperação.

```sh
krygo run examples/vertice/recover.kg --allow-read saves --allow-write saves
```

Use a mesma pasta para leitura e gravação e uma sessão por vez. O saldo recalculado ajuda a detectar arquivos inconsistentes. Um histórico local editável não autentica resultados online.

## Rodar uma temporada só pelo terminal

O [programa original](main.kg) continua disponível sem permissões de arquivo. Na raiz do repositório, use Bash ou Zsh.

```sh
krygo test examples/vertice/main.kg
krygo run examples/vertice/main.kg --record litoral.ktr < examples/vertice/season.txt
krygo replay examples/vertice/main.kg litoral.ktr
```

No PowerShell, use o pipeline para fornecer as linhas de entrada.

```powershell
Get-Content examples/vertice/season.txt | krygo run examples/vertice/main.kg --record litoral.ktr
krygo replay examples/vertice/main.kg litoral.ktr
```

O arquivo de gravação precisa ter um nome novo. No [exemplo](season.txt), o jogador termina em primeiro, segundo e primeiro. A segunda etapa termina empatada em pontos e vitórias. A chegada mais recente coloca Rafa na liderança. A última prova devolve a liderança ao jogador, que termina com **68 pontos e 13.350 créditos**.

## Jogar pelo terminal

Execute `krygo run examples/vertice/main.kg` e envie uma linha de cada vez. Use `end` antes de fechar a entrada.

```text
start 0 0 7
race 0 costa 0 69000 me,bot0,bot1,bot2,bot3,bot4,bot5,bot6:dnf
table 0
save
end
```

| Comando | Comportamento |
| --- | --- |
| `start COPA CARRO SEMENTE [AJUSTES]` | Abre uma temporada, fixa o carro, a configuração e os sete adversários |
| `restart COPA CARRO SEMENTE [AJUSTES]` | Zera as etapas da copa escolhida, preservando carteira, melhor posição e eventos pagos |
| `race COPA EVENTO PISTA MS ORDEM` | Registra uma chegada na pista prevista. O tempo do jogador é dado em milissegundos positivos. |
| `table COPA` | Mostra o grid ou a classificação e a próxima pista |
| `save` | Grava o perfil V2 no pacote ou imprime o histórico V1 em `main.kg` |
| `end` | Exibe o saldo e encerra |

O carro usa um ID de 0 a 11. A semente vai de 0 a 1000000. Os nove ajustes opcionais, separados por vírgulas, representam motor, transmissão, pneus, diferencial, nitro, pintura, roda, aerofólio e balanço. O padrão é `0,0,0,0,0,0,0,1,0`. Os cinco primeiros níveis vão de 0 a 4. Os itens visuais chegam respectivamente a 7, 3 e 2. O balanço varia de −2 a 2.

Use um identificador de evento único, sem espaços, com até 100 caracteres. A ordem contém `me` e `bot0` até `bot6`, uma vez cada, separados por vírgulas. Marque abandonos no fim da lista com `:dnf`. Se o jogador abandonar, a etapa fica pendente. Uma linha inválida imprime o erro e preserva o estado anterior.

## Calendário e regras

| ID | Copa | Pistas em ordem | Voltas | Dificuldade |
| --- | --- | --- | --- | --- |
| 0 | Troféu Litoral | 0 Costa Azul · 6 Porto Leste · 4 Baía Carioca | 1 | Iniciante |
| 1 | Copa Noturna | 1 Tokyo Loop · 7 Silver Hills · 6 Porto Leste · 2 Monte Akari | 2 | Esporte |
| 2 | Mundial Vértice | 3 Red Canyon · 0 Costa Azul · 5 Alpes de Gelo · 4 Baía Carioca · 1 Tokyo Loop | 2 | Pro |

| Posição | 1ª | 2ª | 3ª | 4ª | 5ª | 6ª | 7ª | 8ª |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Pontos | 25 | 18 | 15 | 12 | 10 | 8 | 6 | 4 |
| Créditos | 5.000 | 3.350 | 2.350 | 1.700 | 1.250 | 925 | 650 | 400 |

Um abandono soma zero pontos. A classificação usa pontos, vitórias e melhor posição na última chegada, nessa ordem. Só a colocação do jogador na etapa gera créditos. O programa guarda o melhor resultado final de cada copa. A carteira e a lista de identificadores pagos são compartilhadas pelas três copas.

## Retomar uma sessão do terminal

Copie apenas as linhas entre `BEGIN VERTICE 1` e `END VERTICE 1` para um arquivo de texto. Para continuar em outro processo, envie essas linhas primeiro, acrescente novas corridas e finalize com `end`. O programa reconstrói o histórico e os pagamentos. Comandos rejeitados e consultas ficam fora do histórico.

Use `--record` e `replay` quando quiser verificar que uma execução reproduz exatamente as mesmas entradas e saídas. O histórico de comandos permite continuar uma copa. O `.ktr` serve para testar regressões.

Os dois formatos são locais e editáveis. Use dados fictícios e mantenha o arquivo de gravação privado. Este exemplo não autentica resultados de partidas online.

## Código

- [calendar.kg](calendar.kg) define copas, configurações, nomes e seleção dos carros dos bots.
- [championship.kg](championship.kg) valida etapas, calcula a classificação e registra prêmios e medalhas.
- [commands.kg](commands.kg) interpreta os comandos e apresenta o placar.
- [main.kg](main.kg) mantém o perfil e o histórico da sessão no terminal.
- [saves.kg](saves.kg) valida, migra e armazena perfis.
- [profile.kg](profile.kg) retoma a sessão em disco e [recover.kg](recover.kg) recupera a cópia anterior.

## API local em Krygo 0.4

O [servidor](api.kg) usa o mesmo histórico e as mesmas regras de pagamento da aplicação de terminal. Inicie com uma pasta nova. Evite abrir outra sessão sobre a mesma pasta enquanto o servidor estiver ativo.

```sh
mkdir api-saves
krygo run examples/vertice/api.kg --allow-listen 127.0.0.1:8080 --allow-read api-saves --allow-write api-saves
```

Em outro terminal Bash ou Zsh, registre a inscrição e a primeira vitória.

```sh
curl http://127.0.0.1:8080/health
curl -H 'Content-Type: application/json' -d '{"command":"start 0 0 7"}' http://127.0.0.1:8080/commands
curl -H 'Content-Type: application/json' -d '{"command":"race 0 costa 0 69000 me,bot0,bot1,bot2,bot3,bot4,bot5,bot6"}' http://127.0.0.1:8080/commands
curl http://127.0.0.1:8080/profile
```

A consulta final devolve o histórico e `5000` créditos. O servidor grava cada operação aceita. Repetir a chegada gera HTTP 409 sem outro pagamento. O corpo de `POST /commands` deve conter uma propriedade `command` do tipo string. O serviço responde com 400 para um JSON inválido, 415 para um tipo de conteúdo incompatível e 500 para falhas de armazenamento.

A API é uma demonstração local sem autenticação ou TLS. Mantenha o endereço de loopback e use Ctrl+C para encerrar. A integração com o jogo do navegador continua separada. O [teste de integração](../../tests/server.py) executa uma temporada completa em uma porta temporária e repete a sessão sem o diretório de dados.
