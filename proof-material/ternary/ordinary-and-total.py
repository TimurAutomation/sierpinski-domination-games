"""Independent exact recursion for S_3^3, graph built by recursive copies."""
from itertools import product
from functools import lru_cache

def graph(p,n):
    if n==1:
        return [set(range(p))-{i} for i in range(p)]
    h=graph(p,n-1); q=p**(n-1)
    g=[{i*q+x for x in h[j]} for i in range(p) for j in range(q)]
    for i in range(p):
        for j in range(i+1,p):
            a=i*q+j*(q-1)//(p-1)
            b=j*q+i*(q-1)//(p-1)
            g[a].add(b);g[b].add(a)
    return g

def exact(p,n,total):
    g=graph(p,n); N=len(g); full=(1<<N)-1
    # Compare every edge to independent literal word definition.
    words=list(product(range(p),repeat=n))
    for i,a in enumerate(words):
        for j,b in enumerate(words):
            h=next((k for k in range(n) if a[k]!=b[k]),n)
            adjacent=h<n and all(a[k]==b[h] and b[k]==a[h] for k in range(h+1,n))
            assert (j in g[i])==adjacent
    masks=[sum(1<<j for j in (s if total else s|{i})) for i,s in enumerate(g)]
    # For 27 vertices two 128MiB exact value tables, 0=unknown, value+1 otherwise.
    memo=[bytearray(1<<N),bytearray(1<<N)]
    ct=[0,0]
    def f(s,t):
        if s==full:return 0
        saved=memo[t][s]
        if saved:return saved-1
        ct[t]+=1
        v=0 if t else N
        for m in masks:
            x=s|m
            if x==s:continue
            u=1+f(x,1-t)
            if t:
                if u>v:v=u
            elif u<v:v=u
        memo[t][s]=v+1
        return v
    result=(f(0,0),f(0,1))
    print("p,n,total",p,n,total,"values",result,"nonterminal states",ct,flush=True)
    return result

if __name__=="__main__":
    assert exact(3,2,False)==(4,4)
    assert exact(3,2,True)==(5,5)
    assert exact(3,3,False)==(12,11)
    assert exact(3,3,True)==(15,15)
    print("PASS exact both starts, recursive graph plus literal edge equality")
