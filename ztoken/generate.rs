use tokenizers::{normalizers::BertNormalizer,pipeline::Normalize};
fn main(){
 let n=BertNormalizer::default();
 let classes=icu_normalizer::properties::CanonicalCombiningClassMapBorrowed::new();
 let mut table=Vec::new();
 for i in 0..8192{
 let raw=char::from_u32(i).unwrap().to_string();
 let t=n.normalize(&raw).unwrap();
 let mut it=t.chars();
 let v:u16=match (it.next(),it.next()){
 (None,_)=>0,
 (Some(c),None) if classes.get_u8(c)==0 && (c as u32)<65535 && c!='\0'=>c as u16,
 _=>65535
 };
 table.extend_from_slice(&v.to_le_bytes());
 }
 std::fs::write("table/tk-encode/src/normalizers/default.bin",table).unwrap();
}
