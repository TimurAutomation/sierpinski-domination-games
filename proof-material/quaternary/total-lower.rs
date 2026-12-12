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
struct LowerPair{
 vals:Vec<(u8,u8)>, remap:Vec<Vec<Vec<u16>>>, width:usize,id:Vec<usize>
}
#[derive(Clone,Copy)] struct Action{child:usize,cross:bool,mask:u32}
fn tri(a:usize,b:usize)->usize{let (a,b)=if a>b{(a,b)}else{(b,a)};a*(a+1)/2+b}
impl LowerPair{
 fn new()->Self{
  let st=Instant::now();let cut=(1usize<<10)|(1<<15);
  let mut id=vec![0usize;65536];let mut reps=vec![];let mut sw=vec![0usize;65536];let pm=[0,1,3,2];
  for h in 1usize..65536{let a=h.trailing_zeros()as usize;sw[h]=sw[h&(h-1)]|(1<<(pm[a/4]*4+pm[a%4]));}
  for h in 0..65536{if h&cut!=0{continue}let c=h.min(sw[h]);if c==h{id[h]=reps.len();reps.push(h);}else{id[h]=id[c];}}
  let width=reps.len();let clear:Vec<usize>=reps.iter().map(|h|id[h&!(1<<5)]).collect();
  let hole:Vec<bool>=reps.iter().map(|h|h>>5&1!=0).collect();
  let mut acts:Vec<[[Vec<Action>;2];2]>=vec![];
  for &h in &reps{
   let mut z:[[Vec<Action>;2];2]=std::array::from_fn(|_|std::array::from_fn(|_|vec![]));
   for flag in 0..2{
    let mut a=vec![];
    for i in 0..4{for j in 0..4{
     let k=i*4+j;let mut m=(15usize<<(i*4))^(1<<k);if i!=j{m|=1<<(j*4+i);}
     let g=m&h;let cross=flag==1&&k==5;let mask=g as u32|((cross as u32)<<16);
     if mask!=0{a.push(Action{child:id[h^g],cross,mask});}
    }}
    a.sort_unstable_by_key(|x|x.mask);a.dedup_by_key(|x|x.mask);
    for &v in &a{
     if !a.iter().any(|w|w.mask!=v.mask&&w.mask&v.mask==v.mask){z[flag][0].push(v);}
     if !a.iter().any(|w|w.mask!=v.mask&&w.mask&v.mask==w.mask){z[flag][1].push(v);}
    }
   }acts.push(z);
  }
  let mut vals=vec![(0u8,0u8);tri(width-1,width-1)+1];
  for a in 0..width{for b in 0..=a{
   if a==0&&b==0{continue}
   let mut d=127;let mut s=0;
   for (x,y) in [(a,b),(b,a)]{
    for q in &acts[x][hole[y]as usize][0]{
     let yy=if q.cross{clear[y]}else{y};let k=tri(q.child,yy);assert!(k<tri(a,b));d=d.min(1+vals[k].1);
    }
    for q in &acts[x][hole[y]as usize][1]{
     let yy=if q.cross{clear[y]}else{y};let k=tri(q.child,yy);assert!(k<tri(a,b));s=s.max(1+vals[k].0);
    }
   }assert!(d<127&&s>0);vals[tri(a,b)]=(d.min(s),s);
  }}
  let full=id[65535^cut];assert_eq!(vals[tri(full,full)],(14,14));
  let mut remap=vec![vec![vec![0u16;65536];4];4];
  for i in 0..4{for j in 0..4{if i==j{continue}let mut pm=[0usize;4];pm[i]=0;pm[j]=1;let mut k=2;for t in 0..4{if t!=i&&t!=j{pm[t]=k;k+=1;}}
   let mut map=vec![0usize;65536];for h in 1usize..65536{let a=h.trailing_zeros()as usize;map[h]=map[h&(h-1)]|(1<<(pm[a/4]*4+pm[a%4]));}
   for h in 0..65536{remap[i][j][h]=id[map[h]&!cut]as u16;}
  }}
  println!("paired free-D-pass exact table width={} entries={} root={:?} seconds={:.3}",width,vals.len(),vals[tri(full,full)],st.elapsed().as_secs_f64());
  Self{vals,remap,width,id}
 }
 fn raw(&self,h:u64)->(i8,i8){
  let a=(h&65535)as usize;let b=(h>>16)as usize;
  assert_eq!((a|b)&0x8400,0);
  let(d,s)=self.vals[tri(self.id[a],self.id[b])];(d as i8,s as i8)
 }
 fn get(&self,h:u64,i:usize,j:usize)->(i8,i8){
  let a=self.remap[i][j][((h>>(16*i))&65535)as usize]as usize;
  let b=self.remap[j][i][((h>>(16*j))&65535)as usize]as usize;
  debug_assert!(a<self.width&&b<self.width);
  let(d,s)=self.vals[tri(a,b)];(d as i8,s as i8)
 }
 fn lower(&self,h:u64,s:bool)->i8{
  let mut best=0;
  for (i,j,k,l) in [(0,1,2,3),(0,2,1,3),(0,3,1,2)]{
   let (a,b)=self.get(h,i,j);let(c,d)=self.get(h,k,l);
   let v=if s{(b+c).max(a+d)}else{a+c};
   best=best.max(v);
  }best
 }
}


fn perms(p:usize,v:&mut Vec<usize>,out:&mut Vec<Vec<usize>>){
 if v.len()==p{out.push(v.clone());return}
 for i in 0..p{if !v.contains(&i){v.push(i);perms(p,v,out);v.pop();}}
}
#[derive(Clone)] enum Node{Split(Leaf),D(u64),S(Vec<u64>)}
struct Original{pair:Pair,lower:LowerPair,masks:Vec<u64>,mp:Vec<Vec<Vec<u16>>>,nodes:u64,cap:u64,syms:Vec<Vec<[u64;256]>>,proved:HashMap<u128,Node>,failed:HashMap<u128,usize>,split_failed:HashSet<u128>,checks:u64}
impl Original{
 fn new()->Self{
  let pair=Pair::new(4,true);let mut masks=vec![0u64;64];
  for i in 0..64{for j in 0..64{if i==j{continue}let a=[i/16,i/4%4,i%4];let b=[j/16,j/4%4,j%4];let k=(0..3).find(|&x|a[x]!=b[x]).unwrap();if (k+1..3).all(|x|a[x]==b[k]&&b[x]==a[k]){masks[i]|=1<<j}}}
  let mut mp=vec![vec![vec![0u16;65536];4];4];for i in 0..4{for j in 0..4{if i==j{continue}let mut q=[0usize;4];q[i]=0;q[j]=1;let mut k=2;for l in 0..4{if l!=i&&l!=j{q[l]=k;k+=1;}}
   for h in 1usize..65536{let v=h.trailing_zeros()as usize;mp[i][j][h]=mp[i][j][h&(h-1)]|(1u16<<(q[v/4]*4+q[v%4]));}
  }}
  let mut ps=vec![];perms(4,&mut vec![],&mut ps);
  let syms=ps.iter().map(|pm|{let mut tb=vec![[0u64;256];8];for k in 0..8{for b in 0..8{let i=8*k+b;let j=(pm[i/16]*4+pm[i/4%4])*4+pm[i%4];for x in 0..256{if x>>b&1!=0{tb[k][x]|=1u64<<j;}}}}tb}).collect();
  Self{pair,lower:LowerPair::new(),masks,mp,nodes:0,cap:0,syms,proved:HashMap::new(),failed:HashMap::new(),split_failed:HashSet::new(),checks:0}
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

 fn canon(&self,h:u64)->u64{
  self.syms.iter().map(|t|{let mut q=0;for i in 0..8{q|=t[i][((h>>(8*i))&255)as usize]}q}).min().unwrap()
 }
 fn key(&self,h:u64,s:bool,t:i8)->u128{(h as u128)|((s as u128)<<64)|((t as u128)<<65)}
 fn cheap(&self,h:u64,s:bool)->i8{
  let mut best=127;
  for [i,j,k,l] in PAIRS.iter().copied(){
   let a=self.local(h,i,j);let b=self.local(h,k,l);
   if s{best=best.min(self.pair.bounds(a,true).1+self.pair.bounds(b,true).1)}
   else{best=best.min(self.pair.bounds(a,false).1+self.pair.bounds(b,true).1).min(self.pair.bounds(a,true).1+self.pair.bounds(b,false).1)}
  }best
 }
 fn load(&mut self,path:&str)->usize{
  let raw=std::fs::read_to_string(path).unwrap();let mut n=0;
  fn field<'a>(line:&'a str,key:&str)->&'a str{line.split_whitespace().find_map(|x|x.strip_prefix(key)).unwrap()}
  for line in raw.lines().filter(|l|l.starts_with("CERT ")){
   let h=u64::from_str_radix(field(line,"H="),16).unwrap();let t:i8=field(line,"t=").parse().unwrap();
   assert_eq!(self.canon(h),h);
   let (s,node)=if line.starts_with("CERT D "){(false,Node::D(u64::from_str_radix(field(line,"gain="),16).unwrap()))}
    else if line.starts_with("CERT S "){
     let a=line.split("gains=[").nth(1).unwrap().trim_end_matches(']');
     (true,Node::S(a.split(',').map(|x|x.trim().parse::<u64>().unwrap()).collect()))
    }else{
     let s:bool=field(line,"S=").parse().unwrap();let partition=field(line,"pair=").parse().unwrap();
     let z:Vec<bool>=field(line,"starts=").split(',').map(|x|x.parse().unwrap()).collect();
     let a:Vec<i8>=field(line,"caps=").split(',').map(|x|x.parse().unwrap()).collect();
     (s,Node::Split(Leaf{partition,sa:z[0],sb:z[1],a:a[0],b:a[1]}))
    };
   let k=self.key(h,s,t);assert!(self.proved.insert(k,node).is_none());n+=1;
  }n
 }
 fn pressure(&self,h:u64,t:i8)->Option<(usize,i8)>{
  if h==0{return Some((0,0))}
  if t<=0{return None}
  let mut count=0;let mut gap=0;let mut seen=HashSet::new();
  for m in &self.masks{let g=m&h;if g==0||!seen.insert(g){continue}
   let j=h^g;let lo=self.lower.lower(j,false);
   if lo>t-1{return None}
   let up=self.cheap(j,false);if up>t-1{count+=1;gap=gap.max(up-(t-1))}
  }Some((count,gap))
 }
 fn prove(&mut self,h0:u64,s:bool,t:i8,depth:usize)->Option<bool>{
  if h0==0{return Some(true)}if t<=0{return Some(false)}
  let h=self.canon(h0);let k=self.key(h,s,t);
  if self.proved.contains_key(&k){return Some(true)}
  if self.lower.lower(h,s)>t{return Some(false)}
  if s&&self.masks.iter().any(|m|m&h!=0&&self.lower.lower(h&!m,false)>t-1){return Some(false)}
  if self.failed.get(&k).map_or(false,|&d|d>=depth){return Some(false)}
  if self.nodes>=self.cap{return None}self.nodes+=1;
  if !self.split_failed.contains(&k){
   if let Some(x)=self.bound(h,s,t){self.proved.insert(k,Node::Split(x));return Some(true)}
   self.split_failed.insert(k);
  }
  if depth==0{self.failed.insert(k,0);return Some(false)}
  let mut g:Vec<u64>=self.masks.iter().map(|m|m&h).filter(|m|*m!=0).collect();
  g.sort_unstable();g.dedup();g.sort_unstable_by_key(|m|if s{m.count_ones()}else{64-m.count_ones()});
  let mut keep:Vec<u64>=vec![];
  for m in g{if !keep.iter().any(|a|if s{a&m==*a}else{a&m==m}){keep.push(m)}}
  let mut ch=vec![];let mut seen=HashSet::new();
  for m in keep{
   let j=self.canon(h^m);if !seen.insert(j){continue}
   let lo=self.lower.lower(j,!s);let up=self.cheap(j,!s);
   let (pressure,gap)=if !s&&depth>=3{match self.pressure(j,t-1){Some(x)=>x,None=>continue}}else{(0,0)};
   ch.push((m,j,lo,up,pressure,gap));
  }
  if s{ch.sort_unstable_by_key(|x|(-x.2,-x.3,x.0.count_ones()))}
  else{ch.sort_unstable_by_key(|x|(x.4,x.5,x.3,x.2,64-x.0.count_ones()))}
  let mut unknown=false;let mut good=vec![];
  for(m,j,_,_,_,_)in ch{
   match self.prove(j,!s,t-1,depth-1){
    Some(true)=>{if !s{self.proved.insert(k,Node::D(m));return Some(true)}good.push(m);}
    Some(false)=>{if s{self.failed.insert(k,depth);return Some(false)}}
    None=>unknown=true,
   }
  }
  if unknown{return None}
  if s{self.proved.insert(k,Node::S(good));Some(true)}
  else{self.failed.insert(k,depth);Some(false)}
 }
 fn verify(&mut self,h0:u64,s:bool,t:i8,seen:&mut HashSet<u128>){
  if h0==0{return}assert!(t>0);let h=self.canon(h0);let k=self.key(h,s,t);
  if !seen.insert(k){return}
  let node=self.proved[&k].clone();self.checks+=1;
  match node{
   Node::Split(x)=>{
    let [i,j,l,r]=PAIRS[x.partition];assert!(x.a+x.b<=t);assert!(if s{x.sa&&x.sb}else{x.sa!=x.sb});
    let a=self.local(h,i,j);let b=self.local(h,l,r);
    assert!(self.pair.solve(a,x.sa,x.a)&&self.pair.solve(b,x.sb,x.b));
    println!("CERT leaf H={h:016x} S={s} t={t} pair={} starts={},{} caps={},{}",x.partition,x.sa,x.sb,x.a,x.b);
   }
   Node::D(m)=>{
    assert!(!s&&m!=0&&self.masks.iter().any(|x|x&h==m));println!("CERT D H={h:016x} t={t} gain={m:016x}");
    self.verify(h^m,true,t-1,seen);
   }
   Node::S(gs)=>{
    assert!(s&&!gs.is_empty());
    assert!(gs.iter().all(|m|*m!=0&&self.masks.iter().any(|x|x&h==*m)));
    let child:HashSet<_>=gs.iter().map(|m|self.canon(h^m)).collect();
    for g in self.masks.iter().map(|m|m&h).filter(|m|*m!=0){
     // Every actual gain contains a minimal gain represented by an exact
     // canonical child; full original Continuation Principle covers it.
     assert!(self.masks.iter().map(|m|m&h).any(|q|q!=0&&q&g==q&&child.contains(&self.canon(h^q))));
    }
    println!("CERT S H={h:016x} t={t} gains={:?}",gs);
    for m in gs{self.verify(h^m,false,t-1,seen)}
   }
  }
 }
}
struct Sym{p:usize,pp:usize,sz:usize,ps:Vec<Vec<usize>>,inv:Vec<Vec<usize>>,pt:Vec<Vec<u16>>,lt:Vec<u16>,locks:Vec<Vec<usize>>,edge:Vec<Vec<usize>>,emap:Vec<Vec<u8>>}
impl Sym{
 fn new(p:usize)->Self{
  assert!(p==3||p==4);let pp=p*p;let sz=1usize<<pp;let mut ps=vec![];perms(p,&mut vec![],&mut ps);let mut inv=vec![vec![0;p];ps.len()];let mut pt=vec![vec![0u16;sz];ps.len()];let mut locks=vec![vec![0;1<<p];ps.len()];
  let mut edge=vec![vec![0;p];p];let mut k=0;for i in 0..p{for j in i+1..p{edge[i][j]=k;edge[j][i]=k;k+=1;}}
  let mut emap=vec![vec![0u8;1<<k];ps.len()];
  for (z,pm) in ps.iter().enumerate(){
   for i in 0..p{inv[z][pm[i]]=i;}
   for h in 1..sz{let a=h.trailing_zeros()as usize;let b=pm[a/p]*p+pm[a%p];pt[z][h]=pt[z][h&(h-1)]|(1u16<<b);}
   for l in 0..1<<p{for i in 0..p{if l>>i&1!=0{locks[z][l]|=1<<pm[i];}}}
   for m in 0..1<<k{for i in 0..p{for j in i+1..p{if m>>edge[i][j]&1!=0{emap[z][m]|=1<<edge[pm[i]][pm[j]];}}}}
  }
  let mut lt=vec![0u16;p*(1<<p)*sz];
  for private in 0..p{for lock in 0..1<<p{
   let fixed=lock|(1<<private);let allowed:Vec<usize>=ps.iter().enumerate().filter(|(_,pm)|(0..p).all(|i|fixed>>i&1==0||pm[i]==i)).map(|(z,_)|z).collect();
   for h in 0..sz{lt[((private*(1<<p)+lock)*sz)+h]=allowed.iter().map(|&z|pt[z][h]).min().unwrap();}
  }}
  Self{p,pp,sz,ps,inv,pt,lt,locks,edge,emap}
 }
 fn key(&self,h:u64)->u128{
  let p=self.p;let cut=(1u64<<self.pp)-1;let mut local=[0usize;4];let mut lock=[0usize;4];let mut cross=0usize;let mut sig=[0u32;4];
  for i in 0..p{local[i]=((h>>(i*self.pp))&cut)as usize;}
  for i in 0..p{for j in i+1..p{
   let a=(local[i]>>(j*p))&((1<<p)-1);let b=(local[j]>>(i*p))&((1<<p)-1);
   if a!=0&&b!=0&&((a>>j&1)!=0||(b>>i&1)!=0){lock[i]|=1<<j;lock[j]|=1<<i;cross|=1<<self.edge[i][j];}
  }}
  for i in 0..p{
   let mut d=[0u32;3];let mut a=0;
   for j in 0..p{
    let row=(local[i]>>(j*p))&((1<<p)-1);let v=(row.count_ones()<<1)|((row>>j&1)as u32);
    if i==j{sig[i]=v;}else{d[a]=v+((lock[i]>>j&1)as u32)*16;a+=1;}
   }
   d[..p-1].sort_unstable();for x in &d[..p-1]{sig[i]=sig[i]*32+*x;}
  }
  let mut best=u128::MAX;
  for (z,pm) in self.ps.iter().enumerate(){let inv=&self.inv[z];if (1..p).any(|i|sig[inv[i-1]]>sig[inv[i]]){continue;}
   let mut key=(self.emap[z][cross]as u128)<<64;
   for i in 0..p{let j=pm[i];let l=self.locks[z][lock[i]];let b=self.pt[z][local[i]]as usize;
    let c=self.lt[(j*(1<<p)+l)*self.sz+b];
    key|=(c as u128)<<(j*self.pp);
   }best=best.min(key);
  }assert_ne!(best,u128::MAX);best
 }
}

// Dynamic pair lower: remove only holes incident to a live edge crossing a cut.
// Remaining cross-boundary singleton actions originate in complete rows;
// all other external effects are predom. Each projected group is exact.
// Lower recurrence D can pass (zero cost), S cannot.
struct DL{memo:[Map;2],calls:u64,nodes:u64}
impl DL{
 fn new()->Self{Self{memo:[Map::default(),Map::default()],calls:0,nodes:0}}
 fn solve(&mut self,base:&LowerPair,rel:&Pair,h:u64,s:bool,t:i8)->bool{
  self.calls+=1;
  if h==0{return true}if t<=0{return false}
  let cut=0x84008400u64;
  let (a,b)=base.raw(h&!cut);let lo=if s{b}else{a};
  if lo>t{return false}
  if h&cut==0{return true}
  if h.count_ones()<=t as u32||rel.bounds(h,s).1<=t{return true}
  let k=rel.canon(h);if let Some(&(a,b))=self.memo[s as usize].get(&k){if t<=a||t>=b{return t>=b}}
  self.nodes+=1;
  let mut result=s;
  if !s&&self.solve(base,rel,h,true,t){result=true}
  else{
   let mut a:Vec<_>=rel.masks.iter().map(|m|m&h).filter(|m|*m!=0).collect();a.sort_unstable();a.dedup();a.sort_unstable_by_key(|g|if s{g.count_ones()}else{64-g.count_ones()});
   let mut keep:Vec<u64>=vec![];for m in a{if !keep.iter().any(|q|if s{q&m==*q}else{q&m==m}){keep.push(m)}}
   let mut seen=HashSet::new();for m in keep{let j=h^m;if !seen.insert(rel.canon(j)){continue}
    let v=self.solve(base,rel,j,!s,t-1);if v!=s{result=v;break}
   }
  }
  let x=self.memo[s as usize].entry(k).or_insert((-1,100));if result{x.1=x.1.min(t)}else{x.0=x.0.max(t)}assert!(x.0<x.1);
  result
 }
 fn projected(g:&Original,h:u64,q:usize)->(u64,u64){
  let [i,j,k,l]=PAIRS[q];
  let mut z=h;
  for a in [i,j]{for b in [k,l]{
   let ra=16*a+4*b;let rb=16*b+4*a;
   // If both endpoint rows incomplete, predom both cut port holes.
   if (h>>ra&15)!=0&&(h>>rb&15)!=0{z&=!(1u64<<(ra+b));z&=!(1u64<<(rb+a));}
  }}
  (g.local(z,i,j),g.local(z,k,l))
 }
 fn bound(&mut self,g:&Original,h:u64,s:bool,t:i8)->bool{
  // true = strictly exceeds t using one dynamic physical cut certificate.
  if h==0{return false}if t<=0{return true}
  if g.lower.lower(h,s)>t{return true}
  let cut=0x84008400u64;
  for q in 0..3{
   let (a,b)=Self::projected(g,h,q);
   if (a|b)&cut==0{continue}
   let (ad,as_) = g.lower.raw(a&!cut);let (bd,bs)=g.lower.raw(b&!cut);
   for f in 0..if s{2}else{1}{
    let sa=s&&f==0;let sb=s&&f==1;
    let x=if sa{as_}else{ad};let y=if sb{bs}else{bd};
    if x+y>t{return true}
    let mut aa=x;let mut bb=y;
    // Need only enough lower units to exceed target, not exact values.
    while aa+bb<=t{
     if a&cut==0||self.solve(&g.lower,&g.pair,a,sa,aa){break}aa+=1;
    }
    if aa+bb>t{return true}
    while aa+bb<=t{
     if b&cut==0||self.solve(&g.lower,&g.pair,b,sb,bb){break}bb+=1;
    }
    if aa+bb>t{return true}
   }
  }false
 }
}
struct Actual{g:Original,sym:Sym,dl:DL,cache:[HashMap<u128,bool>;2],nodes:u64,cap:u64,hits:u64,lo:u64,hi:u64,seed:HashSet<u128>}
impl Actual{
 fn new()->Self{Self{g:Original::new(),sym:Sym::new(4),dl:DL::new(),cache:[HashMap::new(),HashMap::new()],nodes:0,cap:0,hits:0,lo:0,hi:0,seed:HashSet::new()}}
 fn key(&self,h:u64,s:bool,t:i8)->u128{self.sym.key(h)|((s as u128)<<72)|((t as u128)<<73)}
 fn init(&mut self,path:&str){
  assert_eq!(self.g.load(path),788);let mut seen=HashSet::new();
  for i in [4,5,6,1]{let h=u64::MAX^self.g.masks[i];self.g.verify(h,false,27,&mut seen)}
  for k in seen{let h=k as u64;let s=k>>64&1!=0;let t=(k>>65)as i8;self.seed.insert(self.key(h,s,t));}
  println!("DONOR reused {} dynamic keys",self.seed.len());
 }
 fn gains(&self,h:u64,s:bool)->Vec<u64>{
  let mut a:Vec<_>=self.g.masks.iter().map(|m|m&h).filter(|m|*m!=0).collect();a.sort_unstable();a.dedup();a.sort_unstable_by_key(|g|if s{g.count_ones()}else{64-g.count_ones()});
  let mut keep:Vec<u64>=vec![];for m in a{if !keep.iter().any(|q|if s{q&m==*q}else{q&m==m}){keep.push(m)}}keep
 }
 fn solve(&mut self,h:u64,s:bool,t:i8)->Option<bool>{
  if h==0{return Some(true)}if t<=0{return Some(false)}
  let k=self.key(h,s,t);
  if let Some(&v)=self.cache[s as usize].get(&k){self.hits+=1;return Some(v)}
  if self.seed.contains(&k){return Some(true)}
  if self.nodes>=self.cap{return None}self.nodes+=1;
  if self.dl.bound(&self.g,h,s,t){self.lo+=1;self.cache[s as usize].insert(k,false);return Some(false)}
  if self.g.bound(h,s,t).is_some(){self.hi+=1;self.cache[s as usize].insert(k,true);return Some(true)}
  if h.count_ones()<=t as u32{self.cache[s as usize].insert(k,true);return Some(true)}
  // D free pass in projected group: zero counted moves, then actual S.
  // If pass is UNKNOWN, still seek a real winning D move.
  let mut pass_unknown=false;
  if !s{match self.solve(h,true,t){Some(true)=>{self.cache[0].insert(k,true);return Some(true)},Some(false)=>{},None=>pass_unknown=true}}
  let mut ch=vec![];let mut seen=HashSet::new();
  for m in self.gains(h,s){let j=h^m;let ck=self.key(j,!s,t-1);if !seen.insert(ck){continue}
   if j==0{if !s{self.cache[s as usize].insert(k,true);return Some(true)}continue}
   let l=self.g.lower.lower(j,!s);let u=self.g.cheap(j,!s);
   // Exact one-action rejection using dynamic physical lower; only needed
   // on potential S witness or D candidate at the equality boundary.
   if l>t-1||self.dl.bound(&self.g,j,!s,t-1){if s{self.cache[s as usize].insert(k,false);return Some(false)}continue}
   if u<=t-1{if !s{self.cache[s as usize].insert(k,true);return Some(true)}continue}
   if let Some(&v)=self.cache[(!s)as usize].get(&ck){if v!=s{self.cache[s as usize].insert(k,v);return Some(v)}continue}
   ch.push((j,l,u,m.count_ones()));
  }
  if s{ch.sort_unstable_by_key(|x|(-x.1,-x.2,x.3))}else{ch.sort_unstable_by_key(|x|(x.2,x.1,64-x.3))}
  let mut unknown=pass_unknown;
  for(j,_,_,_)in ch{
   match self.solve(j,!s,t-1){
    Some(v)if v!=s=>{self.cache[s as usize].insert(k,v);return Some(v)}
    Some(_)=>{},None=>unknown=true,
   }
  }
  if unknown{return None}self.cache[s as usize].insert(k,s);Some(s)
 }
}


impl Actual{
 fn known_false(&mut self,h:u64,s:bool,t:i8)->bool{
  h!=0&&(t<=0||self.cache[s as usize].get(&self.key(h,s,t))==Some(&false)||self.dl.bound(&self.g,h,s,t))
 }
 fn replay(&mut self,h:u64,s:bool,t:i8,seen:&mut HashSet<u128>,out:&mut std::fs::File){
  use std::io::Write;
  assert_ne!(h,0);let k=self.key(h,s,t);if !seen.insert(k){return}
  if t<=0||self.dl.bound(&self.g,h,s,t){writeln!(out,"leaf {h:016x} {s} {t}").unwrap();return}
  assert!(self.known_false(h,s,t));
  let mut ch=vec![];let mut keys=HashSet::new();
  for g in self.gains(h,s){let j=h^g;if keys.insert(self.key(j,!s,t-1)){ch.push((g,j));}}
  if s{
   let(g,j)=ch.into_iter().find(|&(_,j)|self.known_false(j,false,t-1)).expect("S witness");
   assert!(self.g.masks.iter().any(|m|m&h==g)&&g!=0);
   writeln!(out,"S {h:016x} {t} {g:016x}").unwrap();
   self.replay(j,false,t-1,seen,out);
  }else{
   assert!(self.known_false(h,true,t),"free D pass not covered");
   let gs:Vec<_>=ch.iter().map(|x|x.0).collect();
   for m in self.g.masks.iter().map(|m|m&h).filter(|m|*m!=0){
    assert!(self.g.masks.iter().map(|x|x&h).any(|q|q!=0&&q&m==m&&ch.iter().any(|(_,j)|self.key(*j,true,t-1)==self.key(h^q,true,t-1))));
   }
   writeln!(out,"D {h:016x} {t} PASS {:?}",gs).unwrap();
   self.replay(h,true,t,seen,out);
   for(_,j)in ch{assert!(self.known_false(j,true,t-1));self.replay(j,true,t-1,seen,out)}
  }
 }
}
fn main(){
 let mut e=Actual::new();let mut h=u64::MAX;
 for i in 0..4{h&=!(1u64<<(21*i));}
 assert_eq!(h.count_ones(),60);
 e.cap=400000;assert_eq!(e.solve(h,false,26),Some(false));
 let mut seen=HashSet::new();let mut out=std::fs::File::create("nonprivate-parent-lower-proof.txt").unwrap();
 e.replay(h,false,26,&mut seen,&mut out);
 println!("checked D free pass and every quantified actual gain, proof nodes={} exact nodes={} dynamic pair nodes={}",seen.len(),e.nodes,e.dl.nodes);
}
