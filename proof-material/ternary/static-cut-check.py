"""Independent actual S3^4 cut geometry, complete compatible triangle census,
and direct 28-bit minimax of the single-token residual."""
from pathlib import Path
import subprocess,sys,itertools,re,json
def masks(p,n):
    words=list(itertools.product(range(p),repeat=n))
    out=[]
    for a in words:
        z=0
        for j,b in enumerate(words):
            h=next((i for i in range(n) if a[i]!=b[i]),n)
            if h<n and all(a[i]==b[h] and b[i]==a[h] for i in range(h+1,n)):z|=1<<j
        out.append(z)
    return out
M=(1<<27)-1
local=masks(3,3);full=masks(3,4)
def cutmask(k,state):
    h=M
    for i in range(k):
        a=(state>>(2*i))&3
        if a&1:h&=~(1<<(13*i))
        if a&2:h&=~local[13*i]
    return h
def remap(i,h):
    order=[j for j in range(3) if j!=i]+[i]
    out=0
    for v in range(27):
        if h>>v&1:
            w=(order[v//9]*9+order[v//3%3]*3+order[v%3])+27*i
            out|=1<<w
    return out
def ok(a,b):return bool((a&2 or b&1) and (b&2 or a&1))
rows={2:{},3:{}}
for line in Path(sys.argv[1]).read_text(encoding="utf-8").splitlines():
    if not line.startswith("k="):continue
    a=dict(re.findall(r"(\w+)=([0-9]+)",line))
    k,t=int(a["k"]),int(a["state"])
    rows[k][t]=(int(a["lowerQ"]),int(a["upperQ"]),int(a["r"]),int(a["s"]))
for k in (2,3):
    assert set(rows[k])==set(range(4**k))
    for t,(l,u,r,s) in rows[k].items():
        assert u<=31-r-s-int(s>0)
        if k==2 and r==2:assert u<=31-r-s-1
valid=[]
for a,b,c in itertools.product(range(16),repeat=3):
    if not(ok(a&3,b&3) and ok(a>>2,c&3) and ok(b>>2,c>>2)):continue
    states=(a,b,c)
    K=sum(remap(i,cutmask(2,t)) for i,t in enumerate(states))
    actual={x&K for x in full}-{0}
    expected=set()
    for i,t in enumerate(states):
        h=cutmask(2,t)
        expected.update(remap(i,x&h) for x in local+[1,1<<13] if x&h)
    assert actual==expected,(states,actual^expected)
    l=sum(rows[2][t][0] for t in states);u=sum(rows[2][t][1] for t in states)
    valid.append((states,l,u))
assert len(valid)==729 and max(x[1] for x in valid)==84 and max(x[2] for x in valid)==85
assert sum(x[2]==85 for x in valid)==15
assert rows[2][1][:2]==(30,30) and rows[2][5][:2]==(28,28)
assert rows[2][7][:2]==(26,27)
assert any(x[0]==(1,5,7) for x in valid)
# Actual literal 28-hole family (not special-token recurrence).
h=cutmask(2,7)|(1<<27)
assert h==0xfffdff8
family=local+[1,1<<13,1<<27]
# Independent physical quotient check: three global extremes and disjoint nonprivate neighbor sets.
qcount=0
for n in range(2,6):
    q=masks(3,n);ext=[i*(3**n-1)//2 for i in range(3)]
    nb=[{j for j in range(len(q)) if q[i]>>j&1} for i in ext]
    assert all(len(s)==2 and not s.intersection(ext) for s in nb)
    assert all(not a&b for a,b in itertools.combinations(nb,2))
    qcount+=len(q)
src=r"""
use std::collections::HashMap;
fn f(m:&[u32],memo:&mut HashMap<u32,[u8;4]>,h:u32)->[u8;4]{
 if h==0{return [0;4]}if let Some(&v)=memo.get(&h){return v}
 let(mut d,mut s,mut a,mut b)=(100,0,100,0);
 for &g in m{let x=g&h;if x==0{continue}let v=f(m,memo,h^x);d=d.min(1+v[1]);s=s.max(1+v[0]);a=a.min(1+v[3]);b=b.max(1+v[2]);}
 let v=[d,s,a.min(b),b];memo.insert(h,v);v
}
fn main(){
 let m:Vec<u32>=MASKS;
 let mut memo=HashMap::new();let h=ROOT;let v=f(&m,&mut memo,h);
 assert_eq!(v,[14,15,14,15]);println!("literal token residual {:?}, states={}",v,memo.len());
}
""".replace("MASKS","vec!"+str(family)).replace("ROOT",str(h)+"u32")
Path("ternary-port-triangle-independent.rs").write_text(src,encoding="utf-8")
subprocess.run(["rustc","-O","-C","debuginfo=0","ternary-port-triangle-independent.rs","-o","ternary-port-triangle-independent-bin"],check=True)
out=subprocess.check_output([str(Path("ternary-port-triangle-independent-bin").resolve())],text=True).strip()
result={"triangle_compatible":len(valid),"literal_family_equalities":len(valid),"upper85":15,"max_lower_weight":84,"max_upper_weight":85,"witness":[1,5,7],"witness_masks":[hex(remap(i,cutmask(2,t))) for i,t in enumerate([1,5,7])],"quotient_vertices_checked":qcount,"direct_token":out,"original_TS_lower":43}
print(json.dumps(result));Path("ternary-port-triangle-independent-result.json").write_text(json.dumps(result,indent=2),encoding="utf-8")
