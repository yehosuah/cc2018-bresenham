use std::fs::File;
use std::io::{BufWriter, Write};

use crate::framebuffer::Framebuffer;

const FILE_HEADER_SIZE: u32 = 14;
const INFO_HEADER_SIZE: u32 = 40;
const PIXEL_OFFSET: u32 = FILE_HEADER_SIZE + INFO_HEADER_SIZE;
const BYTES_PER_PIXEL: usize = 3;

pub trait WriteBmp {
    fn render_buffer(&self, file_path: &str) -> std::io::Result<()>;
}

impl WriteBmp for Framebuffer {
    fn render_buffer(&self, file_path: &str) -> std::io::Result<()> {
        write_bmp_file(file_path, &self.buffer, self.width, self.height)
    }
}

fn write_bmp_file(
    file_path: &str,
    buffer: &[u32],
    width: usize,
    height: usize,
) -> std::io::Result<()> {
    let row_bytes = width * BYTES_PER_PIXEL;
    let padding_size = (4 - row_bytes % 4) % 4;
    let pixel_data_size = (row_bytes + padding_size) * height;
    let file_size = PIXEL_OFFSET + pixel_data_size as u32;

    let mut file = BufWriter::new(File::create(file_path)?);

    file.write_all(b"BM")?;
    file.write_all(&file_size.to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;
    file.write_all(&PIXEL_OFFSET.to_le_bytes())?;

    file.write_all(&INFO_HEADER_SIZE.to_le_bytes())?;
    file.write_all(&(width as i32).to_le_bytes())?;
    file.write_all(&(height as i32).to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&24u16.to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;
    file.write_all(&(pixel_data_size as u32).to_le_bytes())?;
    file.write_all(&0i32.to_le_bytes())?;
    file.write_all(&0i32.to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;

    let padding = [0u8; 3];
    for y in (0..height).rev() {
        for x in 0..width {
            let rgb = buffer[y * width + x];
            let bgr = [rgb as u8, (rgb >> 8) as u8, (rgb >> 16) as u8];
            file.write_all(&bgr)?;
        }
        file.write_all(&padding[..padding_size])?;
    }

    file.flush()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::WriteBmp;
    use crate::framebuffer::Framebuffer;

    #[test]
    fn writes_a_valid_padded_24_bit_bmp() {
        let mut framebuffer = Framebuffer::new(3, 2);
        framebuffer.set_current_color(0x112233);
        framebuffer.point(0, 0);

        let path =
            std::env::temp_dir().join(format!("bresenham-bmp-test-{}.bmp", std::process::id()));
        framebuffer
            .render_buffer(path.to_str().expect("valid temporary path"))
            .expect("BMP should be written");

        let bytes = fs::read(&path).expect("BMP should be readable");
        fs::remove_file(path).expect("temporary BMP should be removed");

        assert_eq!(&bytes[0..2], b"BM");
        assert_eq!(u32::from_le_bytes(bytes[2..6].try_into().unwrap()), 78);
        assert_eq!(u32::from_le_bytes(bytes[10..14].try_into().unwrap()), 54);
        assert_eq!(u16::from_le_bytes(bytes[28..30].try_into().unwrap()), 24);
    }
}
