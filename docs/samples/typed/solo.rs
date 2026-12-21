use std::{env,fs,hint::black_box,time::Instant};
use serde::Deserialize;
#[derive(Debug,Deserialize,PartialEq)]
struct Select {title:String, number:u64, body:Option<String>}
#[derive(Debug,Deserialize,PartialEq)]
struct Meta {name:String,versions:std::collections::BTreeMap<String,Package>}
#[derive(Debug,Deserialize,PartialEq)]
struct Package{version:String}
macro_rules! run {
 ($lib:ident,$mode:expr,$data:expr)=>{{
 match $mode {
 "skip"=>{black_box($lib::from_slice::<serde::de::IgnoredAny>($data).unwrap());},
 "issue"=>{black_box($lib::from_slice::<Vec<Select>>($data).unwrap());},
 "meta"=>{black_box($lib::from_slice::<Meta>($data).unwrap());},
 "dom"=>{black_box($lib::from_slice::<$lib::Value>($data).unwrap());},
 _=>panic!()
 }
 }}
}
fn main(){
 let args:Vec<_>=env::args().collect();
 let mode=args[1].as_str();
 let idx=args[2].parse::<usize>().unwrap();
 for path in &args[3..] {
 let d=fs::read(path).unwrap();
 if idx==9 {println!("{:?}",serde_json::from_slice::<Vec<Select>>(&d).unwrap());continue;}
 let n=(4000000/d.len()).clamp(1,12);
 for _ in 0..4 {
 let start=Instant::now();
 for _ in 0..n {run!(serde_json,mode,black_box(&d))}
 println!("{} {} {} {}",mode,path,idx,start.elapsed().as_nanos()/n as u128);
 }
 }
}
