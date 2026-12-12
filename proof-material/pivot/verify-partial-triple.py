"""Independent literal pivot replay and infinite-family transfer controls."""
import json,sys
from itertools import product
from pathlib import Path
from functools import cache

def adjacent(a,b):
    if a==b:return False
    h=next(i for i in range(len(a)) if a[i]!=b[i])
    return all(a[k]==b[h] and b[k]==a[h] for k in range(h+1,len(a)))

def verify(file,r,edges,partial,k):
    edges={tuple(sorted(e)) for e in edges}
    neigh=[[j for j in range(r) if j!=i and tuple(sorted((i,j))) in edges] for i in range(r)]
    # Ordinary labels last, with the physical diagonal last of all.
    rows=[[(i,j) for j in neigh[i]]+[(i,j) for j in range(8) if j not in neigh[i] and j!=i]+[(i,i)] for i in range(r)]
    words=sum(rows,[]);d=list(map(len,neigh));q=[(9-x)*(1<<x) for x in d];mul=[];size=1
    for z in q:mul.append(size);size*=z
    def edge(a,b):
        return adjacent(a,b) and (a[0]==b[0] or tuple(sorted((a[0],b[0]))) in edges)
    A=[sum(1<<j for j,b in enumerate(words) if edge(a,b)) for a in words]
    def literal(h):
        x=0
        for i in range(r):
            z=h//mul[i]%q[i];a,b=divmod(z,1<<d[i])
            x|=(b|(((1<<a)-1)<<d[i]))<<(8*i)
        return x
    def encode(x):
        return sum(((x>>(8*i)&((1<<d[i])-1))+((x>>(8*i+d[i])&((1<<(8-d[i]))-1)).bit_count()<<d[i]))*mul[i] for i in range(r))
    # Every adjacent interchange of anonymous vertices is an actual
    # automorphism of the RETAINED graph, never a claim for omitted edges.
    twins=0
    for i in range(r):
        for a in range(8*i+d[i],8*(i+1)-1):
            b=a+1;perm=list(range(8*r));perm[a],perm[b]=perm[b],perm[a]
            assert all(A[perm[v]]==sum(1<<perm[j] for j in range(8*r) if A[v]>>j&1) for v in range(8*r))
            twins+=1
    proof={}
    for line in Path(file).read_text().splitlines():
        h,v,c,s=map(int,line.split());assert h not in proof;proof[h]=(v,c,s)
    visited=set()
    @cache
    def walk(h):
        visited.add(h);v,c,s=proof[h];x=literal(h);assert encode(x)==h
        if not h:assert (v,c,s)==(0,0,0);return v
        assert v>0 and c.bit_count()==1 and c&s==c and s&x==s and 1<=s.bit_count()<=3
        assert (s^c)&~A[c.bit_length()-1]==0
        assert walk(encode(x^c))<=v and walk(encode(x^s))<=v-1
        return v
    root=size-1-((1<<d[0])*mul[0] if partial else 0)
    assert literal(root)==((1<<(8*r))-1)^((1<<7) if partial else 0)
    assert walk(root)==k and visited==set(proof)
    assert (8*r-int(partial)+2)//3==k
    return dict(root=k,nodes=len(visited),obligations=2*(len(visited)-1),twin_generators=twins)


print("partial-triple",verify(Path(__file__).parent/"partial-triple.txt",3,[(0,1),(0,2),(1,2)],True,8))
