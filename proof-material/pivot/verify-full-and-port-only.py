"""Independent literal pivot certificates for port-only and full p5 graphs."""
import json
from itertools import product
from pathlib import Path
from functools import cache
def adj(x,y):
    if x==y:return False
    h=next(i for i in range(2) if x[i]!=y[i])
    return all(x[t]==y[h] and y[t]==x[h] for t in range(h+1,2))
def verify(file,words,g,k):
    cert={}
    for l in Path(file).read_text().splitlines():
        h,b,c,s=map(int,l.split());assert h not in cert;cert[h]=(b,c,s)
    A=[sum(1<<j for j,y in enumerate(words) if adj(x,y)) for x in words]
    used=set()
    @cache
    def visit(h):
        used.add(h);b,c,s=cert[h]
        if h==0:assert (b,c,s)==(0,0,0);return b
        assert b>0 and c.bit_count()==1 and c&s==c and s&h==s
        assert 1<=s.bit_count()<=g+1 and (s^c)&~A[c.bit_length()-1]==0
        assert visit(h^c)<=b and visit(h^s)<=b-1
        return b
    assert visit((1<<len(words))-1)==k and used==set(cert)
    assert (len(words)+g)//(g+1)==k
    return dict(root=k,nodes=len(used),obligations=2*(len(used)-1))
port=[(i,j) for i in range(5) for j in range(5) if i!=j]

base=Path(__file__).parent
print("port-only",verify(base/"port-only5.txt",port,2,7))
print("full-p5",verify(base/"full-p5.txt",list(product(range(5),repeat=2)),3,7))
