mod core {
include!("total45.rs");
#[derive(Clone,Copy,Hash,Eq,PartialEq,Debug)] struct QK{h:H,b:u8,d:u8}
fn add_ports(o:&mut Oracle){for i in 0..3{let m=1<<(13*i);o.m[i].push(m);let mut h=[0;3];h[i]=m;o.g.push(h);}}
fn prove(o:&mut Oracle,k:QK,mem:&mut HashMap<QK,i16>,calls:&mut usize)->bool{
*calls+=1;if let Some(&v)=mem.get(&k){return v!=-3}if o.q(k.h)<=k.b{mem.insert(k,-1);return true}if k.b<2||k.d==0{return false}
let mut opts:Vec<_>=o.opts(k.h).into_iter().map(|(j,h)|(o.q(h),h,j)).collect();opts.sort();
let mut witness=None;for &(_,h,j) in &opts{if prove(o,QK{h,b:k.b-2-k.b%2,d:k.d-1},mem,calls){witness=Some(j);break}}
let Some(j)=witness else{mem.insert(k,-3);return false};
for &(_,h,_) in opts.iter().rev(){if !prove(o,QK{h,b:k.b-1,d:k.d-1},mem,calls){mem.insert(k,-3);return false}}
mem.insert(k,j as i16);true
}
fn replay_q(o:&mut Oracle,k:QK,mem:&HashMap<QK,i16>,seen:&mut HashSet<QK>,stats:&mut[usize;3]){
if !seen.insert(k){return}let v=mem[&k];if v==-1{assert!(o.q(k.h)<=k.b);stats[0]+=1;return}
assert!(v>=0&&k.b>=2&&k.d>0);let m=o.g[v as usize];let h=[k.h[0]&!m[0],k.h[1]&!m[1],k.h[2]&!m[2]];assert_ne!(h,k.h);stats[2]+=1;replay_q(o,QK{h,b:k.b-2-k.b%2,d:k.d-1},mem,seen,stats);
let opts=o.opts(k.h);assert!(!opts.is_empty());stats[1]+=opts.len();for(_,h)in opts{replay_q(o,QK{h,b:k.b-1,d:k.d-1},mem,seen,stats)}
}
pub fn lift(){let check=std::env::args().nth(1).as_deref()==Some("check");let mut o=Oracle::new(check);add_ports(&mut o);let root=QK{h:[F;3],b:92,d:7};let mut mem=HashMap::new();let mut calls=0;
if check{for l in fs::read_to_string("total92-proof.txt").unwrap().lines(){let x:Vec<i64>=l.split_whitespace().map(|s|s.parse().unwrap()).collect();assert_eq!(x.len(),6);let k=QK{h:[x[0] as u32,x[1] as u32,x[2] as u32],b:x[3] as u8,d:x[4] as u8};assert!(mem.insert(k,x[5] as i16).is_none());}}else{assert!(prove(&mut o,root,&mut mem,&mut calls));}
let mut seen=HashSet::new();let mut stats=[0;3];replay_q(&mut o,root,&mem,&mut seen,&mut stats);
if !check{let mut rows:Vec<_>=seen.iter().map(|k|format!("{} {} {} {} {} {}",k.h[0],k.h[1],k.h[2],k.b,k.d,mem[k])).collect();rows.sort();fs::write("total92-proof.txt",rows.join("\n")+"\n").unwrap();}else{assert_eq!(seen.len(),mem.len());}
let out=format!("mode={} contextual_upper=92 nodes={} leaves={} universal_distinct_gains={} low_child_witnesses={} calls={} local_states={:?}\n",if check{"alternative-replay"}else{"producer"},seen.len(),stats[0],stats[1],stats[2],calls,o.t.iter().map(|x|x.len()).collect::<Vec<_>>());print!("{}",out);fs::write(if check{"total92-check.txt"}else{"total92-result.txt"},out).unwrap();
}
}
fn main(){core::lift()}
