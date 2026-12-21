use std::io::Write;
use unicode_categories::UnicodeCategories;
fn main() {
    let mut pages = Vec::<[u8; 64]>::new();
    let mut index = Vec::<u8>::new();
    for p in 0..0x1100 {
        let mut page = [0; 64];
        for r in 0..256 {
            if let Some(c) = char::from_u32(p * 256 + r) {
                let tag = if c.is_whitespace() {
                    1
                } else if c.is_ascii_punctuation() || c.is_punctuation() {
                    2
                } else {
                    0
                };
                page[r as usize / 4] |= tag << ((r % 4) * 2);
            }
        }
        let pos = pages.iter().position(|x| *x == page).unwrap_or_else(|| {
            pages.push(page);
            pages.len() - 1
        });
        index.push(u8::try_from(pos).unwrap());
    }
    let mut dst =
        std::fs::File::create("candidate/tk-encode/src/pre_tokenizers/bert_release.bin").unwrap();
    dst.write_all(&index).unwrap();
    for page in &pages {
        dst.write_all(page).unwrap()
    }
    println!(
        "{} pages total bytes {}",
        pages.len(),
        index.len() + pages.len() * 64
    );
}
