/// Framebuffer RGB con colores codificados como `0xRRGGBB`.
pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub buffer: Vec<u32>,
    background_color: u32,
    current_color: u32,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            buffer: vec![0; width * height],
            background_color: 0x000000,
            current_color: 0xFFFFFF,
        }
    }

    pub fn clear(&mut self) {
        self.buffer.fill(self.background_color);
    }

    /// Dibuja un píxel si las coordenadas están dentro del framebuffer.
    pub fn point(&mut self, x: i32, y: i32) {
        if x < 0 || y < 0 {
            return;
        }

        let (x, y) = (x as usize, y as usize);
        if x < self.width && y < self.height {
            self.buffer[y * self.width + x] = self.current_color;
        }
    }

    pub fn set_background_color(&mut self, color: u32) {
        self.background_color = color & 0x00FF_FFFF;
    }

    pub fn set_current_color(&mut self, color: u32) {
        self.current_color = color & 0x00FF_FFFF;
    }
}

#[cfg(test)]
mod tests {
    use super::Framebuffer;

    #[test]
    fn point_ignores_coordinates_outside_the_framebuffer() {
        let mut framebuffer = Framebuffer::new(2, 2);
        framebuffer.set_background_color(0x123456);
        framebuffer.clear();
        framebuffer.set_current_color(0xFFFFFF);

        framebuffer.point(-1, 0);
        framebuffer.point(0, -1);
        framebuffer.point(2, 0);
        framebuffer.point(0, 2);

        assert_eq!(framebuffer.buffer, vec![0x123456; 4]);
    }
}
