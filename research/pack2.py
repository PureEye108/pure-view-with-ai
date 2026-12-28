import sys,json,struct,os,collections,numpy as np,onnx,shutil,re
sys.path.insert(0,'/mnt/user-data/uploads/Bird tracking/source')
import tips,tips as t,vi,names as n,pairs
J=json.load(open('../m/pack/names.json'));B=J['birds'];N=len(B);bs={b[0]:i for i,b in enumerate(B)};be={b[1]:i for i,b in enumerate(B)}
code=['']*N
for j,l in enumerate(n.full['osea']):
    c=n.H['names'][j][3]
    if len(l)>=1 and not code[l[0]]:code[l[0]]=c
names=[[b[1],b[0],b[2] or '',code[i]] for i,b in enumerate(B)]
V={}
for sci,v in tips.FIXVI.items():
    i=n.find(sci)
    if i is not None:V.setdefault(i,v)
for k,i in n.vk.items():
    if i is None:continue
    x=n.N[k];v=(x.get('vi') or [None])[0] or (x.get('wd') or {}).get('vi')
    if v and v.lower()!=x['sci'].lower() and v.lower()!=x['en'].lower():V.setdefault(i,v)
add=0
for i,nm in enumerate(names):
    if not nm[2] and i in V:nm[2]=V[i];add+=1
    m=re.match('[Cc]him ([A-ZĐÀ-Ỹ].*)',nm[2])
    if m:nm[2]=m[1]
import autovi
AU=[];GEN={b[0].split()[0].lower() for b in B}
for i,nm in enumerate(names):
    nm[2]=re.sub(r'(vi)?=+$','',nm[2]).strip()
    if nm[2].isascii() and (nm[2]==nm[0] or nm[2].endswith('idae') or nm[2].split()[:1] and nm[2].split()[0].lower() in GEN) and nm[0]!='Dodo':nm[2]=''
    if not nm[2]:nm[2]=autovi.auto(nm[0])[0];AU.append(i)
print('translated by machine',len(AU),'of them Vietnam',sum(i in set(J['vn']) for i in AU),'empty',sum(not x[2] for x in names))
print('Vietnamese names added',add,'still missing',[names[i][0] for i in J['vn'] if not names[i][2]])
MORE={'Pachycephalidae':('Whistler','Chim huýt sáo'),'Vangidae':('Woodshrike or flycatcher-shrike','Phướn rừng, phường chèo đen'),'Acanthizidae':('Gerygone','Chích bụng vàng'),'Psittaculidae':('Parrot','Vẹt'),'Paradoxornithidae':('Parrotbill or fulvetta','Khướu mỏ dẹt, lách tách'),'Certhiidae':('Treecreeper','Đuôi cứng'),'Hemiprocnidae':('Treeswift','Yến mào'),'Campephagidae':('Cuckooshrike or minivet','Phường chèo'),'Elachuridae':('Elachura','Khướu đất đốm'),'Oriolidae':('Oriole','Vàng anh')}
kinds=[['','']];key={};kind=[]
for b in B:
    f=b[3];g=t.FAM.get(f) or f
    if g not in key:
        key[g]=len(kinds);kinds.append([t.G[g][0],vi.GV[g][0]] if g in t.G else list(MORE.get(g,('Family '+g,'Họ '+g))))
    kind.append(key[g])
assert len(kinds)<=256,len(kinds)
# countries: 12 numbers for the months of each bird, from the older file, carried over to the new list
O=n.H;b=n.b;a=struct.unpack('<I',b[8:12])[0];s0=16+a
ren=collections.defaultdict(dict)
for i,en,sci,cs in O['renamed']:
    k=n.find(sci,en)
    for c in cs:
        if k is not None:ren[c][i]=k
blob=bytearray();C=[]
def put(iso,name,d):
    ids=sorted(d);C.append([iso,name,len(blob),len(ids)]);blob.extend(np.array(ids,'<u2').tobytes());blob.extend(np.array([d[i] for i in ids],np.uint8).tobytes())
for iso,name,off,m in O['countries']:
    if iso=='VN':continue
    c=b[s0+off:s0+off+m*14];ids=np.frombuffer(c[:2*m],'<u2');q=np.frombuffer(c[2*m:],np.uint8).reshape(m,12);d={}
    for i,r in zip(ids,q):
        for k in ([ren[iso][int(i)]] if int(i) in ren[iso] else n.full['osea'][int(i)]):
            d[k]=np.maximum(d[k],r) if k in d else r
    put(iso,name,d)
P=np.fromfile('../m/pack/prior.bin','<f4').reshape(4,12,N);print('prior',P.min(),P.max())
for j,iso in enumerate(['VN','VN-1','VN-2','VN-3']):
    d={}
    for i in np.nonzero((P[j]>-19.55).any(0))[0]:
        r=P[j,:,i];d[int(i)]=np.where(r>-19.55,np.clip(np.round((r+20.7)*12),1,255),0).astype(np.uint8)
    put(iso,'Vietnam',d);v=P[j];print(iso,len(d),'levels below table',np.unique(np.round(v[v<-14.5],2))[:6])
vals=P[0];soft=[int(i) for i in range(N) if np.isclose(P[0,:,i],-15.0,atol=.01).any()]
oldsoft={k for i in O['soft'] for k in n.full['osea'][i]};soft=sorted(set(soft)|oldsoft)
notes={}
for sci,(look,_) in t.T.items():
    i=n.find(sci)
    if i is not None:notes[i]=[look,vi.TV.get(sci,('',''))[0]]
for sci,x in t.NOTE.items():
    i=n.find(sci)
    if i is not None:notes[i]=[x[0][0],x[1][0]]
PR=[]
L=[v for k,v in vars(pairs).items() if isinstance(v,list) and v and isinstance(v[0],tuple)][0]
for x,y,e,w in L:PR.append([be[x],be[y],e,w])
shots={};pics=bytearray()
if os.path.exists('exsel.json'):
    for i,l in json.load(open('exsel.json')).items():
        for x in l:
            if not x['ok']:continue
            d=open('ex/'+x['f'],'rb').read();shots.setdefault(i,[]).append([len(pics),len(d),x['att'].replace(', some rights reserved','').replace(', no rights reserved','')+' iNaturalist, cropped']);pics.extend(d)
import grid
grd=grid.make([c[0] for c in C])
H=json.dumps(dict(auto=AU,real=json.load(open('real.json')),grid=grd,names=names,kind=kind,kinds=kinds,countries=C,soft=soft,trace=J['trace'],osea=J['osea'],notes=notes,pairs=PR,shots=shots),ensure_ascii=False,separators=(',',':')).encode()
os.makedirs('../m/models',exist_ok=True)
with open('../m/models/birds.tmp','wb') as f:f.write(b'PVAIBRD1'+struct.pack('<I',len(H))+H+struct.pack('<I',len(blob))+blob+pics)
os.replace('../m/models/birds.tmp','../m/models/birds.dat')
print('kinds',len(kinds),'countries',len(C),'soft',len(soft),'notes',len(notes),'pairs',len(PR),'birds with photos',len(shots),'photos',sum(map(len,shots.values())),'MB',os.path.getsize('../m/models/birds.dat')/1e6,'codes',sum(map(bool,code)))
if '--models' in sys.argv:
    for s,d in(('birdtrace.onnx','birdtrace.onnx'),('osea.onnx','osea.onnx'),('yolox.onnx','finder.onnx'),('names1024.bin','bioclip-names.bin')):shutil.copy('../m/pack/'+s,'../m/models/'+d)
    if not os.path.exists('../m/models/bioclip.bin'):os.link('../m/pack/b25.bin','../m/models/bioclip.bin')
    for k in('gpu','cpu'):
        m=onnx.load(f'../m/pack/b25-{k}.onnx',load_external_data=False)
        for x in m.graph.initializer:
            for e in x.external_data:
                if e.key=='location':e.value='bioclip.bin'
        onnx.save(m,f'../m/models/bioclip-{k}.onnx')
