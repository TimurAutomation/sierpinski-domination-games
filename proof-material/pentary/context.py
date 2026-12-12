"""Independent literal replay of the frozen exact contextual certificate.
Does not import the producer or search original minimax roots.
"""
from pathlib import Path
from functools import cache
import json,sys
c=json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
N=[tuple(x) for x in c["nodes"]];R=c["roots"];mapping=dict(c["mask_map"])
assert len(mapping)==len(c["mask_map"])==69078 and N[0]==()
idx={x:i for i,x in enumerate(N)};assert len(idx)==len(N)
D=[0]*len(N);S=D.copy()
for i,ch in enumerate(N):
    assert ch==tuple(sorted(set(ch))) and all(0<=j<i for j in ch)
    if i:
        assert ch
        D[i]=1+min(S[j] for j in ch);S[i]=1+max(D[j] for j in ch)
# Independent physical open mask: own row minus selector, plus transpose.
M=[]
for i in range(5):
    for j in range(5):
        h=sum(1<<(5*i+k) for k in range(5) if k!=j)
        if i!=j:h|=1<<(5*j+i)
        M.append(h)
M.extend(1<<(6*i) for i in range(5))
F=(1<<25)-1
todo=[F];seen=set();literal_edges=0
while todo:
    h=todo.pop()
    if h in seen:continue
    seen.add(h)
    assert h in mapping
    children=set()
    for m in M:
        if h&m:
            j=h&~m;assert j in mapping
            children.add(mapping[j]);todo.append(j);literal_edges+=1
    assert tuple(sorted(children))==N[mapping[h]],("bad local tree",h)
assert seen==set(mapping) and mapping[0]==0 and mapping[F]==R["full"]
assert len({mapping[h] for h in seen})==384
# Prove exact reference trees from literal masks (no declared root taken on trust).
@cache
def small(h):
    if not h:return 0
    return idx[tuple(sorted({small(h&~m) for m in (1,2,7) if h&m}))]
assert idx[(0,)]==R["T"]
assert idx[(0,R["T"])]==R["B"]
assert small(7)==R["G"]
# Independently verify the multi-component tree using exact successors.
@cache
def sumid(a):
    if not any(a):return 0
    children=set()
    for j,x in enumerate(a):
        for y in N[x]:
            b=list(a);b[j]=y;children.add(sumid(tuple(sorted(b))))
    return idx[tuple(sorted(children))]
def comb(*a):return sumid(tuple(sorted(a)))
assert comb(*([R["G"]]*4))==R["G4"]
assert comb(*([R["T"]]*7))==R["T7"]
assert comb(R["G"],R["T"])==R["GT"]
assert comb(R["diag"],R["T"])==R["diagT"]
assert comb(R["offdiag"],R["T"])==R["offdiagT"]
for i,m in enumerate(M[:25]):
    assert mapping[F&~m]==R["diag" if i//5==i%5 else "offdiag"]
assert mapping[F&~1]==R["marked"]
assert mapping[F&~1&~(1<<6)]==R["marked2"]
# Replay the exact K table. Every obligation is reconstructed independently,
# with no envelope/shortcut other than identical trees.
table={(a,b):k for a,b,k in c["K"]}
assert len(table)==len(c["K"])
seenK=set();obligations=0
def check(a,b):
    global obligations
    key=(a,b)
    if key in seenK:return table[key]
    seenK.add(key);v=table[key]
    if a==b:assert v==0;return v
    limits=[D[b]-D[a],S[b]-S[a]]
    for x in N[a]:
        alternatives=[check(x,b)]
        alternatives += [check(x,y) for y in N[b]]
        alternatives += [check(z,b)-2 for z in N[x]]
        limits.append(min(alternatives));obligations+=1
    for y in N[b]:
        alternatives=[check(a,y)+2]
        alternatives += [check(x,y) for x in N[a]]
        alternatives += [check(a,z)+2 for z in N[y]]
        limits.append(min(alternatives));obligations+=1
    assert v==max(limits),(a,b,v,limits)
    return v
assert check(R["G"],R["full"])==8 and check(R["full"],R["G"])==-8
assert check(R["G4"],R["T7"])==0 and check(R["T7"],R["G4"])==0
assert seenK==set(table)
for name,val in dict(full=(9,10),G4=(7,7),GT=(2,3),diag=(8,9),diagT=(9,10),offdiag=(7,8),offdiagT=(8,9)).items():
    assert (D[R[name]],S[R[name]])==val
# independent pair DP in increasing topological index sum.
local_count=384
# The local tree IDs are a prefix because all local descendants were inserted
# before the auxiliary reference trees.
assert all(mapping[h]<local_count for h in seen)
pair={}
for s in range(2*local_count-1):
    for a in range(max(0,s-local_count+1),min(local_count-1,s//2)+1):
        b=s-a
        if b>=local_count:continue
        if a==b==0:pair[(a,b)]=(0,0,0,0);continue
        children={tuple(sorted((x,b))) for x in N[a]}|{tuple(sorted((a,y))) for y in N[b]}
        v=[pair[z] for z in children]
        d=1+min(x[1] for x in v);st=1+max(x[0] for x in v)
        df=1+min(x[3] for x in v);sf=max(df,1+max(x[2] for x in v))
        pair[(a,b)]=(d,st,df,sf)
for a,b in [(R["full"],R["full"]),(R["marked"],R["marked"]),(R["marked"],R["marked2"])]:
    assert pair[tuple(sorted((a,b)))]==(19,20,19,20)
out=dict(status="PASS",literal_masks=len(seen),literal_edges=literal_edges,context_comparisons=len(seenK),
         context_obligations=obligations,exact_pair_entries=len(pair),
         all_original_first_selectors=25,independent_root_values="matched")
Path("review5-context-independent.json").write_text(json.dumps(out,indent=2),encoding="utf-8")
print(out,flush=True)
