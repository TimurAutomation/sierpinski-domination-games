
use std::{collections::HashMap,hash::{BuildHasherDefault,Hasher}};
#[derive(Default)]struct H(u64);
impl Hasher for H{fn write(&mut self,b:&[u8]){for x in b{self.0=self.0.wrapping_mul(31).wrapping_add(*x as u64)}}fn write_u32(&mut self,x:u32){self.0=x as u64}fn finish(&self)->u64{let mut x=self.0;x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^=x>>16;x}}
type Map=HashMap<u32,[u8;8],BuildHasherDefault<H>>;
fn graph(n:usize)->Vec<u32>{if n==1{return vec![6,5,3]}let a=graph(n-1);let q=a.len();let mut b=vec![];for i in 0..3{for &m in &a{b.push(m<<(i*q));}}for i in 0..3{for j in i+1..3{let u=i*q+j*(q-1)/2;let v=j*q+i*(q-1)/2;b[u]|=1<<v;b[v]|=1<<u;}}b}
fn up(m:&[u32],memo:&mut Map,h:u32)->[u8;8]{if h==0{return [0;8]}if let Some(&v)=memo.get(&h){return v}
let(mut a,mut b,mut d,mut s,mut fd,mut fs,mut ld,mut ls,mut lmin,mut lmax)=(100,0,100,0,100,0,100,0,100,0);
for &x in m{let g=x&h;if g==0{continue}let [w,x,y,z,t,l,u,v]=up(m,memo,h^g);
a=a.min(w);b=b.max(w);d=d.min(1+y);s=s.max(1+x);fd=fd.min(1+t);fs=fs.max(1+z);ld=ld.min(1+v);ls=ls.max(1+u);lmin=lmin.min(l);lmax=lmax.max(l);}
fs=fs.max(fd);ld=ld.min(ls);
let e=(a+2).max(b+1);let e=e+e%2;
let o=(a+3).max(b+1);let o=o+(1-o%2);
let q=(2*fs).min(e).min(o);
assert!(d<=q/2&&s<=(q+1)/2);
let le=(lmin+3).min(lmax+2);let le=le-le%2;let lo=(lmin+3).min(lmax+1);let lo=lo-(1-lo%2);let l=(2*ld).max(le).max(if lo>=3{lo}else{0});assert!(l<=q&&l/2<=d&&(l+1)/2<=s);let v=[q,d,s,fd,fs,l,ld,ls];memo.insert(h,v);v
}
fn main(){
 let mut out=String::new();
 for k in [3usize,2]{let mut m=graph(3);for i in 0..k{m.push(1<<(13*i));}
 let mut memo=Map::default();let full=(1<<27)-1;let mut maxl=0;let mut maxu=0;
 for b in 0..(1<<(2*k)){let mut h=full;let mut cnt=0;let mut rr=0;let mut ss=0;
  for i in 0..k{let state=(b>>(2*i))&3;if state&1!=0{h&=!(1<<(13*i));rr+=1;}if state&2!=0{h&=!m[13*i];ss+=1;}if state==0{cnt+=1;}}
  let v=up(&m,&mut memo,h);maxl=maxl.max(v[5]);maxu=maxu.max(v[0]);
  let line=format!("k={k} state={b} h={h:07x} r={rr} s={ss} intact={cnt} lowerQ={} upperQ={} freeD={}/{} actual={}/{}\n",v[5],v[0],v[6],v[7],v[1],v[2]);print!("{line}");out+=&line;
 }
 let line=format!("summary k={k} max_lower={maxl} max_upper={maxu} states={}\n",memo.len());print!("{line}");out+=&line;}
 std::fs::write("ternary-parent-port-cut-result.txt",out).unwrap();
}
