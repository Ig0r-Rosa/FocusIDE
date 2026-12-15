# FocusIDE — ideia e plano

IDE de uma tela só: barra fina em cima, editor embaixo. Feita em Rust, para Linux.

Fontes: `ideia gemini.pdf` (conversa) e `focuside_minimalist_rust_ide_prototype.html` (visual). O HTML é só desenho. O app de verdade não usa essa página.

## O que é

| | |
|---|---|
| Nome | FocusIDE |
| Para quem | Quem quer editar, compilar e rodar sem menu cheio |
| Um arquivo por vez | Sem abas |
| Compilar e rodar | Scripts `.sh` do próprio projeto, editáveis |
| Checkpoint | Cópia local do arquivo. Não é git |
| Fora do app | Depurador, plugins, IA embutida, vários arquivos abertos |

A IA, se quiser, entra pelo script do botão Terminal. O app só abre o terminal do sistema na pasta do projeto.

## A tela

```
[ Recentes ] [ Arquivos ] [ Config ]    nome-da-pasta    [ Scripts ▾ ] [ Checkpoint ] [ Terminal ] [ Compilar ] [ Executar ]
------------------------------------------------------------------------------------------------
  12 |  código
  13 |  código
```

| Lugar | O que mostra |
|---|---|
| Esquerda | 3 botões: Recentes, Arquivos, Config |
| Centro | Nome da pasta raiz, sempre no meio da barra inteira |
| Direita | Menu de scripts extras, Checkpoint, Terminal, Compilar, Executar |
| Abaixo | O editor, ocupando o resto da janela |
| Rodapé fino | Linha, coluna e linguagem do arquivo aberto |

## Botões

| Botão | Abre | Regra |
|---|---|---|
| Recentes | Grade 3×3 | Só os 9 últimos editados. Sem rolagem |
| Projeto | Grade da pasta atual | Favoritos na frente. Voltar, trocar, novo arquivo e nova pasta |
| Config | Aparência, scripts e projeto novo | Cor de fundo, fonte, templates |
| Checkpoint | Cópia do arquivo atual | Depois marca linha nova (verde) e linha mudada (amarelo) |
| Scripts ▾ | Outros `.sh` da pasta `scripts/` | Fica à esquerda do Checkpoint. Os 3 nomes padrão não entram aqui |
| Terminal | `scripts/terminal.sh` | Abre o terminal do sistema na raiz. O script pode chamar um agente |
| Compilar | `scripts/build.sh` | O script compila. O app não sabe a linguagem |
| Executar | `scripts/run.sh` | O script abre o que foi compilado |

Checkpoint também guarda hora e permite voltar para a cópia salva.

## Pasta `scripts/`

Ao criar um projeto, a IDE cria a pasta `scripts/` na raiz, com os 3 arquivos padrão. Ao abrir um projeto sem essa pasta, cria os 3 também. Se o arquivo já existir, não mexe no que o usuário escreveu.

| Arquivo | Botão fixo |
|---|---|
| `scripts/terminal.sh` | Terminal |
| `scripts/build.sh` | Compilar |
| `scripts/run.sh` | Executar |
| Qualquer outro `.sh` nessa pasta | Só no menu Scripts ▾ |

| No menu | O que faz |
|---|---|
| Nome de um script extra | Roda esse `.sh` na raiz do projeto |
| Novo script | Pede o nome, cria o arquivo em `scripts/` e abre no editor |

## Onde cada coisa fica

| Dado | Lugar | Exemplo |
|---|---|---|
| Tema, fonte, último projeto | Pasta do usuário | `~/.config/focuside/config.toml` |
| Cópias do checkpoint | Dentro do projeto | `.focuside/checkpoints/` |
| Lista dos 9 recentes | Dentro do projeto | `.focuside/recentes.txt` |
| Scripts padrão e extras | Pasta `scripts/` na raiz do projeto | `terminal.sh`, `build.sh`, `run.sh` e os outros `.sh` |

`.focuside/` é do app. O projeto do usuário pode ignorar essa pasta no git dele.

## Como construir

Linux primeiro. Janela com GTK 4. O texto usa o editor pronto do GTK (GtkSourceView): número de linha, cores e desfazer já vêm prontos. Escrever um editor do zero atrasaria o resto.

| Peça | Ferramenta |
|---|---|
| Janela e botões | GTK 4 |
| Editor | GtkSourceView |
| Linguagem | Rust |
| Ler e gravar arquivo | Biblioteca padrão do Rust |
| Chamar os `.sh` | Processo do sistema |
| Comparar checkpoint | Linha com linha |

## Etapas

Cada etapa só começa quando a anterior abre e fecha sem quebrar.

| Etapa | Entrega | Pronto quando |
|---|---|---|
| 0 | Janela vazia com a barra | Abre e fecha |
| 1 | Abrir uma pasta e editar um arquivo | Salva no disco |
| 2 | Recentes 3×3 e árvore | Troca o arquivo aberto |
| 3 | Pasta `scripts/`, os 3 botões e o menu Scripts ▾ | Cria a pasta, roda os padrão e um script extra |
| 4 | Checkpoint | Marca verde/amarelo e restaura a cópia |
| 5 | Config | Muda cor e fonte, cria projeto a partir de template |

Templates da etapa 5. Criar um projeto copia a pasta inteira.

| Pasta | Base | O que já vem |
|---|---|---|
| `templates/TemplateCpp` | `~/Projetos/TemplateCpp` | `main.cpp`, `scripts/`, saída em `compilado/` |
| `templates/TemplateRust` | `~/Projetos/TemplateRust` | `Cargo.toml`, `src/main.rs`, `scripts/`, saída em `compilado/` |

Dentro de `scripts/` de cada template:

| Arquivo | Função |
|---|---|
| `requirements.txt` | Pacotes necessários, um por linha |
| `instalar.sh` | Instala o que falta e atualiza se já existir versão nova |
| `build.sh` | Compila. Se o compilador não existir, chama `instalar.sh` |
| `run.sh` | Abre o `compilado/executavel` |
| `terminal.sh` | Abre o terminal do sistema na pasta do projeto |

## Pastas do código

Um arquivo por assunto. Funções curtas.

```
src/
  main.rs          liga o app
  app.rs           janela
  bar.rs           barra de cima
  editor.rs        texto
  files.rs         árvore e recentes
  scripts.rs       pasta scripts/, botões e menu extra
  checkpoint.rs    cópia e comparação
  settings.rs      tema, fonte, projeto novo
templates/         modelos da etapa 5
```

## Combinado antes de codar

| Ponto | Proposta |
|---|---|
| Sistema | Linux |
| Janela | Abre no tamanho normal (1100×700), sem maximizar |
| Visual | GTK 4, no estilo do protótipo (fundo escuro) |
| Arquivos abertos | Um |
| Checkpoint | Por arquivo, não do projeto inteiro |
| Terminal | App de terminal do sistema, não um painel dentro da IDE |
| Compilar / Executar | Só rodam o `.sh` padrão. A saída aparece num aviso curto |
| Scripts extras | Ficam em `scripts/`, no menu à esquerda do Checkpoint. Clicar roda |

Se algum ponto dessa tabela mudar, o plano muda junto. O repositório git fica para você criar.
