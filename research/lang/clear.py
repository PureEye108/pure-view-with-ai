import json,glob,os,re
exec(open('go.py').read().split("os.makedirs('out'")[0].replace("max_batch_size=200","max_batch_size=90").replace("beam_size=1","beam_size=2"))
P=[l.rstrip('\n').split('|') for l in open('clear.txt') if '|' in l]
now={l.split('|')[0].strip() for l in open('/home/claude/app/assets/lang.txt')}
P=[p for p in P if p[0] in now];hk={l.split('|')[0] for l in open('hand.txt')}
for f in('few.txt','few2.txt','few3.txt'): hk|=set(open(f).readline().strip().split('|'))
P=[p for p in P if p[0] not in hk];print(len(P))
cu=dict(ru='а-я',uk='а-я',bg='а-я',sr='а-я',el='α-ω',zh='一-龥',zt='一-龥',ja='ぁ-龥',ko='가-힣',th='ก-๙')
json.dump([p[0] for p in P],open('risk.json','w'))
done=set(json.load(open('cdone.json'))) if os.path.exists('cdone.json') else set()
for f in sorted(glob.glob('out/*.json')):
    l=os.path.basename(f)[:-5]
    if l in('fr','es','de') or l in done:continue
    d=json.load(open(f));n=0
    for (k,s),o in zip(P,tr(l,[s for k,s in P])):
        d.pop(k,None);o=re.sub(r'^[^:：]{3,20}[:：] *','',o) if s.startswith('Transition:') and not k.endswith(':') else o
        cj=l in('zh','zt','ja','ko');lim=.75*len(s)+4 if cj else 1.5*len(s)+7
        a=o.split();st=[re.sub(r'\W','',x.lower())[:5] for x in a if len(x)>4]
        if '\0' in o or not o or len(o)>lim or len(st)-len(set(st))>0 or (l in cu and not re.search(f'[{cu[l]}]',o.lower())):n+=1;continue
        if not k.endswith('.'):o=o.rstrip('.。')
        if k.endswith(':') and not o.endswith((':','：')):o+=':'
        if k[0].isupper():o=o[0].upper()+o[1:]
        elif l not in('zh','zt','ja','ko','th'):o=o[0].lower()+o[1:]
        d[k]=o
    json.dump(d,open(f,'w'),ensure_ascii=False,indent=0);done.add(l);json.dump(sorted(done),open('cdone.json','w'));print(l,'dropped',n,flush=True)
