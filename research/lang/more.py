# what is still missing after go.py: the texts that came later, and texts that go.py refused
import json,re,glob,os
exec(open('go.py').read().split("os.makedirs('out'")[0].replace("beam_size=1","beam_size=2").replace("max_batch_size=200","max_batch_size=90"))
S0=''.join(open(f).read() for f in glob.glob('/home/claude/app/src/**/*.rs',recursive=True))
now=[l.split('|')[0].strip() for l in open('/home/claude/app/assets/lang.txt') if l.strip() and not l.startswith('#')]
now=[k for k in dict.fromkeys(now) if '"'+k+'"' in S0]
F=open('few.txt').read().strip().split('\n');K=F[0].split('|')[1:];few={x.split('|')[0]:dict(zip(K,x.split('|')[1:])) for x in F[1:]}
cu=dict(ru='а-я',uk='а-я',bg='а-я',sr='а-я',el='α-ω',zh='一-龥',zt='一-龥',ja='ぁ-龥',ko='가-힣',th='ก-๙')
DONE=[x.split(' ')[0]+' ' for x in open('more1.log') if ' left ' in x]
for f in sorted(glob.glob('out/*.json')):
    l=os.path.basename(f)[:-5];d=json.load(open(f))
    if l+' ' in DONE: continue
    for k,v in few.get(l,{}).items():
        if v:d[k]=v
    if few.get(l,{}).get('Get this model'): d['Get the small model']=few[l]['Get this model']
    todo=[k for k in now if k not in d and re.search('[a-z]{2}',k)]
    todo=[k for k in todo if len(k)>3]
    if todo:
        for k,o in zip(todo,tr(l,[src(k) for k in todo])):
            if '\0' in o or (l in cu and not re.search(f'[{cu[l]}]',o.lower())):continue
            d[k]=o
    json.dump(d,open(f,'w'),ensure_ascii=False,indent=0);print(l,len(todo),'left',[k for k in now if k not in d][:12],flush=True)
