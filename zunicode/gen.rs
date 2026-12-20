use unicode_normalization::char::*;
fn main() {
 let mut inert=vec![0u8;8192]; let mut ccc=vec![0u8;65536];
 for c in (0..65536).filter_map(char::from_u32) {
 let i=c as usize;
 ccc[i]=canonical_combining_class(c);
 let mut n=0; decompose_compatible(c, |d|n+=if d==c {1}else{2});
 if n==1 && ccc[i]==0 {inert[i>>3]|=1<<(i&7);}
 }
 std::fs::write("inert.bin",inert).unwrap(); std::fs::write("ccc.bin",ccc).unwrap();
}
