"""Exact lower-game oracle on S_3^3 with free Dominator passes.
Two graph generators; arbitrary extreme predomination. 0=uncomputed.
"""
import argparse
from itertools import product
from pathlib import Path
import runpy
parser=argparse.ArgumentParser()
parser.add_argument('--literal',action='store_true')
args=parser.parse_args()
p=3;n=3;N=p**n;ALL=(1<<N)-1
words=list(product(range(p),repeat=n))
def literal():
    g=[set() for _ in words]
    for i,a in enumerate(words):
        for j,b in enumerate(words):
            h=next((k for k in range(n) if a[k]!=b[k]),n)
            if h<n and all(a[k]==b[h] and b[k]==a[h] for k in range(h+1,n)):g[i].add(j)
    return g
def recursive(p,n):
    if n==1:return [set(range(p))-{i} for i in range(p)]
    h=recursive(p,n-1);q=p**(n-1)
    g=[{i*q+x for x in h[j]} for i in range(p) for j in range(q)]
    for i in range(p):
        for j in range(i+1,p):
            a=i*q+j*(q-1)//(p-1);b=j*q+i*(q-1)//(p-1)
            g[a].add(b);g[b].add(a)
    return g
G=literal() if args.literal else recursive(p,n)
assert G==(recursive(p,n) if args.literal else literal())
assert [i for i,g in enumerate(G) if len(g)==2]==[0,13,26]
expected={False:[(11,11),(11,11),(11,11),(10,10)],
          True:[(15,15),(14,15),(14,14),(14,14)]}
for total in (False,True):
    masks=[sum(1<<j for j in (s if total else s|{i})) for i,s in enumerate(G)]
    D,S=bytearray(1<<N),bytearray(1<<N)
    counts=[0,0]
    # D pass has no move cost; S always plays a real legal move.
    # D(U) may depend on S(U), but S(U) only depends on strictly larger masks.
    def fd(u):
        if u==ALL:return 0
        if D[u]:return D[u]-1
        counts[0]+=1
        b=fs(u)
        for m in masks:
            v=u|m
            if v!=u:
                z=1+fs(v)
                if z<b:b=z
        D[u]=b+1
        return b
    def fs(u):
        if u==ALL:return 0
        if S[u]:return S[u]-1
        counts[1]+=1
        b=0
        for m in masks:
            v=u|m
            if v!=u:
                z=1+fd(v)
                if z>b:b=z
        assert b>0
        S[u]=b+1
        return b
    for k in range(3,-1,-1):
        u=sum(1<<(13*j) for j in range(k))
        ans=fd(u),fs(u)
        assert ans==expected[total][k],(total,k,ans)
        print('total',total,'predominated extremes',k,'free-D-pass values',ans,'states',counts,flush=True)
    del D,S
print('PASS exact pass-aware game oracle; literal and recursive adjacency agree')
