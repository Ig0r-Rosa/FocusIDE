# FocusIDE

IDE mínima em Rust para Linux: uma barra fina e um editor. Um arquivo por vez. A janela abre no tamanho normal.

Para compilar e abrir:

```bash
./scripts/run.sh
```

Só compilar: `./scripts/build.sh`.

Compilar, rodar e abrir o terminal são scripts `.sh` do próprio projeto. Dá para editar esses scripts e acrescentar outros.

## A tela

```
[ Recentes ] [ Arquivos ] [ Config ]    nome-da-pasta    [ Scripts ▾ ] [ Checkpoint ] [ Terminal ] [ Compilar ] [ Executar ]
------------------------------------------------------------------------------------------------
  12 |  código
```

| Botão | O que faz |
|---|---|
| Recentes | Os 9 últimos arquivos, em grade 3×3 |
| Projeto | Grade da pasta, com favoritos na frente |
| Config | Cor, fonte e projeto novo |
| Checkpoint | Guarda uma cópia local do arquivo e marca o que mudou depois |
| Scripts ▾ | Roda outros `.sh` além dos três padrão |
| Terminal | Abre o terminal do sistema na pasta do projeto |
| Compilar | Roda o script de compilar |
| Executar | Roda o script que abre o programa compilado |

## Scripts

Na raiz do projeto existe a pasta `scripts/`.

| Arquivo | Botão |
|---|---|
| `terminal.sh` | Terminal |
| `build.sh` | Compilar |
| `run.sh` | Executar |
| Qualquer outro `.sh` | Menu Scripts ▾ |

O Checkpoint não é git. É só uma cópia local para ver o que mudou desde o último clique.

## Templates

Projeto novo copia uma pasta de `templates/`. Cada uma já vem com código, `scripts/` e a lista do que instalar.

| Pasta | Igual a | Precisa de |
|---|---|---|
| `templates/TemplateCpp` | `~/Projetos/TemplateCpp` | `gcc` |
| `templates/TemplateRust` | `~/Projetos/TemplateRust` | `rust` |

`scripts/instalar.sh` lê `scripts/requirements.txt`, instala o que falta e atualiza se já houver versão nova.

O plano de construção está em [PLANEJAMENTO.md](PLANEJAMENTO.md).
