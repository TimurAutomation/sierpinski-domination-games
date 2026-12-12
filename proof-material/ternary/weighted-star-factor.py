"""Independent literal weighted recurrence for four theorem-critical profiles.
Construct a recursive P3 factor of S_3^m minus its three extremes, verify
physical edges, exact coverage, price conservation, and the complete finite
dual table. No numerical interpolation to the analytic recursive theorem.
"""
from functools import cache
from pathlib import Path
from itertools import product,combinations_with_replacement
from collections import Counter
import json,sys

def adj(a,b):
    if a==b:return False
    j=next(j for j in range(len(a)) if a[j]!=b[j])
    return all(a[k]==b[j] and b[k]==a[j] for k in range(j+1,len(a)))
def pre(i,paths):return [tuple((i,)+w for w in p) for p in paths]
def whole(m):
    return [tuple(prefix+(i,) for i in (0,1,2)) for prefix in product(range(3),repeat=m-1)]
def B(m,a,b):
    # delete a^m,b^m, and b^(m-1)c where c is the third symbol
    c=3-a-b
    if m==1:return []
    out=pre(a,B(m-1,a,b))+pre(b,B(m-1,a,b))+pre(c,whole(m-1))
    u=(a,)+(b,)*(m-1);v=(b,)+(a,)*(m-1)
    w=(a,)+(b,)*(m-2)+(c,)
    out.append((w,u,v));return out
def A(m):
    if m==1:return []
    out=pre(0,A(m-1))+pre(1,B(m-1,1,0))+pre(2,B(m-1,2,0))
    for j in (1,2):
        c=3-j
        u=(j,)+(0,)*(m-1);v=(0,)+(j,)*(m-1)
        w=(j,)+(0,)*(m-2)+(c,)
        out.append((w,u,v))
    return out
def check(m,paths,removed):
    vs=list(product(range(3),repeat=m))
    allv=[v for p in paths for v in p]
    assert len(set(allv))==len(allv) and set(allv)==set(vs)-set(removed)
    assert all(len(p)==3 and adj(p[0],p[1]) and adj(p[1],p[2]) for p in paths)
    return len(paths)

# Independent local literal graph, recursion in dominated sets rather than holes.
V=list(product(range(3),repeat=3))
masks=[sum(1<<j for j,b in enumerate(V) if a==b or adj(a,b)) for a in V]
full=(1<<27)-1
def value(prices):
    @cache
    def rec(U,received):
        if U==full:return 0,0
        child=[]
        for i,M in enumerate(masks):
            W=U|M
            if W==U:continue
            c=2
            if i%13==0 and i//13<len(prices) and not received>>(i//13)&1:
                c-=prices[i//13][0]
            a,b=rec(W,received);child.append((c,a,b))
        arrivals=[]
        for i,(_,r) in enumerate(prices):
            bit=1<<(13*i)
            if U&bit:continue
            d,s=rec(U|bit,received|1<<i);arrivals.append((r,d,s))
        S=min([max(c+d for c,d,s in child)]+[r+s for r,d,s in arrivals])
        D=min([S]+[c+s for c,d,s in child]+[r+d for r,d,s in arrivals])
        return D,S
    result=rec(0,0);return result,rec.cache_info().currsize

profiles=[([(0,0),(0,0)],22), ([(0,0),(0,2)],22), ([(0,0),(0,0),(0,2)],22), ([(0,0),(2,0),(2,0)],20)]
local=[]
for p,w in profiles:
    v,n=value(p);assert v==(w,w),(p,v)
    local.append(dict(prices=p,D=v[0],S=v[1],states=n))
    print("LOCAL",p,v,n,flush=True)
rows={}
for line in Path(sys.argv[1]).read_text(encoding="utf-8").splitlines():
    a=line.split();k=int(a[0]);p=tuple(a[1:k+1]);v=tuple(map(int,a[k+1:]))
    assert p not in rows and len(v)==5
    rows[p]=v
alphabet=tuple(f"{i}{j}" for i in range(3) for j in range(3))
assert set(rows)=={p for k in (2,3) for p in combinations_with_replacement(alphabet,k)}
for p,(d,s,forced,n,adjusted) in rows.items():
    c=Counter(p)
    correction=2*(c["01"]-c["10"])+4*(c["02"]-c["20"])+(c["12"]-c["21"])
    assert adjusted==6*min(d,s)-correction and adjusted<=(132 if len(p)==2 else 128)
assert all(rows[tuple(f"{a}{b}" for a,b in z["prices"])][:2]==(z["D"],z["S"]) for z in local)

checks=[]
for m in range(1,9):
    vs=list(product(range(3),repeat=m));ext={tuple([i]*m) for i in range(3)}
    for a,b in product(range(3),repeat=2):
        if a==b:continue
        c=3-a-b
        check(m,B(m,a,b),{(a,)*m,(b,)*m,(b,)*(m-1)+(c,)})
    ps=A(m);n=check(m,ps,ext)
    # Construct actual physical edge prices via the at-most-three neighbors.
    # Enumerate neighbors by literal word rule, using its one terminal-run edge.
    nei={}
    for v in vs:
        s={v[:-1]+(i,) for i in range(3) if i!=v[-1]}
        j=m-2
        while j>=0 and v[j]==v[-1]:j-=1
        if j>=0:s.add(v[:j]+(v[-1],)+(v[j],)*(m-j-1))
        assert all(adj(v,u) for u in s)
        assert len(s)==(2 if v in ext else 3)
        nei[v]=s
    arrows={(p[1],p[i]) for p in ps for i in (0,2)}
    assert all(u in nei[v] for v,u in arrows)
    tot=0;charge=0
    for v in vs:
        p=tuple(sorted(f"{2*int((v,u) in arrows)}{2*int((u,v) in arrows)}" for u in nei[v]))
        d,s,*_=rows[p];tot+=min(d,s)
        c=Counter(p);charge+=2*(c["01"]-c["10"])+4*(c["02"]-c["20"])+c["12"]-c["21"]
        if v in ext:assert p==("00","00")
    assert charge==0 and tot==64*len(vs)//3+2
    checks.append(dict(m=m,vertices=len(vs),paths=n,score=tot,lower=tot//2))
    print("FACTOR",checks[-1],flush=True)
out=dict(local=local,types=len(rows),factor_checks=checks,scope="Independent local recurrence for 4 critical profiles, exact dual arithmetic all210 rows; P3 factor construction controls m1..8, analytic induction for all m")
Path("resolve-directed-credit-factor-independent.json").write_text(json.dumps(out,indent=2),encoding="utf-8")
print("PASS",len(rows),"price types,",sum(x["vertices"] for x in checks),"quotient vertices")
