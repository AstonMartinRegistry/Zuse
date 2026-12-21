use legacy::{
    OffsetReferential, OffsetType, PreTokenizedString, PreTokenizer,
    pre_tokenizers::bert::BertPreTokenizer as Old,
};
use tokenizers::{
    pipeline::{PreTokenize, PreTokenizerScratch},
    pre_tokenizers::BertPreTokenizer,
};
use unicode_categories::UnicodeCategories;
fn main() {
    let mut spans = Vec::new();
    let mut scratch = PreTokenizerScratch::default();
    let mut count = 0;
    let mut different = 0;
    let mut punctuation = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = format!("a{ch}b");
        let end = s.len();
        let want = if ch.is_whitespace() {
            vec![(0, 1), (end - 1, end)]
        } else if ch.is_ascii_punctuation() || ch.is_punctuation() {
            punctuation += 1;
            vec![(0, 1), (1, end - 1), (end - 1, end)]
        } else {
            vec![(0, end)]
        };
        spans.clear();
        BertPreTokenizer
            .pre_tokenize(&s, &mut scratch, &mut spans)
            .unwrap();
        let have: Vec<_> = spans
            .iter()
            .map(|sp| (sp.start as usize, sp.end as usize))
            .collect();
        {
            let mut t = PreTokenizedString::from(s.as_str());
            Old.pre_tokenize(&mut t).unwrap();
            let actual: Vec<_> = t
                .get_splits(OffsetReferential::Original, OffsetType::Byte)
                .into_iter()
                .map(|(_, x, _)| x)
                .collect();
            assert_eq!(actual, want);
        }
        if want != have {
            println!("{:06X}\t{}\t{}", ch as u32, want.len(), have.len());
            different += 1;
        }
        count += 1;
    }
    eprintln!("checked={count} punctuation={punctuation} differences={different}");
    if cfg!(feature = "compat") {
        assert_eq!(different, 0)
    }
}
