//! PNG da pasta icons. São pretos, então são pintados para aparecer na barra escura.

use gdk_pixbuf::Pixbuf;
use gtk4::gio::MemoryInputStream;
use gtk4::glib::Bytes;
use gtk4::gdk::Texture;
use gtk4::Image;

const SIZE: i32 = 18;
const LIGHT: (u8, u8, u8) = (205, 214, 244);
const PLAY: (u8, u8, u8) = (166, 227, 161);

pub fn recent() -> Image {
    paint(include_bytes!("../icons/file.png"), LIGHT)
}

pub fn files() -> Image {
    paint(include_bytes!("../icons/folder.png"), LIGHT)
}

pub fn settings() -> Image {
    paint(include_bytes!("../icons/settings.png"), LIGHT)
}

pub fn organize() -> Image {
    paint(include_bytes!("../icons/task.png"), LIGHT)
}

pub fn compile() -> Image {
    paint(include_bytes!("../icons/config.png"), LIGHT)
}

pub fn terminal() -> Image {
    paint(include_bytes!("../icons/terminals.png"), LIGHT)
}

pub fn run() -> Image {
    paint(include_bytes!("../icons/play-button-arrowhead.png"), PLAY)
}

pub fn checkpoint() -> Image {
    paint(include_bytes!("../icons/flag.png"), PLAY)
}

fn paint(bytes: &'static [u8], color: (u8, u8, u8)) -> Image {
    let Some(pixbuf) = load(bytes) else {
        return Image::new();
    };
    recolor(&pixbuf, color);
    let texture = Texture::for_pixbuf(&pixbuf);
    Image::from_paintable(Some(&texture))
}

fn load(bytes: &'static [u8]) -> Option<Pixbuf> {
    let stream = MemoryInputStream::from_bytes(&Bytes::from_static(bytes));
    let none = None::<&gtk4::gio::Cancellable>;
    Pixbuf::from_stream_at_scale(&stream, SIZE, SIZE, true, none).ok()
}

fn recolor(pixbuf: &Pixbuf, color: (u8, u8, u8)) {
    let (red, green, blue) = color;
    for y in 0..pixbuf.height() as u32 {
        recolor_row(pixbuf, y, red, green, blue);
    }
}

fn recolor_row(pixbuf: &Pixbuf, y: u32, red: u8, green: u8, blue: u8) {
    for x in 0..pixbuf.width() as u32 {
        pixbuf.put_pixel(x, y, red, green, blue, alpha_at(pixbuf, x, y));
    }
}

fn alpha_at(pixbuf: &Pixbuf, x: u32, y: u32) -> u8 {
    let channels = pixbuf.n_channels() as usize;
    if channels < 4 {
        return 255;
    }
    // A fatia só é lida aqui e descartada antes de qualquer outra chamada.
    unsafe {
        let stride = pixbuf.rowstride() as usize;
        let pixels = pixbuf.pixels();
        pixels[y as usize * stride + x as usize * channels + 3]
    }
}
