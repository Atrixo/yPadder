use super::Error;

const BOM: [u8; 2] = [0xFF, 0xFE];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Latin1,
    Utf16Le,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Container {
    #[default]
    File,
    Clipboard,
}

impl Container {
    pub(crate) fn header(self, kind: &str) -> String {
        match self {
            Self::File => format!(";--- Xpadder {kind} File ---"),
            Self::Clipboard => format!(";--- Xpadder {kind} Data ---"),
        }
    }

    pub(crate) fn detect(doc: &Document) -> Self {
        match doc.lines.first() {
            Some(Line::Raw(first)) if first.trim_end().ends_with("Data ---") => Self::Clipboard,
            _ => Self::File,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Raw(String),
    Entry { key: String, value: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Document {
    pub lines: Vec<Line>,
}

pub fn decode(bytes: &[u8]) -> Result<(String, Encoding), Error> {
    if let Some(rest) = bytes.strip_prefix(&BOM) {
        let (pairs, remainder) = rest.as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(Error::InvalidUtf16);
        }
        let units: Vec<u16> = pairs.iter().copied().map(u16::from_le_bytes).collect();
        let text = String::from_utf16(&units).map_err(|_| Error::InvalidUtf16)?;
        Ok((text, Encoding::Utf16Le))
    } else {
        Ok((
            bytes.iter().map(|&b| char::from(b)).collect(),
            Encoding::Latin1,
        ))
    }
}

pub fn encode(text: &str) -> Vec<u8> {
    if text.chars().all(|c| u32::from(c) < 0x100) {
        text.chars().map(|c| c as u8).collect()
    } else {
        let mut out = BOM.to_vec();
        for unit in text.encode_utf16() {
            out.extend_from_slice(&unit.to_le_bytes());
        }
        out
    }
}

impl Document {
    pub fn parse(text: &str) -> Self {
        let body = text.strip_suffix('\n').unwrap_or(text);
        if body.is_empty() {
            return Self::default();
        }
        let lines = body
            .split('\n')
            .map(|raw| {
                let line = raw.strip_suffix('\r').unwrap_or(raw);
                match line.split_once('=') {
                    Some((key, value)) if !line.starts_with(';') && !line.starts_with('[') => {
                        Line::Entry {
                            key: key.to_owned(),
                            value: value.to_owned(),
                        }
                    }
                    _ => Line::Raw(line.to_owned()),
                }
            })
            .collect();
        Self { lines }
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        decode(bytes).map(|(text, _)| Self::parse(&text))
    }

    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for line in &self.lines {
            match line {
                Line::Raw(raw) => out.push_str(raw),
                Line::Entry { key, value } => {
                    out.push_str(key);
                    out.push('=');
                    out.push_str(value);
                }
            }
            out.push_str("\r\n");
        }
        out
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        encode(&self.to_text())
    }

    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.lines.iter().filter_map(|l| match l {
            Line::Entry { key, value } => Some((key.as_str(), value.as_str())),
            Line::Raw(_) => None,
        })
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v)
    }

    pub(crate) fn raw(&mut self, line: impl Into<String>) {
        self.lines.push(Line::Raw(line.into()));
    }

    pub(crate) fn entry(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.lines.push(Line::Entry {
            key: key.into(),
            value: value.into(),
        });
    }

    pub(crate) fn section(&mut self, container: Container, name: &str) {
        if container == Container::File {
            self.raw("");
            self.raw(format!("[{name}]"));
        }
    }
}

pub(crate) fn parse_bool(value: &str) -> Option<bool> {
    match value.trim() {
        "1" => Some(true),
        "0" => Some(false),
        v if v.eq_ignore_ascii_case("true") => Some(true),
        v if v.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    }
}

pub(crate) fn parse_list<const N: usize>(value: &str) -> Option<[i64; N]> {
    let mut out = [0i64; N];
    let mut parts = value.split(',');
    for slot in &mut out {
        *slot = parts.next()?.trim().parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

pub(crate) fn join<T: std::fmt::Display>(values: &[T]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin1_roundtrip() {
        let text = ";x\r\nName=Grüße\r\n";
        let bytes = encode(text);
        assert_eq!(bytes.len(), text.chars().count());
        assert_eq!(decode(&bytes).unwrap(), (text.to_owned(), Encoding::Latin1));
    }

    #[test]
    fn utf16_when_needed() {
        let text = "Name=ゲーム\r\n";
        let bytes = encode(text);
        assert_eq!(&bytes[..2], &BOM);
        assert_eq!(
            decode(&bytes).unwrap(),
            (text.to_owned(), Encoding::Utf16Le)
        );
    }

    #[test]
    fn odd_utf16_is_rejected() {
        assert_eq!(decode(&[0xFF, 0xFE, 0x41]), Err(Error::InvalidUtf16));
    }

    #[test]
    fn document_roundtrip() {
        let text = ";--- X ---\r\nA=1\r\n\r\n[S]\r\nB=x=y\r\n";
        let doc = Document::parse(text);
        assert_eq!(doc.get("b"), Some("x=y"));
        assert_eq!(doc.to_text(), text);
    }

    #[test]
    fn lists() {
        assert_eq!(parse_list::<2>("64, 70"), Some([64, 70]));
        assert_eq!(parse_list::<2>("64"), None);
        assert_eq!(parse_list::<2>("1,2,3"), None);
        assert_eq!(join(&[1, 2]), "1,2");
    }
}
