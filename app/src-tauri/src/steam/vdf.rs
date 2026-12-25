use std::io::Read;
use std::iter::Peekable;
use std::path::Path;
use std::str::Chars;

#[derive(Default)]
pub(super) struct Node {
    pub value: Option<String>,
    pub fields: Vec<(String, Node)>,
}

impl Node {
    pub fn child(&self, key: &str) -> Option<&Node> {
        self.fields
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, n)| n)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.child(key)?.value.as_deref()
    }
}

struct Parser<'a> {
    chars: Peekable<Chars<'a>>,
    remaining: usize,
}

impl Parser<'_> {
    fn whitespace(&mut self) -> Option<()> {
        loop {
            while self.chars.next_if(|c| c.is_whitespace()).is_some() {}
            if self.chars.next_if_eq(&'/').is_none() {
                return Some(());
            }
            self.chars.next_if_eq(&'/')?;
            for c in self.chars.by_ref() {
                if c == '\n' {
                    break;
                }
            }
        }
    }

    fn word(&mut self) -> Option<String> {
        self.chars.next_if_eq(&'"')?;
        let mut word = String::new();
        loop {
            match self.chars.next()? {
                '"' => return Some(word),
                '\\' => match self.chars.peek() {
                    Some('\\' | '"') => word.push(self.chars.next()?),
                    _ => word.push('\\'),
                },
                '\0' => return None,
                c => word.push(c),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Option<Node> {
        if depth > 16 {
            return None;
        }
        let mut node = Node::default();
        loop {
            self.whitespace()?;
            if self.chars.peek().is_none() {
                return (depth == 0).then_some(node);
            }
            if self.chars.next_if_eq(&'}').is_some() {
                return (depth > 0).then_some(node);
            }
            self.remaining = self.remaining.checked_sub(1)?;
            let name = self.word()?;
            self.whitespace()?;
            let entry = if self.chars.next_if_eq(&'{').is_some() {
                self.object(depth + 1)?
            } else {
                Node {
                    value: Some(self.word()?),
                    fields: Vec::new(),
                }
            };
            node.fields.push((name, entry));
        }
    }
}

pub(super) fn parse(text: &str) -> Option<Node> {
    Parser {
        chars: text.trim_start_matches('\u{feff}').chars().peekable(),
        remaining: 100_000,
    }
    .object(0)
}

pub(super) fn read(path: &Path) -> Option<Node> {
    const LIMIT: u64 = 4 * 1024 * 1024;
    let mut text = String::new();
    let file = std::fs::File::open(path).ok()?;
    let size = file.take(LIMIT + 1).read_to_string(&mut text).ok()?;
    if size as u64 > LIMIT {
        return None;
    }
    parse(&text)
}
