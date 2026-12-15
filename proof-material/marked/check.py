from itertools import product
from functools import lru_cache
import json
out=[]
for p in (3,4):
 V=list(product(range(p),repeat=2))
 def adj(a,b):return a!=b and (a[0]==b[0] or a[0]==b[1] and a[1]==b[0])
 for total in (False,True):
  M=[sum(1<<j for j,b in enumerate(V) if adj(a,b) or not total and a==b) for a in V]
  for k in range(p+1):
   G=tuple(M+[1<<(i*p+i) for i in range(k)])
   Q=1<<(p if not total else p-1)
   @lru_cache(None)
   def f(h):
    if not h:return 0,0,0
    ch=[f(h&~g) for g in G if g&h]
    a=min(x[0] for x in ch);b=max(x[0] for x in ch)
    def le(q):
     if q<0:return False
     if q%(2*Q)==0:return b<q
     delta=q&-q
     return le(q-delta) or (b<q and a<=q+delta-2*Q)
    lo=0;hi=Q*h.bit_count()
    while lo<hi:
     q=(lo+hi)//2
     if le(q):hi=q
     else:lo=q+1
    return lo,1+min(x[2] for x in ch),1+max(x[1] for x in ch)
   mu,d,s=f((1<<(p*p))-1)
   assert mu==(2*p-2 if not total else 2*p-1+(0.5 if k else 0))*Q
   out.append(dict(p=p,total=total,k=k,mu_num=mu,mu_den=Q,d=d,s=s,states=f.cache_info().currsize))
   print(out[-1],flush=True)
json.dump(out,open('marked-ports.json','w'))
