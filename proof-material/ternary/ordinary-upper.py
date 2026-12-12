"""Independent replay: literal word graph, projected gain families in physical
coordinates, independent direct contextual upper recurrence. No search."""
from pathlib import Path
from functools import cache
from itertools import product
import sys,json
words=list(product(range(3),repeat=4))
def adjacent(a,b):
    if a==b:return False
    k=next(i for i in range(4) if a[i]!=b[i])
    return all(a[j]==b[k] and b[j]==a[k] for j in range(k+1,4))
m=[sum(1<<j for j,b in enumerate(words) if a==b or adjacent(a,b)) for a in words]
assert len(m)==81
full=(1<<81)-1
mask=(1<<27)-1
families=[tuple(sorted(set((g>>(27*i))&mask for g in m)-{0})) for i in range(3)]
assert all(len(f)==29 for f in families)
def oracle(f):
    @cache
    def rec(h):
        if not h:return 0,0,0
        vals=[rec(h&~g) for g in f if h&g]
        d=1+min(x[2] for x in vals)
        s=max(d,1+max(x[1] for x in vals))
        a=min(x[0] for x in vals);b=max(x[0] for x in vals)
        q=next(q for q in range(2,2*s+1) if q==2*s or (a<=q-2-(q%2) and b<=q-1))
        return q,d,s
    return rec
oracles=[oracle(f) for f in families]
nodes=[];roots={};edges=checks=leaves=branches=0
for line in Path(sys.argv[1]).read_text(encoding="utf-8").splitlines():
    a=line.split()
    if a[0]=="ROOT":
        s,t,r=map(int,a[1:]);assert nodes[r]==(full,s,t);roots[s]=r;continue
    assert a[0]=="NODE"
    ix=int(a[1]);h=int(a[2],16);s=int(a[3]);t=int(a[4])
    assert ix==len(nodes) and h&full==h and s in (0,1) and t>=0
    if a[5]=="LEAF":
        assert len(a)==7
        q=sum(f((h>>(27*i))&mask)[0] for i,f in enumerate(oracles))
        assert q==int(a[6]) and (q+s)//2<=t
        leaves+=1
    else:
        assert a[5]=="BRANCH" and h and t>0
        gs={g&h for g in m}-{0}
        moves=[]
        for x in a[6:]:
            g,c=x.split(":");g=int(g,16);c=int(c)
            assert g in gs and 0<=c<ix and nodes[c]==(h^g,1-s,t-1)
            moves.append(g);edges+=1
        assert moves
        if s:
            for g in gs:assert any(a&g==a for a in moves)
            checks+=len(gs)
        else:assert len(moves)==1
        branches+=1
    nodes.append((h,s,t))
assert set(roots)=={0,1} and len(nodes)==39728
out=dict(nodes=len(nodes),leaves=leaves,branches=branches,edges=edges,universal_gains=checks,roots=roots,local_memo=[f.cache_info().currsize for f in oracles],root_weights=[f(mask)[0] for f in oracles])
Path("resolve-ternary4-upper-independent.json").write_text(json.dumps(out,indent=2),encoding="utf-8")
print("PASS",out)
