use crate::framebuffer::Framebuffer;

impl Framebuffer {
    /// Dibuja una línea entre dos puntos con el algoritmo de Bresenham.
    ///
    /// La formulación simétrica permite recorrer los ocho octantes y usa
    /// exclusivamente sumas, restas, comparaciones y multiplicación entera.
    pub fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32) {
        let dx = (x1 - x0).abs();
        let step_x = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let step_y = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            self.point(x0, y0);

            if x0 == x1 && y0 == y1 {
                break;
            }

            let double_error = 2 * error;
            if double_error >= dy {
                error += dy;
                x0 += step_x;
            }
            if double_error <= dx {
                error += dx;
                y0 += step_y;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::framebuffer::Framebuffer;

    fn colored_points(framebuffer: &Framebuffer) -> Vec<(i32, i32)> {
        let mut points = Vec::new();
        for y in 0..framebuffer.height {
            for x in 0..framebuffer.width {
                if framebuffer.buffer[y * framebuffer.width + x] == 0xFFFFFF {
                    points.push((x as i32, y as i32));
                }
            }
        }
        points
    }

    #[test]
    fn draws_a_known_shallow_line() {
        let mut framebuffer = Framebuffer::new(8, 6);
        framebuffer.draw_line(1, 1, 6, 3);

        assert_eq!(
            colored_points(&framebuffer),
            vec![(1, 1), (2, 1), (3, 2), (4, 2), (5, 3), (6, 3)]
        );
    }

    #[test]
    fn draws_every_octant_with_both_endpoints() {
        let cases = [
            ((2, 2), (8, 4)),
            ((2, 2), (4, 8)),
            ((8, 2), (6, 8)),
            ((8, 2), (2, 4)),
            ((8, 8), (2, 6)),
            ((8, 8), (6, 2)),
            ((2, 8), (4, 2)),
            ((2, 8), (8, 6)),
        ];

        for ((x0, y0), (x1, y1)) in cases {
            let mut framebuffer = Framebuffer::new(11, 11);
            framebuffer.draw_line(x0, y0, x1, y1);
            let points = colored_points(&framebuffer);

            assert!(points.contains(&(x0, y0)));
            assert!(points.contains(&(x1, y1)));
            assert_eq!(
                points.len(),
                (x1 - x0).abs().max((y1 - y0).abs()) as usize + 1
            );
        }
    }

    #[test]
    fn draws_horizontal_vertical_and_single_point_lines() {
        let cases = [((1, 3), (7, 3)), ((3, 1), (3, 7)), ((4, 4), (4, 4))];

        for ((x0, y0), (x1, y1)) in cases {
            let mut framebuffer = Framebuffer::new(9, 9);
            framebuffer.draw_line(x0, y0, x1, y1);

            assert_eq!(
                colored_points(&framebuffer).len(),
                (x1 - x0).abs().max((y1 - y0).abs()) as usize + 1
            );
        }
    }
}
