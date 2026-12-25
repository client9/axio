"""Exploratory study for Experiment 07. See docs/experiment-07-study.md.

usage, from the repository root:
    python3 -I scripts/study07/measure.py DATA [MEASURE ...]

DATA comes from the program changed by collect.patch. Payoff is the number of
listed functions that one more round reaches when a candidate is kept alone.
"""
import sys,math,collections,statistics as st
D=sys.argv[1]; only=sys.argv[2:]
vec=lambda t: tuple(map(int,t.split(',')))
B=[l.split('\t') for l in open(D+'/behaviors.tsv').read().splitlines()]
out=[vec(b[0]) for b in B]; known=[b[1]=='1' for b in B]; target=[b[2]=='1' for b in B]
C=[l.split('\t') for l in open(D+'/candidates.tsv').read().splitlines()]
cost=[int(c[1]) for c in C]; own=[vec(c[3]) for c in C]; pay=[len([x for x in c[4].split(',') if x]) for c in C]
swap=lambda o:o if len(o)==6 else tuple(o[i%6*6+i//6] for i in range(36))
ident={o:i for i,o in enumerate(out)}
reach=[]
for c,o in zip(C,own):
    r=set(map(int,c[5].split(','))) if c[5] else set()
    r-={ident.get(o),ident.get(swap(o))}; reach.append(r)
def straight(o):
    if len(o)==6: return len({o[i+1]-o[i] for i in range(1,5)})==1
    a=o[7]; dx=o[13]-a; dy=o[8]-a
    return all(o[x*6+y]==a+dx*(x-1)+dy*(y-1) for x in range(1,6) for y in range(1,6))
S_=[straight(o) for o in out]; so=[straight(o) for o in own]
def order(o):
    r={v:i for i,v in enumerate(sorted(set(o)))}; return tuple(r[v] for v in o)
O=[order(o) for o in out]
n=collections.Counter(b for r in reach for b in r); N=len(C)
no=collections.Counter(o for r in reach for o in {O[b] for b in r})
base_order={O[i] for i in range(len(out)) if known[i]}
new=[{b for b in r if not known[b]} for r in reach]; tg=[{b for b in r if target[b]} for r in reach]
inv=lambda s:sum(1/n[b] for b in s); lg=lambda s:sum(math.log(N/n[b]) for b in s)
def curv(o):  # distinct second differences along both inputs
    if len(o)==6: return len({o[i+2]-2*o[i+1]+o[i] for i in range(4)})
    g=[o[i*6:i*6+6] for i in range(6)]; rows=g+[tuple(c) for c in zip(*g)]
    return len({r[i+2]-2*r[i+1]+r[i] for r in rows for i in range(4)})
M={
 'cheapest first':[-c for c in cost],
 'distinct outputs':[len(set(o)) for o in own],
 'irregular outputs':[curv(o) for o in own],
 'not straight, then cheapest':[(not s)*100-c for s,c in zip(so,cost)],
 'targets (version 2)':[len(t) for t in tg],
 'new functions (version 2)':[len(x) for x in new],
 'targets, rare count more':[inv(t) for t in tg],
 'new, rare count more':[inv(x) for x in new],
 'targets, log rarity':[lg(t) for t in tg],
 'new, log rarity':[lg(x) for x in new],
 'average rarity of new':[lg(x)/len(x) if len(x)>=20 else 0 for x in new],
 'reached by at most 5':[sum(n[b]<=5 for b in x) for x in new],
 'targets, not straight':[sum(not S_[b] for b in t) for t in tg],
 'new, not straight':[sum(not S_[b] for b in x) for x in new],
 'share of new not straight':[sum(not S_[b] for b in x)/len(x) if len(x)>=20 else 0 for x in new],
 'new, not straight, rare more':[sum(1/n[b] for b in x if not S_[b]) for x in new],
 'new order patterns':[len({O[b] for b in x}-base_order) for x in new],
 'new order patterns, rare more':[sum(1/no[o] for o in {O[b] for b in x}-base_order) for x in new],
}
sys.path.insert(0,'.'); v={'__name__':'y'}; exec(open('scripts/verify07.py').read().replace('\nmain()\n','\n'),v); REF=v['REFERENCES']
def fits(name,o):
    a,truth,rule=REF[name]
    if len(o)!=(6 if a==1 else 36): return False
    pts=[(x,) for x in range(6)] if a==1 else [(x,y) for x in range(6) for y in range(6)]
    return any(all(x is None or g==(int(not x) if fl else int(x)) for g,x in zip(o,w)) for sw in [0,1][:a] for w in [[rule(*(p[::-1] if sw else p)) for p in pts]] for fl in ([0,1] if truth else [0]))
useful={}
for name in ['addition','truncated_subtraction','multiplication','zero_test','predecessor','triangular','less_than','minimum','maximum','floor_of_half','square']:
    i=next((i for i,o in enumerate(own) if fits(name,o)),None)
    if i is not None: useful[name]=i
print('candidates',N,'behaviors',len(out),'payoff distribution',sorted(collections.Counter(pay).items()),'mean %.3f'%st.mean(pay))
print('payoff of useful blocks',{k:(pay[i],C[i][4]) for k,i in useful.items()})
top=sorted(range(N),key=lambda i:-pay[i])[:8]
if not only:
    print('best payoffs:'); [print('  ',pay[i],'cost',cost[i],C[i][2],'|',C[i][4]) for i in top]
def ranks(x):
    s=sorted(range(N),key=lambda i:(-x[i],i)); r=[0]*N
    for k,i in enumerate(s): r[i]=k
    return s,r
def mid(x):
    s=sorted(range(N),key=lambda i:x[i]); r=[0]*N; i=0
    while i<N:
        j=i
        while j+1<N and x[s[j+1]]==x[s[i]]: j+=1
        for k in range(i,j+1): r[s[k]]=(i+j)/2
        i=j+1
    return r
print(f"{'measure':32} top2 top10 top50 rankcorr | rank of "+' '.join(k[:9] for k in useful))
rp=mid(pay); res=[]
for k,x in M.items():
    if only and k not in only: continue
    s,r=ranks(x); f=lambda m:sum(pay[i] for i in s[:m])/m
    res.append((f(10),k,f"{k:32} {f(2):4.1f} {f(10):5.2f} {f(50):5.2f} {st.correlation(mid(x),rp):8.2f} | "+' '.join(f'{r[i]+1:9}' for i in useful.values())))
for _,_,t in sorted(res,reverse=True): print(t)
print('best possible top10 %.2f'%(sum(sorted(pay)[-10:])/10))
x=M['share of new not straight']; s,_=ranks(x)
import random
random.seed(1); m=sum(pay[i] for i in s[:10])/10
print('chance a random ten do as well: %.4f'%(sum(sum(pay[i] for i in random.sample(range(N),10))/10>=m for _ in range(20000))/20000))
print('its first ten:'); [print('  %.2f'%x[i],len(new[i]),'pay',pay[i],'cost',cost[i],C[i][2][-70:],'|',C[i][4],'| straight' if so[i] else '') for i in s[:10]]
