use crate::color::Color;

fn to_byte(channel: f64) -> u8 {
    (channel * 255.0).round().clamp(0.0, 255.0) as u8
}

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pixels: Vec<Vec<Color>>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        let pixels = vec![vec![Color::new(0.0, 0.0, 0.0); width]; height];
        Canvas {
            width,
            height,
            pixels,
        }
    }

    pub fn write_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x < self.width && y < self.height {
            self.pixels[y][x] = color;
        }
    }

    // fn pixel_at(&self, x: usize, y: usize) -> Color {
    //     if x < self.width && y < self.height {
    //         self.pixels[y][x]
    //     } else {
    //         Color::new(0.0, 0.0, 0.0)
    //     }
    // }

    pub fn to_ppm(&self) -> String {
        let mut ppm = String::new();
        ppm.push_str(&format!("P3\n{} {}\n255\n", self.width, self.height));
        for row in &self.pixels {
            let mut line = String::new();
            for color in row {
                for channel in [color.red, color.green, color.blue].map(to_byte) {
                    let value = channel.to_string();
                    let separator_len = if line.is_empty() { 0 } else { 1 };

                    if line.len() + separator_len + value.len() > 70 {
                        ppm.push_str(&line);
                        ppm.push('\n');
                        line.clear();
                    }

                    if !line.is_empty() {
                        line.push(' ');
                    }

                    line.push_str(&value);
                }
            }
            if !line.is_empty() {
                ppm.push_str(&line);
                ppm.push('\n');
            }
        }
        ppm
    }

    pub fn write(&self, filename: &str) -> std::io::Result<()> {
        use std::fs::File;
        use std::io::Write;

        let ppm_data = self.to_ppm();
        let mut file = File::create(filename).expect("Unable to create file");
        file.write_all(ppm_data.as_bytes())
            .expect("Unable to write data");
        Ok(())
    }

    pub fn write_ppm_binary<W: std::io::Write>(&self, out: &mut W) -> std::io::Result<()> {
        write!(out, "P6\n{} {}\n255\n", self.width, self.height)?;
        let mut bytes = Vec::with_capacity(self.width * 3);
        for row in &self.pixels {
            bytes.clear();
            for color in row {
                bytes.extend([
                    to_byte(color.red),
                    to_byte(color.green),
                    to_byte(color.blue),
                ]);
            }
            out.write_all(&bytes)?;
        }
        Ok(())
    }

    pub fn write_binary(&self, filename: &str) -> std::io::Result<()> {
        use std::io::Write;
        let mut file = std::io::BufWriter::new(std::fs::File::create(filename)?);
        self.write_ppm_binary(&mut file)?;
        file.flush()
    }
}
