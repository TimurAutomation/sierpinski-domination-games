"""Independent literal word-graph replay of two-branch pivot proof.
No producer imports; no use of full DP or its recurrence values outside certificate.
"""
import json,sys
from itertools import product
from pathlib import Path
from functools import cache
proof={}
for line in (Path(__file__).parent / 'four-row-star8.txt').read_text().splitlines():
    h,k,c,s=map(int,line.split())
    assert h not in proof
    proof[h]=(k,c,s)
P=8;R=4;Q=48;root=Q**R-1
# Producer's packed local order: other rows, then own diagonal, then other labels.
words=[(i,j) for i in range(R) for j in [x for x in range(R) if x!=i]+[i]+list(range(R,P))]
def adjacent(x,y):
    if x==y:return False
    h=next(i for i in range(2) if x[i]!=y[i])
    return all(x[t]==y[h] and y[t]==x[h] for t in range(h+1,2))
adj=[sum(1<<j for j,y in enumerate(words) if adjacent(x,y)) for x in words]
def literal(h):
    x=0
    for i in range(R):
        h,z=divmod(h,Q)
        a,b=divmod(z,8)
        x|=(b|(((1<<a)-1)<<3))<<(P*i)
    assert h==0
    return x
def encode(x):
    h=0
    for i in range(R):
        row=x>>(P*i)&255
        h+=(row&7)*Q**i+8*(row>>3).bit_count()*Q**i
    return h
# Independently verify all twin permutations preserve literal adjacency.
twins=[]
for i in range(R):
    f=list(range(P*i+3,P*(i+1)))
    for a,b in zip(f,f[1:]):
        perm=list(range(P*R));perm[a],perm[b]=perm[b],perm[a]
        assert all(adj[perm[x]]==sum(1<<perm[y] for y in range(P*R) if adj[x]>>y&1) for x in range(P*R))
        twins.append((a,b))
seen=set()
@cache
def replay(h):
    seen.add(h)
    k,c,s=proof[h];x=literal(h)
    assert encode(x)==h
    if not h:
        assert (k,c,s)==(0,0,0);return k
    assert k>0 and c.bit_count()==1 and c&s==c and s&x==s and 1<=s.bit_count()<=3
    assert (s^c)&~adj[c.bit_length()-1]==0
    a,b=encode(x^c),encode(x^s)
    assert a<h and b<h
    assert replay(a)<=k and replay(b)<=k-1
    return k
assert replay(root)==11 and seen==set(proof)
assert (32+2)//3==11

print("four-row",dict(root=11,nodes=len(seen),obligations=2*(len(seen)-1)))
