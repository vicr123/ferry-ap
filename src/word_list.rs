use std::fmt::Display;
use include_lines::static_include_lines;

static_include_lines!(WORD_LIST, "word_list.txt");

#[derive(PartialEq, Copy, Clone)]
pub enum Error {
    InvalidWord,
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidWord => write!(f, "Invalid word"),
        }
    }
}

pub fn word(index: u16) -> &'static str {
    WORD_LIST[index as usize]
}

pub fn index(word: &str) -> Option<u16> {
    WORD_LIST
        .iter()
        .position(|w| w == &word)
        .map(|pos| pos as u16)
}

pub fn to_words(bytes: &[u8]) -> String {
    if bytes.len() & 0x1 > 0 {
        panic!("Odd number of bytes")
    }

    let mut words = Vec::new();

    for chunk in bytes.chunks(2) {
        let word = word(u16::from_le_bytes([chunk[0], chunk[1]]));
        words.push(word);
    }

    words.join("-")
}

pub fn from_words(words: &str) -> Result<Vec<u8>, Error> {
    words
        .split('-')
        .map(|word| index(word))
        .collect::<Option<Vec<u16>>>()
        .map(|positions| {
            positions
                .iter()
                .flat_map(|&pos| pos.to_le_bytes())
                .collect()
        })
        .ok_or(Error::InvalidWord)
}
