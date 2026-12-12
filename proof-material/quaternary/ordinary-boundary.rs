// Exact ordinary game on S_p^3 (p=3,4), with debt-state and
// active-graph symmetry; no free passes, no heuristic pruning.
// State slots: zero = complete; positive = 1+undominated non-live port count.
use std::{collections::HashMap,hash::{BuildHasherDefault,Hasher},env,time::Instant};
#[derive(Default)] struct H(u64);
impl Hasher for H { fn write(&mut self,b:&[u8]) {let mut h=0;for x in b {h=h*31+*x as u64;}self.0=h;}
fn write_u64(&mut self,x:u64){self.0=x;}
fn finish(&self)->u64 {let mut x=self.0; x^=x>>30;x=x.wrapping_mul(0xbf58476d1ce4e5b9);x^=x>>27;x=x.wrapping_mul(0x94d049bb133111eb);x^(x>>31)}}
type Map=HashMap<u64,u16,BuildHasherDefault<H>>;
fn perms(p:usize)->Vec<Vec<usize>> {fn rec(a:&mut Vec<usize>,p:usize,o:&mut Vec<Vec<usize>>){if a.len()==p{o.push(a.clone());return}for i in 0..p{if !a.contains(&i){a.push(i);rec(a,p,o);a.pop();}}}let mut o=vec![];rec(&mut vec![],p,&mut o);o}
struct G{p:usize, n:usize, privs:u16,adj:Vec<u16>,perms:Vec<Vec<usize>>,edge_maps:Vec<Vec<u8>>,tab:Vec<u16>,sig:Vec<u16>,picks:Vec<Vec<usize>>,memo:Map,calls:usize,cap:usize}
impl G {
fn new(p:usize,cap:usize)->Self{
let n=p*p;let mut adj=vec![0;n];let mut privs=0;
for i in 0..p{for j in 0..p{let v=i*p+j;for k in 0..p{if k!=j{adj[v]|=1<<(i*p+k)}}if i!=j{adj[v]|=1<<(j*p+i)}else{privs|=1<<v}}}
let perms=perms(p);let row_n=1usize<<(3*p);let m_n=1usize<<p;let edges:Vec<(usize,usize)>=(0..p).flat_map(|i|(i+1..p).map(move|j|(i,j))).collect();
let mut edge_maps=vec![vec![0;1<<edges.len()];perms.len()];
let mut tab=vec![0u16;perms.len()*p*m_n*row_n];
let mut sig=vec![0u16;p*m_n*row_n];
for i in 0..p{for live in 0..m_n{if live>>i&1==1{continue}for r in 0..row_n{let mut a=[0u16;4];let mut b=[0u16;4];let(mut na,mut nb)=(0,0);for j in 0..p{if i==j{continue}let c=((r>>(3*j))&7)as u16;if live>>j&1==1{a[na]=c;na+=1;}else{b[nb]=c;nb+=1;}}a[..na].sort_unstable();b[..nb].sort_unstable();let mut z=((r>>(3*i))&7)as u16;for j in 0..na{z=(z<<3)|a[j];}for j in 0..nb{z=(z<<3)|b[j];}sig[(i*m_n+live)*row_n+r]=(z<<2)|na as u16;}}}
let mut picks=vec![vec![];1<<(2*p)];for ranks in 0..picks.len(){for (k,pm) in perms.iter().enumerate(){let mut ok=true;for i in 0..p{for j in 0..p{if ((ranks>>(2*i))&3)<((ranks>>(2*j))&3)&&pm[i]>pm[j]{ok=false;}}}if ok{picks[ranks].push(k);}}}
for (k,pm) in perms.iter().enumerate(){
for e in 0..(1<<edges.len()){let mut z=0;for (t,&(i,j)) in edges.iter().enumerate(){if e>>t&1==1{let a=pm[i].min(pm[j]);let b=pm[i].max(pm[j]);z|=1<<edges.iter().position(|&(x,y)|x==a&&y==b).unwrap();}}edge_maps[k][e]=z}
for i in 0..p{for live in 0..m_n{if live>>i&1==1{continue}for r in 0..row_n{
let mut out=((r>>(3*i))&7)<<(3*pm[i]);let mut anon=[0usize;4];let mut count=0;let mut vacant=0usize;
for j in 0..p{if j==i{continue}let c=(r>>(3*j))&7;
if live>>j&1==1{out|=c<<(3*pm[j]);}else{anon[count]=c;count+=1;vacant|=1<<pm[j];}}
anon[..count].sort_unstable();let mut t=0;for j in 0..p{if vacant>>j&1==1{out|=anon[t]<<(3*j);t+=1;}}
tab[((k*p+i)*m_n+live)*row_n+r]=out as u16;
}}}}
Self{p,n,privs,adj,perms,edge_maps,tab,sig,picks,memo:Map::default(),calls:0,cap}}
fn active(&self,s:u64)->u16{let mut a=0;for i in 0..self.n{if (s>>(3*i))&7!=0{a|=1<<i}}a}
fn canon(&self,s:u64,a:u16)->u64{
let p=self.p;let mut live=[0usize;4];let mut e=0usize;let mut t=0;
for i in 0..p{for j in i+1..p{if a>>(i*p+j)&1==1&&a>>(j*p+i)&1==1{live[i]|=1<<j;live[j]|=1<<i;e|=1<<t;}t+=1;}}
let rn=1usize<<(3*p);let mn=1usize<<p;let mut rows=[0usize;4];for i in 0..p{rows[i]=((s>>(3*p*i)) as usize)&(rn-1)}
let mut sg=[0u16;4];for i in 0..p{sg[i]=self.sig[(i*mn+live[i])*rn+rows[i]];}let mut ranks=0usize;for i in 0..p{let mut rank=0;for j in 0..p{rank+=(sg[j]<sg[i])as usize;}ranks|=rank<<(2*i);}
let mut best=u64::MAX;for &k in &self.picks[ranks]{let pm=&self.perms[k];
let mut x=(self.edge_maps[k][e] as u64)<<(3*self.n);
for i in 0..p{x|=(self.tab[((k*p+i)*mn+live[i])*rn+rows[i]] as u64)<<(3*p*pm[i]);}
best=best.min(x);
}best}
fn children(&self,s:u64,a:u16,st:bool)->Vec<u64>{
let mut out=Vec::with_capacity(65);let mut vs=a;
while vs!=0{let v=vs.trailing_zeros()as usize;vs&=vs-1;let b=((s>>(3*v))&7)-1;let priv0=((self.privs>>v)&1)as u64;
let nb=self.adj[v]&a;let degree=nb.count_ones() as usize;
if st&&b>priv0{let x=if b==1&&degree==0{s&!(7<<(3*v))}else{s-(1<<(3*v))};out.push(x);continue;}
let base=s&!(7<<(3*v));let mut more=base;let mut ns=nb;
while ns!=0{let w=ns.trailing_zeros()as usize;ns&=ns-1;more+=1<<(3*w);}
if degree==0||(st&&degree<self.p){out.push(more);continue;}
let mut ns=nb;while ns!=0{let w=ns.trailing_zeros()as usize;ns&=ns-1;
let mut x=more-(1<<(3*w));if (self.adj[w]&(a&!(1<<v)))==0&&((x>>(3*w))&7)==1{x&=!(7<<(3*w));}out.push(x);}
}
out.sort_unstable();out.dedup();out}
fn solve(&mut self,s:u64,st:bool)->Option<u8>{
if s==0{return Some(0)}let a=self.active(s);let k=self.canon(s,a);let t=st as usize;
if let Some(&v)=self.memo.get(&k){let q=(v>>(8*t))as u8;if q!=255{return Some(q)}}
if self.calls>=self.cap{return None}self.calls+=1;
let mut best=if st{0}else{self.solve(s,true)?};let c=self.children(s,a,st);
assert!(!c.is_empty());
for x in c{let z=1+self.solve(x,!st)?;best=if st{best.max(z)}else{best.min(z)};}
let r=self.memo.entry(k).or_insert(65535);*r=(*r&!(255u16<<(8*t)))|((best as u16)<<(8*t));Some(best)
}
}

fn main(){
 let args:Vec<String>=env::args().collect();let cap=args[1].parse().unwrap();
 for p in [3,4]{
  let start=Instant::now();let mut g=G::new(p,cap);g.privs=0;
  let mut s=0;for v in 0..g.n{s|=1u64<<(3*v);}
  let d=g.solve(s,false);let q=g.solve(s,true);
  println!("all boundary extremes predom p={p} D={d:?} S={q:?} calls={} joint_memo={} seconds={:.3}",g.calls,g.memo.len(),start.elapsed().as_secs_f64());
  if p==3{assert_eq!((d,q),(Some(10),Some(10)))}
  if let (Some(a),Some(b))=(d,q){assert!(a<=b);}
 }
}
