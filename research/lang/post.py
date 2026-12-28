# out/*.json -> languages/*.txt ; takes away doubled words and doubled sentences
import json,re,glob,os,sys
from difflib import SequenceMatcher as SM
D='/mnt/user-data/outputs/app/languages';os.makedirs(D,exist_ok=True)
hand={l.split('|')[0] for l in open('/home/claude/mt/hand.txt')}
names={l.split('|')[0]:l.strip().split('|')[1:] for l in open('/home/claude/app/assets/languages.txt')}
def clean(k,o,l):
    o=re.sub(r'\s+',' ',o).strip()
    for _ in range(3):
        n=re.sub(r'(?i)(?<!\w)(\w[\w\'’ -]{2,60}?)[,;.]? +\1(?!\w)',r'\1',o)
        if n==o:break
        o=n
    if l=='th' and len(o)>1.25*len(k) and len(k)>25:
        q='';
        for x in o.split(' '):
            if q and len(q)+len(x)>1.12*len(k):break
            q=(q+' '+x).strip()
        if len(q)>.45*len(k):o=q
    cj=l in('zh','zt','ja','ko','th')
    ks=re.split(r'(?<=[.!?:]) +',k);os_=[x for x in re.split(r'(?<=[.!?:]) +|(?<=[。！？])',o) if x]
    if len(os_)>len(ks): # more sentences than the original: the last ones were invented
        os_=os_[:len(ks)]
    if len(ks)==len(os_):
        r=[]
        for q,x in zip(ks,os_):
            n=len(re.findall(r'[,;](?!\d)',q));x=re.sub(r'(\d),(\d)',r'\1‚\2',x);p=re.findall(r'[^,;，、；]+[,;，、；]?',x)
            if len(p)>n+1 and len(x)>(.62 if cj else 1.7 if l in('de','hu','pl','cs','sk','ru','uk','bg','lt','lv','et','fi','sl') else 1.3)*len(q):
                y=''.join(p[:n+1]).rstrip(',;，、； ')
                if len(y)>=(.28 if cj else .6)*len(q): x=y+(x[-1] if x[-1] in '.!?。！？:' else '')
            r.append(x.replace('‚',',') if l!='de' else re.sub(r'(\d)‚(\d)',r'\1,\2',x))
        o=('' if l in('zh','zt','ja') else ' ').join(r)
    m=re.match(r'(?s)^(\S{3,})( .*?[^.!?:;,]) \1(?= |$)',o)
    if m and l!='de' and k.split()[0].lower() not in [x.lower() for x in k.split()[1:]] and len(m[1]+m[2])>=.5*len(k): o=m[1]+m[2]
    w=o.split()
    if len(k.split())==1 and len(w)>1 and all(x[:2].lower()==w[0][:2].lower() for x in w): o=w[0].strip(',;')
    o=o.replace('...','...').replace(' ,',',')
    if k.endswith(':') and not o.endswith((':','：')): o=o.rstrip('.。 ')+':'
    if not k.endswith(':') and o.endswith(':'):o=o[:-1]
    o=re.sub(r'[:：]{2,}$',':',o)
    if k.endswith('...'): o=o.rstrip('.… 。')+' ...'
    return o
H3=open('/home/claude/mt/hand3.txt').read().strip().split('\n');K3=H3[0][1:].split('|');X3={x.split('|')[0]:dict(zip(K3,x.split('|')[1:])) for x in H3[1:]}
rep={}
for f in sorted(glob.glob('/home/claude/mt/out/*.json')):
    l=os.path.basename(f)[:-5];d={**json.load(open(f)),**X3.get(l,{})};out=[f'# {names[l][1]}. Translated by a computer. You can correct a line: English|{names[l][1]}. Start the program again afterwards.'];ch=0
    for k,o in d.items():
        k2=k.strip()
        if not k2 or '|' in k2 or '\n' in k2:continue
        n=clean(k2,o,l);ch+=n!=o
        if n and n!=k2: out.append(f'{k2}|{n}')
    open(f'{D}/{l}.txt','w',encoding='utf-8').write('\n'.join(out)+'\n');rep[l]=(len(out)-1,ch)
print(rep)
