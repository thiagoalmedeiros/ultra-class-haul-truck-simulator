use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlElement {
    pub tag: String,
    pub attrs: BTreeMap<String, String>,
    pub children: Vec<XmlElement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlSyntaxError {
    pub message: String,
}

impl fmt::Display for XmlSyntaxError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "XML syntax error: {}", self.message)
    }
}

impl std::error::Error for XmlSyntaxError {}

struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

pub fn parse_xml(input: &str) -> Result<XmlElement, XmlSyntaxError> {
    let mut parser = Parser { input, pos: 0 };
    parser.skip_prolog()?;
    let root = parser.parse_element()?;
    parser.skip_whitespace_and_comments()?;
    if parser.pos < parser.input.len() {
        return Err(parser.err("unexpected trailing content after root element"));
    }
    Ok(root)
}

impl<'a> Parser<'a> {
    fn err(&self, message: impl Into<String>) -> XmlSyntaxError {
        XmlSyntaxError {
            message: format!("{} at byte {}", message.into(), self.pos),
        }
    }

    fn remaining(&self) -> &'a str {
        &self.input[self.pos..]
    }

    fn starts_with(&self, prefix: &str) -> bool {
        self.remaining().starts_with(prefix)
    }

    fn skip_whitespace(&mut self) {
        let bytes = self.input.as_bytes();
        while self.pos < bytes.len() && bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn skip_whitespace_and_comments(&mut self) -> Result<(), XmlSyntaxError> {
        loop {
            self.skip_whitespace();
            if self.starts_with("<!--") {
                self.pos += 4;
                match self.remaining().find("-->") {
                    Some(offset) => self.pos += offset + 3,
                    None => return Err(self.err("unterminated XML comment")),
                }
            } else if self.starts_with("<?") {
                self.pos += 2;
                match self.remaining().find("?>") {
                    Some(offset) => self.pos += offset + 2,
                    None => return Err(self.err("unterminated processing instruction")),
                }
            } else {
                break;
            }
        }
        Ok(())
    }

    fn skip_prolog(&mut self) -> Result<(), XmlSyntaxError> {
        if self.input.starts_with('\u{feff}') {
            self.pos += 3;
        }
        self.skip_whitespace_and_comments()
    }

    fn parse_element(&mut self) -> Result<XmlElement, XmlSyntaxError> {
        self.skip_whitespace_and_comments()?;
        if !self.starts_with("<") || self.starts_with("</") {
            return Err(self.err("expected opening tag"));
        }
        self.pos += 1;
        let tag = self.parse_name()?;
        let mut attrs = BTreeMap::new();

        loop {
            self.skip_whitespace();
            if self.starts_with("/>") {
                self.pos += 2;
                return Ok(XmlElement {
                    tag,
                    attrs,
                    children: Vec::new(),
                });
            }
            if self.starts_with(">") {
                self.pos += 1;
                break;
            }
            let attr_name = self.parse_name()?;
            self.skip_whitespace();
            if !self.starts_with("=") {
                return Err(self.err(format!("expected '=' after attribute {attr_name}")));
            }
            self.pos += 1;
            self.skip_whitespace();
            let attr_value = self.parse_attr_value()?;
            attrs.insert(attr_name, attr_value);
        }

        let mut children = Vec::new();
        loop {
            self.skip_text_and_comments()?;
            if self.starts_with("</") {
                self.pos += 2;
                let closing = self.parse_name()?;
                self.skip_whitespace();
                if !self.starts_with(">") {
                    return Err(self.err(format!("expected '>' closing </{closing}")));
                }
                self.pos += 1;
                if closing != tag {
                    return Err(
                        self.err(format!("mismatched closing tag </{closing}> for <{tag}>"))
                    );
                }
                return Ok(XmlElement {
                    tag,
                    attrs,
                    children,
                });
            }
            if self.pos >= self.input.len() {
                return Err(self.err(format!("unclosed element <{tag}>")));
            }
            children.push(self.parse_element()?);
        }
    }

    fn skip_text_and_comments(&mut self) -> Result<(), XmlSyntaxError> {
        loop {
            if let Some(next_lt) = self.remaining().find('<') {
                self.pos += next_lt;
            } else {
                self.pos = self.input.len();
                return Ok(());
            }
            if self.starts_with("<!--") {
                self.pos += 4;
                match self.remaining().find("-->") {
                    Some(offset) => self.pos += offset + 3,
                    None => return Err(self.err("unterminated XML comment")),
                }
            } else if self.starts_with("<?") {
                self.pos += 2;
                match self.remaining().find("?>") {
                    Some(offset) => self.pos += offset + 2,
                    None => return Err(self.err("unterminated processing instruction")),
                }
            } else {
                return Ok(());
            }
        }
    }

    fn parse_name(&mut self) -> Result<String, XmlSyntaxError> {
        let start = self.pos;
        let bytes = self.input.as_bytes();
        while self.pos < bytes.len() {
            let byte = bytes[self.pos];
            if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b':' | b'.') {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(self.err("expected XML identifier"));
        }
        Ok(self.input[start..self.pos].to_string())
    }

    fn parse_attr_value(&mut self) -> Result<String, XmlSyntaxError> {
        let bytes = self.input.as_bytes();
        if self.pos >= bytes.len() {
            return Err(self.err("expected attribute value quote"));
        }
        let quote = bytes[self.pos];
        if quote != b'"' && quote != b'\'' {
            return Err(self.err("expected quoted attribute value"));
        }
        self.pos += 1;
        let start = self.pos;
        while self.pos < bytes.len() && bytes[self.pos] != quote {
            self.pos += 1;
        }
        if self.pos >= bytes.len() {
            return Err(self.err("unterminated attribute value"));
        }
        let raw = &self.input[start..self.pos];
        self.pos += 1;
        Ok(unescape_entities(raw))
    }
}

fn unescape_entities(raw: &str) -> String {
    raw.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}
