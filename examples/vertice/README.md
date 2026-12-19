# Vértice · Campeonatos em Krygo

Programa de terminal para registrar as chegadas e acompanhar a classificação de três campeonatos. A lógica de calendário, grid, premiação, desempate e retomada está nos arquivos `.kg`. O programa recebe os resultados de cada prova. A física da corrida, o perfil do navegador e o servidor do jogo continuam separados.

## Rodar uma temporada

Com a Krygo 0.2.0 instalada, execute na raiz do repositório em Bash ou Zsh.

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
| `save` | Imprime as operações aceitas entre os marcadores de início e fim |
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

## Salvar e retomar

Copie apenas as linhas entre `BEGIN VERTICE 1` e `END VERTICE 1` para um arquivo de texto. Para continuar em outro processo, envie essas linhas primeiro, acrescente novas corridas e finalize com `end`. O programa reconstrói o histórico e os pagamentos. Comandos rejeitados e consultas ficam fora do histórico.

Use `--record` e `replay` quando quiser verificar que uma execução reproduz exatamente as mesmas entradas e saídas. O histórico de comandos permite continuar uma copa. O `.ktr` serve para testar regressões.

Os dois formatos são locais e editáveis. Use dados fictícios e mantenha o arquivo de gravação privado. Este exemplo não autentica resultados de partidas online.

## Código

- [calendar.kg](calendar.kg) define copas, configurações, nomes e seleção dos carros dos bots.
- [championship.kg](championship.kg) valida etapas, calcula a classificação e registra prêmios e medalhas.
- [commands.kg](commands.kg) interpreta os comandos e apresenta o placar.
- [main.kg](main.kg) mantém o perfil e o histórico da sessão.
