//! Greedy WordPiece on whitespace-separated text. No normalization, punctuation
//! splitting, special tokens, padding or truncation. Offsets refer to the original
//! UTF-8. This deliberately covers only the WordPiece step of a tokenizer.
use std::ops::Range;

#[derive(Debug, PartialEq, Eq)]
pub struct Piece {
    pub id: u32,
    pub bytes: Range<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum VocabularyError {
    EmptyPiece,
    Duplicate,
    Whitespace,
    InvalidLimit,
}

#[derive(Default)]
struct Node {
    id: Option<u32>,
    edges: Vec<(u8, usize)>,
}

/// A dense first-byte table per root, followed by compact sorted transitions.
pub struct WordPiece {
    roots: [[usize; 256]; 2],
    nodes: Vec<Node>,
    unknown: u32,
    max_word_bytes: usize,
}

impl WordPiece {
    /// Prefix continuation pieces with `##`. The unknown id is caller supplied.
    /// Overlong words emit a single unknown piece. A positive limit bounds
    /// greedy rescanning. Duplicate spellings are rejected, including identical ids.
    pub fn new<'a>(
        vocab: impl IntoIterator<Item = (&'a str, u32)>,
        unknown: u32,
        max_word_bytes: usize,
    ) -> Result<Self, VocabularyError> {
        if max_word_bytes == 0 {
            return Err(VocabularyError::InvalidLimit);
        }
        let mut trie = Self {
            roots: [[0; 256]; 2],
            nodes: vec![Node::default()],
            unknown,
            max_word_bytes,
        };
        for (key, id) in vocab {
            let (root, key) = key.strip_prefix("##").map_or((0, key), |s| (1, s));
            if key.chars().any(char::is_whitespace) {
                return Err(VocabularyError::Whitespace);
            }
            let (&first, rest) = key
                .as_bytes()
                .split_first()
                .ok_or(VocabularyError::EmptyPiece)?;
            let start = &mut trie.roots[root][first as usize];
            if *start == 0 {
                *start = trie.nodes.len();
                trie.nodes.push(Node::default());
            }
            let mut node = *start;
            for &b in rest {
                node = match trie.nodes[node].edges.binary_search_by_key(&b, |e| e.0) {
                    Ok(i) => trie.nodes[node].edges[i].1,
                    Err(i) => {
                        let next = trie.nodes.len();
                        trie.nodes.push(Node::default());
                        trie.nodes[node].edges.insert(i, (b, next));
                        next
                    }
                };
            }
            if trie.nodes[node].id.replace(id).is_some() {
                return Err(VocabularyError::Duplicate);
            }
        }
        Ok(trie)
    }

    /// Reuse output allocation. A failed continuation discards the entire word's
    /// partial match, then emits one unknown covering the complete word.
    pub fn encode_into(&self, text: &str, out: &mut Vec<Piece>) {
        out.clear();
        for word in text.split_whitespace() {
            // split_whitespace returns slices of this input.
            let base = word.as_ptr() as usize - text.as_ptr() as usize;
            let bytes = word.as_bytes();
            let checkpoint = out.len();
            let mut pos = 0;
            while pos < bytes.len() {
                let mut best = None;
                if bytes.len() <= self.max_word_bytes {
                    let mut node = self.roots[usize::from(pos != 0)][bytes[pos] as usize];
                    let mut end = pos + 1;
                    while node != 0 {
                        let current = &self.nodes[node];
                        if let Some(id) = current.id {
                            best = Some((id, end))
                        }
                        if end == bytes.len() {
                            break;
                        }
                        let Ok(i) = current.edges.binary_search_by_key(&bytes[end], |e| e.0) else {
                            break;
                        };
                        node = current.edges[i].1;
                        end += 1;
                    }
                }
                let Some((id, end)) = best else {
                    out.truncate(checkpoint);
                    out.push(Piece {
                        id: self.unknown,
                        bytes: base..base + bytes.len(),
                    });
                    break;
                };
                out.push(Piece {
                    id,
                    bytes: base + pos..base + end,
                });
                pos = end;
            }
        }
    }
}
