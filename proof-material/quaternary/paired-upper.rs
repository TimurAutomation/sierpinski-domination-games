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
const PAIRS:[[usize;4];3]=[[0,1,2,3],[0,2,1,3],[0,3,1,2]];
#[derive(Clone,Copy)]struct Leaf{partition:usize,sa:bool,sb:bool,a:i8,b:i8}
enum Proof{Done,Split(Leaf),D(usize,Box<Proof>),S(Vec<(usize,Proof)>)}
struct Original{pair:Pair,masks:Vec<u64>,mp:Vec<Vec<Vec<u16>>>,nodes:u64}
impl Original{
 fn new()->Self{
  let pair=Pair::new(4,true);let mut masks=vec![0u64;64];
  for i in 0..64{for j in 0..64{if i==j{continue}let a=[i/16,i/4%4,i%4];let b=[j/16,j/4%4,j%4];let k=(0..3).find(|&x|a[x]!=b[x]).unwrap();if (k+1..3).all(|x|a[x]==b[k]&&b[x]==a[k]){masks[i]|=1<<j}}}
  let mut mp=vec![vec![vec![0u16;65536];4];4];for i in 0..4{for j in 0..4{if i==j{continue}let mut q=[0usize;4];q[i]=0;q[j]=1;let mut k=2;for l in 0..4{if l!=i&&l!=j{q[l]=k;k+=1;}}
   for h in 1usize..65536{let v=h.trailing_zeros()as usize;mp[i][j][h]=mp[i][j][h&(h-1)]|(1u16<<(q[v/4]*4+q[v%4]));}
  }}
  Self{pair,masks,mp,nodes:0}
 }
 fn local(&self,h:u64,i:usize,j:usize)->u64{(self.mp[i][j][((h>>(16*i))&65535)as usize]as u64)|((self.mp[j][i][((h>>(16*j))&65535)as usize]as u64)<<16)}
 fn bound(&mut self,h:u64,s:bool,t:i8)->Option<Leaf>{
  for (q,[i,j,k,l]) in PAIRS.iter().copied().enumerate(){let a=self.local(h,i,j);let b=self.local(h,k,l);
   for f in 0..if s{1}else{2}{let sa=s||f==1;let sb=s||f==0;let(al,au)=self.pair.bounds(a,sa);let(bl,bu)=self.pair.bounds(b,sb);if al+bl>t{continue}
    if au+bu<=t{return Some(Leaf{partition:q,sa,sb,a:au,b:bu})}
    for x in al.max(t-bu)..=au.min(t-bl){if self.pair.solve(a,sa,x)&&self.pair.solve(b,sb,t-x){return Some(Leaf{partition:q,sa,sb,a:x,b:t-x})}}
   }
  }None
 }
 fn prove(&mut self,h:u64,s:bool,t:i8,depth:usize)->Option<Proof>{
  if h==0{return Some(Proof::Done)}if t<=0{return None}
  self.nodes+=1;if let Some(x)=self.bound(h,s,t){return Some(Proof::Split(x))}if depth==0{return None}
  let mut g:Vec<(usize,u64)>=self.masks.iter().enumerate().map(|(i,m)|(i,m&h)).filter(|(_,m)|*m!=0).collect();
  g.sort_unstable_by_key(|(i,m)|(if s{m.count_ones()}else{64-m.count_ones()},*i));
  if s{
   // Every distinct actual gain, even nonminimal, covered by the certificate.
   let mut seen=HashSet::new();let mut children=vec![];
   for (i,m) in g{if !seen.insert(m){continue}let v=self.prove(h^m,false,t-1,depth-1)?;children.push((i,v));}
   Some(Proof::S(children))
  }else{
   for(i,m)in g{if let Some(v)=self.prove(h^m,true,t-1,depth-1){return Some(Proof::D(i,Box::new(v)))}}
   None
  }
 }
 fn verify(&mut self,h:u64,s:bool,t:i8,p:&Proof)->(usize,usize){
  match p{
   Proof::Done=>{assert_eq!(h,0);(1,0)},
   Proof::Split(x)=>{let[i,j,k,l]=PAIRS[x.partition];assert!(x.a+x.b<=t);assert!(if s{x.sa&&x.sb}else{x.sa!=x.sb});let a=self.local(h,i,j);let b=self.local(h,k,l);
    assert!(self.pair.solve(a,x.sa,x.a)&&self.pair.solve(b,x.sb,x.b));
    println!("leaf H={h:016x} S={} t={t} partition={} starts={},{} caps={},{}",s,x.partition,x.sa,x.sb,x.a,x.b);(1,1)},
   Proof::D(i,q)=>{assert!(!s&&self.masks[*i]&h!=0);println!("D H={h:016x} t={t} choose={i}");let(a,b)=self.verify(h&!self.masks[*i],true,t-1,q);(a+1,b)},
   Proof::S(cs)=>{assert!(s);let all:HashSet<u64>=self.masks.iter().map(|m|m&h).filter(|m|*m!=0).collect();let given:HashSet<u64>=cs.iter().map(|(i,_)|self.masks[*i]&h).collect();assert_eq!(all,given);println!("S H={h:016x} t={t} gains={}",cs.len());let(mut a,mut b)=(1,0);for(i,q)in cs{println!("S-action {i}");let(x,y)=self.verify(h&!self.masks[*i],false,t-1,q);a+=x;b+=y;}(a,b)}
  }
 }
}
fn main(){
 let st=Instant::now();
 let mut p=Pair::new(4,false);let h=p.full();assert!(p.solve(h,false,15));assert!(p.solve(h,true,15));assert!(!p.solve(h,false,14));println!("nonprivate paired upper exact D=15 S=15 nodes={} p={}",p.nodes,p.p);
 let mut g=Original::new();let all=u64::MAX;
 let first=4;let d=g.prove(all^g.masks[first],true,28,2).expect("TD29 prefix");let d=Proof::D(first,Box::new(d));let(a,b)=g.verify(all,false,29,&d);println!("TD29 CERTIFIED prefix_nodes={a} leaves={b} pair_nodes={}",g.pair.nodes);
 let mut count=0;let mut leaf=0;
 // Equality patterns of words: aaa, aab, aba, abb, abc.
 let reps=[0,1,4,5,6];let mut patterns=HashSet::new();for x in 0..64{let a=x/16;let b=x/4%4;let c=x%4;patterns.insert((a==b,a==c,b==c));}assert_eq!(patterns.len(),5);
 let pat:HashSet<_>=reps.iter().map(|&x|{let a=x/16;let b=x/4%4;let c=x%4;(a==b,a==c,b==c)}).collect();assert_eq!(pat,patterns);
 for i in reps{let h=all^g.masks[i];let d=g.prove(h,false,28,3).expect("TS29 prefix");println!("TS first representative={i}");let(a,b)=g.verify(h,false,28,&d);count+=a;leaf+=b;}
 println!("TS29 CERTIFIED five first orbits prefix_nodes={count} leaves={leaf} pair_nodes={} total_seconds={:.3}",g.pair.nodes,st.elapsed().as_secs_f64());
}
