// Independent checker: reads frozen positive strategy only. No minimax search.
// Different word-mask construction and lexicographic physical permutations.
use std::collections::{HashMap,HashSet};
const H:u64=(1u64<<36)-1;
const LOW:u64=(1u64<<44)-1;
fn parts(k:u64)->(u64,u64,u64,u64,bool){(k&H,k>>36&15,k>>40&15,k>>44&31,k>>49&1!=0)}
fn join(h:u64,a:u64,z:u64,t:u64,s:bool)->u64{h|(a<<36)|(z<<40)|(t<<44)|((s as u64)<<49)}
fn next(a:&mut [usize])->bool{
 let Some(i)=(0..a.len()-1).rev().find(|&i|a[i]<a[i+1])else{return false};
 let j=(i+1..a.len()).rev().find(|&j|a[j]>a[i]).unwrap();
 a.swap(i,j);a[i+1..].reverse();true
}
struct Checker{
 masks:Vec<u64>,diag:u64,table:HashMap<u64,u8>,seen:HashSet<u64>,
 transforms:Vec<([[u64;64];6],[u64;16])>,cache:HashMap<u64,u64>,edges:u64
}
impl Checker{
 fn new(path:&str)->Self{
  let mut m=vec![];let mut diag=0;
  let v:Vec<_>=(0..36).map(|i|[i/6,i%6]).collect();
  for (i,a) in v.iter().enumerate(){
   if a[0]==a[1]{diag|=1<<i}
   let mut x=0;for(j,b)in v.iter().enumerate(){
    if a==b{continue}
    let k=if a[0]!=b[0]{0}else{1};
    if k==1||(a[1]==b[0]&&b[1]==a[0]){x|=1<<j}
   }m.push(x)
  }
  let mut trans=vec![];let mut a=[0,1,2,3];
  loop{
   for b in [[4,5],[5,4]]{
    let p=[a[0],a[1],a[2],a[3],b[0],b[1]];
    let mut t=[[0u64;64];6];let mut fs=[0u64;16];
    for i in 0..6{for x in 0..64{for j in 0..6{if x&(1<<j)!=0{t[i][x]+=1u64<<(6*p[i]+p[j]);}}}}
    for x in 0..16{for i in 0..4{if x&(1<<i)!=0{fs[x]+=1<<p[i]}}}
    for i in 0..36{let z=(0..6).map(|j|t[j][(m[i]>>(j*6)&63)as usize]).sum::<u64>();assert_eq!(z,m[6*p[i/6]+p[i%6]]);}
    trans.push((t,fs));
   }if !next(&mut a){break}
  }
  assert_eq!(trans.len(),48);
  let mut table=HashMap::new();
  for l in std::fs::read_to_string(path).unwrap().lines(){
   let a:Vec<_>=l.split_whitespace().collect();assert_eq!(a.len(),3);assert_eq!(a[1],"1");
   let k=u64::from_str_radix(a[0],16).unwrap();assert_eq!(k>>50,0);
   let w=a[2].parse::<u8>().unwrap();assert!(table.insert(k,w).is_none());
  }
  assert!(!table.is_empty());
  Self{masks:m,diag,table,seen:HashSet::new(),transforms:trans,cache:HashMap::new(),edges:0}
 }
 fn canon(&mut self,k:u64)->u64{
  let low=k&LOW;let high=k&!LOW;
  if let Some(&v)=self.cache.get(&low){return high|v}
  let(h,a,z,_,_)=parts(k);
  let mut b=u64::MAX;
  for(t,fs)in &self.transforms{
   let prefix=(fs[a as usize]<<36)|(fs[z as usize]<<40);
   if prefix>(b&!H){continue}
   let x=prefix|(0..6).map(|i|t[i][(h>>(6*i)&63)as usize]).sum::<u64>();
   b=b.min(x);
  }
  if self.cache.len()<750000{self.cache.insert(low,b);}
  high|b
 }
 fn visit(&mut self,k:u64){
  let(h,a,z,t,s)=parts(k);
  assert_eq!(a&z,0);assert!(t<=10);
  if h==0{assert_eq!(t,0,"short terminal");assert_eq!(z,0,"unpaid guard selection");return}
  if t==0&&h&!self.diag!=0{return}
  let k=self.canon(k);if !self.seen.insert(k){return}
  let(h,a,z,t,s)=parts(k);
  let w=*self.table.get(&k).expect("missing quantified state");
  for i in 0..4{let bit=1u64<<(7*i);if h&bit!=0{
   self.edges+=1;self.visit(join(h&!bit,a|1<<i,z&!(1<<i),t,s))
  }}
  if !s{self.edges+=1;self.visit(join(h,a,z,t,true));}
  else{assert!(w<36&&self.masks[w as usize]&h!=0,"illegal S witness")}
  for i in 0..36{if s&&i!=w as usize{continue}let g=self.masks[i]&h;if g==0{continue}
   self.edges+=1;if t==0{continue}
   let z=if i%7==0&&i/7<4&&a&(1<<(i/7))==0{z|1<<(i/7)}else{z};
   self.visit(join(h&!g,a,z,t-1,!s))
  }
 }
}
fn main(){
 let arg=std::env::args().nth(1).unwrap();
 let mut c=Checker::new(&arg);
 c.visit(join(H&!(1<<28)&!(1<<35),0,0,10,true));
 assert_eq!(c.seen.len(),c.table.len());
 println!("PASS independently replayed {} states, {} literal transitions",c.seen.len(),c.edges);
 std::fs::write("guard6-independent-result.json",format!("{{\"states\":{},\"edges\":{},\"all_certificate_nodes_reached\":true,\"status\":\"PASS\"}}",c.seen.len(),c.edges)).unwrap();
}
