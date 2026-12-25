pub const IMAGE_WIDTH: usize = 512;
pub const IMAGE_HEIGHT: usize = 256;
pub const TRANSPARENT: u32 = 0xFF00FF;
const MAX_TOKENS: usize = 513;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControllerImage {
    pixels: Vec<u32>,
}

impl Default for ControllerImage {
    fn default() -> Self {
        Self {
            pixels: vec![TRANSPARENT; IMAGE_WIDTH * IMAGE_HEIGHT],
        }
    }
}

impl ControllerImage {
    pub fn pixel(&self, x: usize, y: usize) -> u32 {
        self.pixels[y * IMAGE_WIDTH + x]
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, rgb: u32) {
        self.pixels[y * IMAGE_WIDTH + x] = rgb & 0xFF_FFFF;
    }

    pub fn row(&self, y: usize) -> &[u32] {
        &self.pixels[y * IMAGE_WIDTH..(y + 1) * IMAGE_WIDTH]
    }

    pub fn is_empty(&self) -> bool {
        self.pixels.iter().all(|&p| p == TRANSPARENT)
    }

    pub(crate) fn set_row_from_line(&mut self, y: usize, line: &str) -> bool {
        let Some(row) = decode_row(line) else {
            return false;
        };
        self.pixels[y * IMAGE_WIDTH..(y + 1) * IMAGE_WIDTH].copy_from_slice(&row);
        true
    }

    pub(crate) fn row_line(&self, y: usize) -> Option<String> {
        let row = self.row(y);
        (!row.iter().all(|&p| p == TRANSPARENT)).then(|| encode_row(row))
    }
}

fn decode_row(line: &str) -> Option<Vec<u32>> {
    let tokens: Vec<u32> = line
        .split(',')
        .take(MAX_TOKENS)
        .map(|t| {
            u32::from_str_radix(t.trim(), 16)
                .ok()
                .filter(|v| *v <= 0xFF_FFFF)
        })
        .collect::<Option<_>>()?;
    let (&marker, rest) = tokens.split_first()?;
    let mut row = Vec::with_capacity(IMAGE_WIDTH);
    let mut i = 0;
    while i < rest.len() && row.len() < IMAGE_WIDTH {
        if rest[i] == marker {
            let (&value, &count) = (rest.get(i + 1)?, rest.get(i + 2)?);
            let n = (count as usize).min(IMAGE_WIDTH - row.len());
            row.extend(std::iter::repeat_n(value, n));
            i += 3;
        } else {
            row.push(rest[i]);
            i += 1;
        }
    }
    row.resize(IMAGE_WIDTH, TRANSPARENT);
    Some(row)
}

fn encode_row(row: &[u32]) -> String {
    let marker = (0u32..).find(|m| !row.contains(m)).unwrap_or(0);
    let mut out = vec![marker];
    let mut i = 0;
    while i < row.len() {
        let value = row[i];
        let run = row[i..].iter().take_while(|&&p| p == value).count();
        if run < 4 {
            out.extend(std::iter::repeat_n(value, run));
        } else {
            out.extend([marker, value, run as u32]);
        }
        i += run;
    }
    out.iter()
        .map(|v| format!("{v:X}"))
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transparent_rows_are_skipped() {
        let img = ControllerImage::default();
        assert!(img.is_empty());
        assert_eq!(img.row_line(0), None);
    }

    #[test]
    fn rle_matches_original_layout() {
        let mut row = vec![TRANSPARENT; IMAGE_WIDTH];
        row[0] = 0x123456;
        row[1] = 0x123456;
        row[2] = 0;
        assert_eq!(
            encode_row(&row),
            format!("1,123456,123456,0,1,{TRANSPARENT:X},{:X}", IMAGE_WIDTH - 3)
        );
    }

    #[test]
    fn rle_roundtrip() {
        let mut img = ControllerImage::default();
        for x in 0..IMAGE_WIDTH {
            img.set_pixel(
                x,
                7,
                if x % 37 < 5 {
                    0x00AA00
                } else {
                    (x as u32) * 31
                },
            );
        }
        let line = img.row_line(7).unwrap();
        let mut back = ControllerImage::default();
        assert!(back.set_row_from_line(7, &line));
        assert_eq!(back, img);
    }

    #[test]
    fn short_rows_are_padded_transparent() {
        let row = decode_row("0,FF,EE").unwrap();
        assert_eq!(&row[..3], &[0xFF, 0xEE, TRANSPARENT]);
        assert!(decode_row("0,ZZ").is_none());
    }
}
