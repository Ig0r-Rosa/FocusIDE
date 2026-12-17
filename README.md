# FocusIDE

### Menos distração. Mais foco no que você está construindo.

FocusIDE é uma IDE leve para Linux feita para quem quer abrir um projeto, editar código e executar suas tarefas sem transformar a tela em um painel de controle. Uma janela compacta, um arquivo por vez e os comandos do seu projeto sempre à mão.

![FocusIDE em uso: edição de HTML ao lado de um agente no terminal integrado](assets/ExemploUso.png)

## Uma IDE que sai do caminho

O FocusIDE parte de uma ideia simples: **a ferramenta deve acompanhar o seu fluxo, não competir pela sua atenção**.

- **Interface enxuta:** barra de ações, navegador do projeto e editor, sem excesso de painéis.
- **Seu projeto, suas ferramentas:** compilar, executar, instalar e tarefas extras são scripts `.sh` do próprio projeto. Edite-os e adapte o fluxo ao seu jeito.
- **Terminal de verdade:** use o terminal integrado para comandos, REPLs e agentes de programação que você já utiliza.
- **Leve no processo:** sem sistema próprio de plugins ou fluxo obrigatório de projeto; os arquivos e scripts continuam sendo seus.

## Veja em ação

A imagem mostra o editor com um arquivo HTML e um agente de programação executando no terminal integrado. Você pode pedir ajuda ao agente e continuar trabalhando no mesmo projeto, sem trocar de janela.

[![Assista à apresentação do FocusIDE no YouTube](https://img.youtube.com/vi/KrJf-5mtAKs/hqdefault.jpg)](https://youtu.be/KrJf-5mtAKs)

▶️ [Assistir à apresentação do FocusIDE no YouTube](https://youtu.be/KrJf-5mtAKs)

## O que você pode fazer

- Editar arquivos com realce de sintaxe, indentação automática e ajuste do tamanho da fonte.
- Escolher entre três cores para a interface: preto, azul padrão ou bordô.
- Navegar pelos arquivos do projeto, favoritar itens e reabrir arquivos recentes.
- Criar um **checkpoint local** antes de uma mudança e consultar o que foi alterado depois.
- Abrir Markdown em preview com imagens e links internos; alternar entre preview e edição.
- Abrir HTML como texto e usar **Visualizar HTML** para ver a página dentro da IDE, sem as margens do editor. Links externos abrem no navegador do sistema.
- Executar os scripts do projeto com os botões **Compilar**, **Executar** e **Scripts**.
- Abrir um terminal na pasta do projeto e usar ferramentas de linha de comando ou agentes de código.
- Criar projetos a partir dos templates de **C++**, **Rust**, **Python** e **JavaScript**, ou começar vazio.

O checkpoint é uma cópia local para comparação rápida — **não substitui Git nem cria commits**.

## Instalação e execução

O FocusIDE é um aplicativo GTK para Linux. Para compilar, instale Rust/Cargo e as bibliotecas de desenvolvimento GTK 4, GtkSourceView 5, WebKitGTK 6 e VTE 4 exigidas pelas dependências do projeto.

Com as dependências instaladas:

```bash
git clone https://github.com/Ig0r-Rosa/FocusIDE.git
cd FocusIDE
./scripts/run.sh
```

`run.sh` compila a versão de produção e abre a IDE. Para apenas compilar:

```bash
./scripts/build.sh
```

Também é possível compilar em modo de desenvolvimento com `cargo run`.

## Comece um projeto

1. Abra o FocusIDE e escolha **Abrir pasta** para usar um projeto existente ou **Novo** para criar um.
2. Em **Novo**, escolha um projeto vazio ou um template de C++, Rust, Python ou JavaScript.
3. Abra um arquivo pelo botão **Projeto**. Use o menu de contexto para ações como favoritar, renomear ou remover.
4. Configure como compilar e executar criando ou editando os scripts em `scripts/`.

Cada template inclui um exemplo inicial e scripts de execução/verificação. Os scripts ficam dentro do projeto: você pode adaptá-los, adicionar dependências e criar novas ações no menu **Scripts**.

### Estrutura de scripts

| Arquivo | Ação |
|---|---|
| `scripts/build.sh` | **Compilar** |
| `scripts/run.sh` | **Executar** |
| `scripts/terminal.sh` | **Terminal**, se o projeto tiver esse script |
| Outros arquivos `.sh` | Menu **Scripts** |

Os botões de compilar e executar usam os scripts do projeto — assim, você decide quais comandos e ferramentas fazem sentido para cada linguagem.

## Use seu agente no terminal integrado

O FocusIDE não prende você a um assistente específico. Abra o terminal com **Ctrl+`**, confirme que ele está na pasta do projeto e execute o agente de linha de comando que já usa, por exemplo:

```bash
opencode
```

Também é possível usar outras ferramentas instaladas no seu sistema, como Claude Code ou Codex. Faça a instalação e autenticação dessas ferramentas separadamente; o FocusIDE fornece o terminal e o contexto do projeto, não as contas ou serviços do agente.

Uma forma prática de trabalhar é pedir ao agente uma mudança pequena e específica, revisar o diff no editor e executar os testes pelo terminal ou pelo script **Compilar**.

## Atalhos padrão

| Atalho | Ação |
|---|---|
| `Ctrl+R` | Executar |
| `Ctrl+B` | Compilar |
| `Ctrl+O` | Organizar código |
| `Ctrl+P` | Abrir Projeto |
| `Ctrl+E` | Recentes |
| `Ctrl+T` | Criar checkpoint |
| `Ctrl+\`` | Abrir/fechar Terminal |
| `Ctrl+V` ou `Ctrl+Shift+V` | Colar no terminal integrado |
| `Ctrl+S` | Abrir/fechar menu Scripts |
| `Ctrl+W` | Configurações |
| `Ctrl+Shift+P` | Sair do projeto |
| `Ctrl+=` / `Ctrl+-` | Aumentar / diminuir a fonte |
| `Ctrl+M` | Alternar preview e edição de Markdown/HTML |
| `Ctrl+1` … `Ctrl+9` | Abrir arquivos recentes |
| `Ctrl+Alt+1` … `Ctrl+Alt+9` | Abrir arquivos alterados recentemente |

Os atalhos das ações da barra podem ser personalizados em **Configurações → Atalhos**. `Ctrl+S` abre o menu de scripts; os arquivos são salvos automaticamente.

## Filosofia em uma frase

**Abra o projeto. Faça o trabalho. Deixe a IDE sair do caminho.**

## Instalar como aplicativo no Linux

Para instalar o FocusIDE no menu de aplicativos, com ícone e integração para abrir pastas, clone o repositório e execute o instalador:

```bash
git clone https://github.com/Ig0r-Rosa/FocusIDE.git
cd FocusIDE
./instalar.sh
```

O script instala as dependências de compilação disponíveis para a distribuição (Arch/Manjaro, Debian/Ubuntu, Fedora ou openSUSE), compila a versão release e instala o comando `focuside`, o ícone e o lançador do aplicativo. Ele pode pedir sua senha para instalar pacotes e arquivos do sistema.

Depois da instalação:

- Abra **FocusIDE** pelo menu de aplicativos.
- No Nautilus, clique com o botão direito em uma pasta e escolha **Abrir com FocusIDE**.
- No terminal, abra a pasta atual ou outra pasta como projeto:

  ```bash
  focuside .
  focuside ~/Projetos/meu-projeto
  ```

O FocusIDE aparece como uma opção para diretórios, mas **não é definido como aplicativo padrão** para pastas nem para URLs `file://`.
