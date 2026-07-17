mod bmp;
mod framebuffer;
mod line;

use crate::bmp::WriteBmp;
use crate::framebuffer::Framebuffer;

fn main() {
    let mut framebuffer = Framebuffer::new(800, 600);
    framebuffer.set_background_color(0x10131A);
    framebuffer.clear();

    draw_frame(&mut framebuffer);
    draw_all_octants(&mut framebuffer);

    framebuffer
        .render_buffer("out.bmp")
        .expect("no se pudo escribir out.bmp");
    println!("Framebuffer guardado en out.bmp");
}

fn draw_frame(framebuffer: &mut Framebuffer) {
    framebuffer.set_current_color(0x596273);
    framebuffer.draw_line(40, 30, 759, 30);
    framebuffer.draw_line(759, 30, 759, 569);
    framebuffer.draw_line(759, 569, 40, 569);
    framebuffer.draw_line(40, 569, 40, 30);

    framebuffer.set_current_color(0x2A3140);
    framebuffer.draw_line(400, 55, 400, 544);
    framebuffer.draw_line(75, 300, 724, 300);
}

fn draw_all_octants(framebuffer: &mut Framebuffer) {
    let center = (400, 300);
    let lines = [
        ((735, 205), 0xFF5D73),
        ((525, 50), 0xFF9F43),
        ((275, 50), 0xFFE66D),
        ((65, 205), 0x6BCB77),
        ((65, 395), 0x4D96FF),
        ((275, 550), 0x845EC2),
        ((525, 550), 0xD65DB1),
        ((735, 395), 0xFF6F91),
    ];

    for ((x, y), color) in lines {
        framebuffer.set_current_color(color);
        framebuffer.draw_line(center.0, center.1, x, y);
    }

    framebuffer.set_current_color(0xFFFFFF);
    framebuffer.draw_line(392, 300, 408, 300);
    framebuffer.draw_line(400, 292, 400, 308);
}
