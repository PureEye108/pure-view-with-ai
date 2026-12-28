# words written by Claude win; short texts that look invented are taken away (English is shown then)
import json,glob,os,re
W={}
for f in ('few.txt','few2.txt','few3.txt'):
    L=open(f).read().strip().split('\n');K=L[0].split('|')[1:]
    for x in L[1:]:
        l,*v=x.split('|');W.setdefault(l,{}).update({k:a for k,a in zip(K,v) if a})
H=open('hand.txt').read().strip().split('\n');hk=set(l.split('|')[0] for l in H)
out={};RISK=set(json.load(open('risk.json')))
for f in sorted(glob.glob('out/*.json')):
    l=os.path.basename(f)[:-5];d=json.load(open(f));w=W.get(l,{});d.update(w);cj=l in('zh','zt','ja','ko');n=0
    if l not in('fr','es','de'):
        for k,v in list(d.items()):
            if k in w or k in hk or k in RISK or len(k)>40 or l in('zh','zt','ja'): continue
            words=len(k.split());a=v.split();lim=(.55*len(k)+3.2) if cj else (1.55*len(k)+6)
            stems=[re.sub(r'\W','',x.lower())[:5] for x in a if len(x)>4];rep=len(stems)-len(set(stems))
            bad=len(v)>lim or rep>(1 if words>4 else 0) or (len(k)<=24 and re.search(r'\d',v) and not re.search(r'\d',k)) or (l!='th' and not cj and len(a)>1.6*words+1.5)
            if bad: del d[k];n+=1
    json.dump(d,open(f,'w'),ensure_ascii=False,indent=0);out[l]=n
print(out)
