#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

as_root() {
    if [[ "${EUID}" -eq 0 ]]; then
        "$@"
    else
        sudo "$@"
    fi
}

install_dependencies() {
    if [[ ! -r /etc/os-release ]]; then
        echo "Não consegui identificar a distribuição Linux." >&2
        exit 1
    fi
    # shellcheck disable=SC1091
    source /etc/os-release
    local family="${ID:-} ${ID_LIKE:-}"

    case " ${family,,} " in
        *" arch "*|*" manjaro "*|*" endeavouros "*)
            as_root pacman -S --needed --noconfirm \
                base-devel rust gtk4 gtksourceview5 webkitgtk-6.0 vte4
            ;;
        *" debian "*|*" ubuntu "*|*" linuxmint "*)
            as_root apt-get update
            as_root apt-get install -y \
                build-essential cargo rustc pkg-config \
                libgtk-4-dev libgtksourceview-5-dev \
                libwebkitgtk-6.0-dev libvte-2.91-gtk4-dev
            ;;
        *" fedora "*|*" rhel "*|*" rocky "*|*" almalinux "*)
            as_root dnf install -y \
                gcc gcc-c++ make cargo rust pkgconf-pkg-config \
                gtk4-devel gtksourceview5-devel \
                webkitgtk6.0-devel vte291-gtk4-devel
            ;;
        *" opensuse "*|*" suse "*)
            as_root zypper --non-interactive install \
                gcc gcc-c++ make cargo rust pkg-config \
                gtk4-devel gtksourceview5-devel \
                webkit2gtk3-devel vte-2_91-gtk4-devel
            ;;
        *)
            cat >&2 <<EOF
Distribuição não reconhecida: ${PRETTY_NAME:-${ID:-desconhecida}}.
Instale Rust/Cargo, GTK 4.12+, GtkSourceView 5, WebKitGTK 6 e VTE 4
com o gerenciador de pacotes da sua distribuição e execute este script novamente.
EOF
            exit 1
            ;;
    esac
}

install_dependencies

if ! command -v cargo >/dev/null 2>&1; then
    echo "Cargo não foi encontrado após instalar as dependências." >&2
    exit 1
fi

echo "Compilando FocusIDE em modo release..."
cargo build --release

echo "Instalando o executável, ícone e integração com o desktop..."
as_root install -Dm755 target/release/focuside /usr/local/bin/focuside
as_root install -Dm644 icons/FocusIDE.png \
    /usr/local/share/icons/hicolor/256x256/apps/focuside.png
as_root install -d /usr/local/share/applications
desktop_file="$(mktemp)"
trap 'rm -f "$desktop_file"' EXIT
cat >"$desktop_file" <<'EOF'
[Desktop Entry]
Type=Application
Name=FocusIDE
GenericName=IDE
Comment=Editor de código leve e focado em projetos
Exec=focuside %f
TryExec=focuside
Icon=focuside
Terminal=false
Categories=Development;IDE;TextEditor;
MimeType=inode/directory;
StartupNotify=true
EOF
as_root install -Dm644 "$desktop_file" \
    /usr/local/share/applications/focuside.desktop

if command -v update-desktop-database >/dev/null 2>&1; then
    as_root update-desktop-database /usr/local/share/applications
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    as_root gtk-update-icon-cache -f -t /usr/local/share/icons/hicolor || true
fi

cat <<'EOF'

FocusIDE instalado!
- Abra pelo menu de aplicativos ou execute: focuside
- Abra um projeto pelo terminal: focuside /caminho/da/pasta
- Para abrir a pasta pelo gerenciador de arquivos, use "Abrir com FocusIDE".

O instalador não define o FocusIDE como aplicativo padrão para pastas ou URLs file://.
EOF
