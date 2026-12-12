// Independent proof replay; literal first-difference geometry and lexicographic permutations.
// No search, no producer recurrence or witness generation.
use std::collections::{HashMap,HashSet};
const H:u64=(1<<49)-1;const LOW:u64=(1<<59)-1;
fn parts(k:u64)->(u64,u64,u64,u64,bool){(k&H,k>>49&31,k>>54&31,k>>59&15,k>>63!=0)}
fn join(h:u64,a:u64,z:u64,t:u64,s:bool)->u64{h|(a<<49)|(z<<54)|(t<<59)|((s as u64)<<63)}
fn next(a:&mut[usize])->bool{let Some(i)=(0..a.len()-1).rev().find(|&i|a[i]<a[i+1])else{return false};let j=(i+1..a.len()).rev().find(|&j|a[j]>a[i]).unwrap();a.swap(i,j);a[i+1..].reverse();true}
struct C{m:Vec<u64>,diag:u64,table:HashMap<u64,u8>,seen:HashSet<u64>,trans:Vec<([[u64;128];7],[u64;32])>,cache:HashMap<u64,u64>,edges:u64}
impl C{
fn new(path:&str)->Self{let w:Vec<_>=(0..49).map(|i|[i/7,i%7]).collect();let mut m=vec![];let mut diag=0;for (i,a)in w.iter().enumerate(){if a[0]==a[1]{diag|=1<<i}let mut x=0;for(j,b)in w.iter().enumerate(){if let Some(k)=(0..2).find(|&k|a[k]!=b[k]){if (k+1..2).all(|z|a[z]==b[k]&&b[z]==a[k]){x|=1<<j}}}m.push(x)}
let mut trans=vec![];let mut a=[0,1,2,3,4];loop{for b in [[5,6],[6,5]]{let p=[a[0],a[1],a[2],a[3],a[4],b[0],b[1]];let mut t=[[0u64;128];7];let mut fs=[0u64;32];for i in 0..7{for x in 0..128{for j in 0..7{if x&(1<<j)!=0{t[i][x]+=1u64<<(7*p[i]+p[j])}}}}for x in 0..32{for i in 0..5{if x&(1<<i)!=0{fs[x]+=1<<p[i]}}}for i in 0..49{let z=(0..7).map(|j|t[j][(m[i]>>(7*j)&127)as usize]).sum::<u64>();assert_eq!(z,m[7*p[i/7]+p[i%7]])}trans.push((t,fs))}if !next(&mut a){break}}
assert_eq!(trans.len(),240);let mut table=HashMap::new();use std::io::BufRead;for l in std::io::BufReader::new(std::fs::File::open(path).unwrap()).lines(){let l=l.unwrap();let a:Vec<_>=l.split_whitespace().collect();assert_eq!(a.len(),2);let k=u64::from_str_radix(a[0],16).unwrap();let v=a[1].parse::<u8>().unwrap();assert!(v<128&&table.insert(k,v).is_none())}assert!(!table.is_empty());Self{m,diag,table,seen:HashSet::new(),trans,cache:HashMap::new(),edges:0}}
fn canon(&mut self,k:u64)->u64{let raw=k&LOW;let high=k&!LOW;if let Some(&v)=self.cache.get(&raw){return high|v}let(h,a,z,_,_)=parts(k);let mut best=u64::MAX;for(t,fs)in &self.trans{let f=(fs[a as usize]<<49)|(fs[z as usize]<<54);if f>(best&!H){continue}let x=f|(0..7).map(|i|t[i][(h>>(7*i)&127)as usize]).sum::<u64>();best=best.min(x)}if self.cache.len()<3_000_000{self.cache.insert(raw,best);}high|best}
fn visit(&mut self,k:u64){let(h,a,z,t,_)=parts(k);assert_eq!(a&z,0);assert!(t<=12);if h==0{assert_eq!((t,z),(0,0),"short or unpaid terminal");return}if t==0&&h&!self.diag!=0{return}let k=self.canon(k);if !self.seen.insert(k){return}let(h,a,z,t,s)=parts(k);let w=self.table[&k]as usize;for i in 0..5{let bit=1<<(8*i);if h&bit!=0{self.edges+=1;self.visit(join(h&!bit,a|1<<i,z&!(1<<i),t,s));}}
if !s{self.edges+=1;self.visit(join(h,a,z,t,true))}else{assert!(w<49&&h&self.m[w]!=0)}
for i in 0..49{if s&&i!=w{continue}let g=h&self.m[i];if g==0{continue}self.edges+=1;if t==0{continue}let zz=if i%8==0&&i/8<5&&a&(1<<(i/8))==0{z|1<<(i/8)}else{z};self.visit(join(h&!g,a,zz,t-1,!s))}}
}
fn main(){let path=std::env::args().nth(1).unwrap();let mut c=C::new(&path);c.visit(join(H&!(1<<40)&!(1<<48),0,0,12,true));assert_eq!(c.seen.len(),c.table.len());let j=format!("{{\"status\":\"PASS\",\"p\":7,\"g\":5,\"proof_nodes\":{},\"literal_transitions\":{},\"permutations\":240,\"all_nodes_reached\":true}}",c.seen.len(),c.edges);std::fs::write("guard7-independent.json",&j).unwrap();println!("{j}")}
