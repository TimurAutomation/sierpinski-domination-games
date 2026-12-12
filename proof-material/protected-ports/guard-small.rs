
use std::collections::HashMap;
#[derive(Clone,Copy,Hash,Eq,PartialEq)]
struct Key {h:u64, arrived:u8, debt:u8, left:i8, s:bool}
struct Oracle {p:usize,k:usize,g:usize,m:Vec<u64>,diag:u64,tab:HashMap<Key,bool>,cap:usize,calls:usize}
impl Oracle{
 fn new(p:usize,k:usize,g:usize,cap:usize)->Self{
  let mut m=vec![0;p*p];let mut diag=0;
  for v in 0..p*p{let a=[v/p,v%p];if a[0]==a[1]{diag|=1u64<<v;}
   for w in 0..p*p{let b=[w/p,w%p];if let Some(h)=(0..2).find(|&i|a[i]!=b[i]){
    if (h+1..2).all(|i|a[i]==b[h]&&b[i]==a[h]){m[v]|=1u64<<w;}
   }}
  }
  Self{p,k,g,m,diag,tab:HashMap::new(),cap,calls:0}
 }
 fn bad(&mut self,x:Key)->Result<bool,()>{
  // True means adversary can cause an impermissibly short terminal.
  if x.left<0{return Ok(false)}
  if x.h==0{return Ok(x.left>0||x.debt!=0)}
  if x.left==0&&x.h&!self.diag!=0{return Ok(false)}
  if let Some(&v)=self.tab.get(&x){return Ok(v)}
  self.calls+=1;if self.calls>self.cap{return Err(())}
  for i in 0..self.k{let bit=1u64<<(i*(self.p+1));
   if x.h&bit==0{continue}
   let mut y=x;y.h&=!bit;
   if i<self.g{y.arrived|=1u8<<i;y.debt&=!(1u8<<i);}
   if self.bad(y)?{self.tab.insert(x,true);return Ok(true)}
  }
  if !x.s {
   let mut y=x;y.s=true;
   if self.bad(y)?{self.tab.insert(x,true);return Ok(true)}
  }
  for v in 0..self.m.len(){
   let h=x.h&!self.m[v];if h==x.h{continue}
   let mut y=x;y.h=h;y.left-=1;y.s=!x.s;
   if v%(self.p+1)==0{let i=v/(self.p+1);if i<self.g&&x.arrived&(1<<i)==0{y.debt|=1<<i;}}
   let b=self.bad(y)?;
   if b!=x.s{self.tab.insert(x,b);return Ok(b)}
  }
  self.tab.insert(x,x.s);Ok(x.s)
 }
}
fn main(){
 for &(p,k,g,cap) in &[(5,3,3,3000000)]{
  let mut o=Oracle::new(p,k,g,cap);
  let mut h=(1u64<<(p*p))-1;for i in k..p{h&=!(1u64<<(i*(p+1)))}
  let x=Key{h,arrived:0,debt:0,left:(2*p-2)as i8,s:true};
  let val=match o.bad(x){Ok(false)=>"TRUE",Ok(true)=>"FALSE",Err(())=>"UNKNOWN"};
  assert_eq!(val,"TRUE"); assert_eq!(o.tab.len(),65233); println!("{} {} {} {} {} {}",p,k,g,val,o.calls,o.tab.len());
 }
}
