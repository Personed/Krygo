# Primeiros passos com Krygo

A Krygo compila arquivos `.kg` para executáveis nativos. Nesta primeira versão, o compilador verifica tipos e efeitos, traduz o programa para Rust e usa o `rustc` para gerar o executável. Você precisa de Rust 1.80 ou mais recente, Cargo e um linker nativo para compilar.

## Rode um exemplo

Na pasta do projeto, execute os comandos abaixo.

```sh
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

Gravações contêm todos os dados lidos e impressos, sem criptografia. Evite informações sensíveis. O replay atual cobre terminal e relógio em programas sequenciais.

[Guia da linguagem](language.md) · [Formato das sessões](replay.md) · [Planos para as próximas versões](roadmap.md)
