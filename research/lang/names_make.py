import json,glob,re,os
from collections import defaultdict,Counter
D='/mnt/user-data/outputs/app/languages'
B=json.load(open('birds.json'));Z=json.load(open('zoo.json'))
G=defaultdict(lambda:defaultdict(dict))
pref={'no':['nb','no','nn'],'pt':['pt','pt-br'],'zh':['zh-hans','zh-cn','zh'],'zt':['zh-hant','zh-tw','zh-hk','zh'],'sr':['sr','sr-ec']}
langs=[l.split('|')[0] for l in open('/home/claude/app/assets/languages.txt')][1:]
back=defaultdict(list)
for l in langs:
    for i,x in enumerate(pref.get(l,[l])): back[x].append((l,i))
for f in glob.glob('w/*.json'):
    for n,k,g,t in json.load(open(f)):
        for l,i in back[g]:
            G[l][n].setdefault((i,0 if k=='L' else 1),[]).append(t)
try:
    from opencc import OpenCC
    TS,ST=OpenCC('t2s'),OpenCC('s2twp')
except Exception as e: TS=ST=None;print('no opencc',e)
S=dict(ru='а-я',uk='а-яії',bg='а-я',sr='а-я',el='α-ωά-ώ',zh='一-龥㐀-䶿',zt='一-龥㐀-䶿',ja='ぁ-龥',ko='가-힣',th='ก-๙')
CYR=str.maketrans({}) 
def ok(l,n,t,en):
    t=t.strip();a=t.lower()
    if not 1<len(t)<70 or '|' in t or '\n' in t:return None
    if re.match(r'^(Q\d+|.*\b(sp|spp)\.)',t):return None
    t=re.sub(r'\s*[（(][^()（）]*[)）]$','',t).strip()
    a=t.lower();g,*r=n.lower().split()
    if a==n.lower() or a==g or a.startswith(g+' ') and r and r[-1][:4] in a:return None
    if l in S and not re.search(f'[{S[l]}]',a):return None
    if l not in S and not re.search(r'[a-zà-ỹ]',a):return None
    if a==en.lower() and l not in('de','nl','da','sv','no','fr','es','it','pt','ca','id','ms'):return None
    return t
I=json.load(open('inat.json'));rep={}
en={x[1]:x[0] for x in Z};en.update({x[1]:x[0] for x in B});vi={x[1]:x[2] for x in Z};bs={x[1] for x in B}
for l in langs:
    out={}
    for n,c in G[l].items():
        for k in sorted(c):
            v=[y for y in (ok(l,n,t,en.get(n,'')) for t in c[k]) if y]
            if v:
                t=Counter(v).most_common(1)[0][0]
                if TS and l=='zh':t=TS.convert(t)
                if ST and l=='zt':t=ST.convert(t)
                out[n]=t;break
    for n,t in I[l].items():
        if n not in out:
            t=ok(l,n,t,en.get(n,''))
            if t:out[n]=t
    if l=='zt' and ST:
        for n,t in zhall.items(): out.setdefault(n,ST.convert(t))
    if l=='zh': zhall=out
    if l=='vi': out={n:t for n,t in out.items() if n not in bs and not vi.get(n)}
    # the same name for several kinds: not useful alone, stays only when it is the only sign
    open(f'{D}/{l}.names','w',encoding='utf-8').write(f'# Latin|name. From Wikidata (CC0) and iNaturalist. You can correct a line.\n'+''.join(f'{n}|{t}\n' for n,t in sorted(out.items())))
    dup=sum(c-1 for c in Counter(out.values()).values() if c>1)
    rep[l]=(sum(n in bs for n in out),sum(n not in bs for n in out),dup)
for l,r in rep.items():print(l,*r)
