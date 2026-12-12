// Exact paired split upper and short original-game strategy certificates.
// Original prefix uses literal actual masks, all S gains, no depth extrapolation.
use std::{collections::{HashMap,HashSet},hash::{Hasher,BuildHasherDefault},time::Instant};
#[derive(Default)]struct H(u64);
impl Hasher for H{fn write(&mut self,b:&[u8]){let mut h=0u64;for x in b{h=h.wrapping_mul(31).wrapping_add(*x as u64)}self.0=h}fn write_u64(&mut self,x:u64){self.0=x}fn finish(&self)->u64{let mut x=self.0;x^=x>>30;x=x.wrapping_mul(0xbf58476d1ce4e5b9);x^=x>>27;x=x.wrapping_mul(0x94d049bb133111eb);x^(x>>31)}}
type Map=HashMap<u64,(i8,i8),BuildHasherDefault<H>>;
struct Pair{p:usize,pp:usize,full:u64,keep:usize,masks:Vec<u64>,lo:Vec<(i8,i8)>,hi:Vec<(i8,i8)>,swap:Vec<usize>,memo:[Map;2],nodes:u64}
impl Pair{
 fn new(p:usize,private:bool)->Self{
  assert!(p==3||p==4);let pp=p*p;let size=1usize<<pp;let full=(size-1)as u64;
  let mut internal=vec![];for i in 0..p{for j in 0..p{let mut m=(((1usize<<p)-1)<<(p*i))^(1<<(p*i+j));if i!=j{m|=1<<(p*j+i)}internal.push(m);}}
  let mut ext=0;let mut split=internal.clone();for i in 0..p{if i==0&&private{continue}let b=1<<(i*(p+1));ext|=b;split.push(b);}
  let mut masks=vec![];for side in 0..2{for (k,&m) in internal.iter().enumerate(){let mut x=(m as u64)<<(side*pp);if k==p+1{x|=1u64<<((1-side)*pp+k)}masks.push(x);}for i in 0..p{if i==1||(i==0&&private){continue}masks.push(1u64<<(side*pp+i*(p+1)));}}
  let mut lo=vec![(0i8,0i8);size];let mut hi=lo.clone();
  for h in 1..size{let(mut d,mut s,mut a,mut b)=(100,0,100,0);for &m in &split{let g=m&h;if g==0{continue}let (x,y)=lo[h^g];d=d.min(1+y);s=s.max(1+x);let(x,y)=hi[h^g];a=a.min(1+y);b=b.max(1+x);}lo[h]=(d.min(s),s);hi[h]=(a,b.max(a));}
  let mut pm:Vec<usize>=(0..p).collect();if p==4{pm.swap(2,3)}let mut swap=vec![0usize;size];
  for h in 1..size{let k=h.trailing_zeros()as usize;swap[h]=swap[h&(h-1)]|(1<<(pm[k/p]*p+pm[k%p]));}
  Self{p,pp,full,keep:(size-1)^ext,masks,lo,hi,swap,memo:[Map::default(),Map::default()],nodes:0}
 }
 fn canon(&self,h:u64)->u64{let(mut a,mut b)=((h&self.full)as usize,(h>>self.pp)as usize);a=a.min(self.swap[a]);b=b.min(self.swap[b]);if a>b{std::mem::swap(&mut a,&mut b)}((b as u64)<<self.pp)|(a as u64)}
 fn bounds(&self,h:u64,s:bool)->(i8,i8){
  let a=(h&self.full)as usize;let b=(h>>self.pp)as usize;let (x,y)=self.lo[a&self.keep];let(z,w)=self.lo[b&self.keep];
  let l=x+z+if s{(y-x).max(w-z)}else{0};let (x,y)=self.hi[a];let(z,w)=self.hi[b];
  let u=y+w-if s{0}else{(y-x).max(w-z)};assert!(l<=u);(l,u)
 }
 fn record(&mut self,k:u64,s:bool,t:i8,v:bool){let a=self.memo[s as usize].entry(k).or_insert((-1,100));if v{a.1=a.1.min(t)}else{a.0=a.0.max(t)}assert!(a.0<a.1);}
 fn solve(&mut self,h:u64,s:bool,t:i8)->bool{
  if h==0{return true}if t<=0{return false}let(l,u)=self.bounds(h,s);if t<l{return false}if t>=u||h.count_ones()<=t as u32{return true}
  let k=self.canon(h);if let Some(&(a,b))=self.memo[s as usize].get(&k){if t<=a||t>=b{return t>=b}}
  self.nodes+=1;
  if s&&!self.solve(h,false,t){self.record(k,s,t,false);return false}
  let mut gs:Vec<u64>=self.masks.iter().map(|m|m&h).filter(|g|*g!=0).collect();gs.sort_unstable();gs.dedup();gs.sort_unstable_by_key(|g|if s{g.count_ones()}else{64-g.count_ones()});
  let mut keep=vec![];for g in gs{if !keep.iter().any(|a|if s{a&g==*a}else{a&g==g}){keep.push(g)}}
  let mut ch=vec![];for g in keep{let j=h^g;let(a,b)=self.bounds(j,!s);if t-1<a{if s{self.record(k,s,t,false);return false}continue}if t-1>=b{if !s{self.record(k,s,t,true);return true}continue}ch.push((if s{-a}else{b},if s{-b}else{a},j));}
  ch.sort_unstable();let mut seen=HashSet::new();for (_,_,j) in ch{if !seen.insert(self.canon(j)){continue}let v=self.solve(j,!s,t-1);if v!=s{self.record(k,s,t,v);return v}}
  self.record(k,s,t,s);s
 }
 fn full(&self)->u64{self.full|(self.full<<self.pp)}
}
fn main(){
 let mut p=Pair::new(4,false);let h=p.full();
 // mask list order: 16 internal, then singleton ports, then next side.
 let start1=p.masks.len()-19;
 let mut seen=HashSet::new();
 for side in 0..2{let begin=if side==0{0}else{start1};
  for k in 0..16{let g=p.masks[begin+k];let j=h^g;
   if !seen.insert(p.canon(j)){continue}
   let a=p.solve(j,false,13);let b=if a{true}else{p.solve(j,false,14)};
   println!("side={side} local={k:02} gain={g:08x} D13={a} D14={b} nodes={}",p.nodes);
  }
  for row in 0..4{let j=h^(15u64<<(side*16+row*4));let a=p.solve(j,true,13);let b=if a{true}else{p.solve(j,true,14)};println!("side={side} complete_row={row} S13={a} S14={b}");}
 }
}
