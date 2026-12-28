import json,re,collections,struct,numpy as np,pickle
z=np.load('../m/bioclip-2.5-vith14-avilist-2026-names.npz',allow_pickle=True)
S=[str(x) for x in z['scientific']];C=[str(x) for x in z['common']];F=[str(x[4]) for x in z['taxonomy']]
nrm=lambda s:re.sub('[^a-z]','',s.lower().replace('gray','grey').replace("'s",'s'))
root=lambda s:re.sub('(us|a|um|is|e|es|i|os|on|er|ra|rum)$','',s)
bs={s.lower():i for i,s in enumerate(S)};bc={nrm(c):i for i,c in enumerate(C)}
ep=collections.defaultdict(list)
for i,s in enumerate(S):ep[root(s.split()[1])].append(i)
MAN=json.load(open('man.json')) if __import__('os').path.exists('man.json') else {}
def find(sci,en='',fam=None):
    l=' '.join(sci.lower().split()[:2])
    if l in MAN:return bs[MAN[l].lower()]
    if l in bs:return bs[l]
    if en and nrm(en) in bc:return bc[nrm(en)]
    if len(l.split())==2:
        q=ep[root(l.split()[1])]
        if fam:q=[i for i in q if F[i]==fam]
        if len(q)==1:return q[0]
    return None
# models
b=open('/mnt/user-data/uploads/Pure Photo Viewer/bird-names.ppv','rb').read();a=struct.unpack('<I',b[8:12])[0];H=json.loads(b[12:12+a]);i=12+a;s=struct.unpack('<I',b[i:i+4])[0];open('../m/osea16.onnx','wb').write(b[i+4+s:])
L={'osea':[(n[1],n[0]) for n in H['names']],'wing':[(x[1],x[0]) for x in json.load(open('../m/wing_labels.json'))],'trace':[('',x['species_name'].replace('_',' ')) for x in json.load(open('../m/birdtrace.json'))]}
mp={k:[find(s,e) for s,e in v] for k,v in L.items()}
EB={nrm(x[0]):x[1] for x in json.load(open('../m/wing_labels.json'))}
OLD={'greencrestedgrosbeak':None}
def ften(e):
    n=nrm(e)
    if n in EB:
        i=find(EB[n],'')
        if i is not None:return i
    return find('',e)
mp['trace']=[ften(e) for s,e in L['trace']]
# a label of an older list also stands for the birds that were split from it later
SPLIT={'osea':{'Charadrius mongolus':['Anarhynchus atrifrons'],'Butorides striata':['Butorides atricapilla'],'Psilopogon duvaucelii':['Psilopogon cyanotis'],'Psilopogon australis':['Psilopogon cyanotis'],'Dendrocopos cathpharius':['Dryobates pernyii'],'Dryobates cathpharius':['Dryobates pernyii'],'Hirundo tahitica':['Hirundo javanica'],'Pomatorhinus ferruginosus':['Pomatorhinus phayrei'],'Turdinus crispifrons':['Gypsophila annamensis'],'Napothera crispifrons':['Gypsophila annamensis'],'Gypsophila crispifrons':['Gypsophila annamensis'],'Acridotheres burmannicus':['Acridotheres leucocephalus'],'Niltava vivida':['Niltava oatesi'],'Cinnyris jugularis':['Cinnyris ornatus'],'Chloropsis cochinchinensis':['Chloropsis moluccensis']}}
full={k:[[] if i is None else [i] for i in v] for k,v in mp.items()}
for j,(s,e) in enumerate(L['osea']):
    for c in SPLIT['osea'].get(s,[]):full['osea'][j].append(bs[c.lower()])
D='/mnt/user-data/uploads/Bird tracking/source/';N=json.load(open(D+'names.json'));fx=json.load(open(D+'fix.json'))['of']
vk={}
for k,x in N.items():
    of=fx.get(k,['','',''])
    i=find(of[0] or x['sci'],of[1] or x['en'])
    if i is None:i=find(x['sci'],x['en'])
    vk[k]=i
if __name__=='__main__':
    for k,v in mp.items():print(k,len(v),'unmapped',sum(i is None for i in v),[L[k][j] for j,i in enumerate(v) if i is None][:40] if k=='trace' else '','dups',sum(c>1 for c in collections.Counter(v).values()))
    print('VN keys unmapped',[(N[k]['sci'],fx.get(k)) for k,i in vk.items() if i is None])
    R=json.load(open('set.json'));T={r['sp']:find(r['sp'],r['en'] or '') for r in R};print('truth unmapped',[k for k,v in T.items() if v is None])
    vn={i for i in vk.values() if i is not None}|{i for i in T.values() if i is not None};print('truth not on Chim Ve list',[C[i] for i in T.values() if i is not None and i not in set(vk.values())])
    for k,v in mp.items():h={i for l in full[k] for i in l};print(k,'no label for VN bird:',[S[i]+'='+C[i] for i in sorted(vn) if i not in h])
