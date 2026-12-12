
use std::collections::HashMap;
fn f(m:&[u32],memo:&mut HashMap<u32,[u8;4]>,h:u32)->[u8;4]{
 if h==0{return [0;4]}if let Some(&v)=memo.get(&h){return v}
 let(mut d,mut s,mut a,mut b)=(100,0,100,0);
 for &g in m{let x=g&h;if x==0{continue}let v=f(m,memo,h^x);d=d.min(1+v[1]);s=s.max(1+v[0]);a=a.min(1+v[3]);b=b.max(1+v[2]);}
 let v=[d,s,a.min(b),b];memo.insert(h,v);v
}
fn main(){
 let m:Vec<u32>=vec![6, 13, 67, 50, 552, 152, 388, 352, 262336, 3088, 6656, 34304, 25600, 20480, 77824, 198656, 180224, 4292608, 1573120, 3407872, 17563648, 13107200, 10616832, 39845888, 101711872, 92274688, 50331648, 1, 8192, 134217728];
 let mut memo=HashMap::new();let h=268427256u32;let v=f(&m,&mut memo,h);
 assert_eq!(v,[14,15,14,15]);println!("literal token residual {:?}, states={}",v,memo.len());
}
