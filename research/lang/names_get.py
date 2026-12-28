import json,struct,requests,time,os,sys
from concurrent.futures import ThreadPoolExecutor
A=json.load(open('taxa.json')) if os.path.exists('taxa.json') else None
if A is None:
    f=open('/mnt/user-data/uploads/Pure Photo Viewer/animal-names.ppv','rb').read(60_000_000);n=struct.unpack('<I',f[8:12])[0];z=json.loads(f[12:12+n])
    b=open('/home/claude/m/models/birds.dat','rb').read(80_000_000)
    print(b[:16]);json.dump([x[:3] for x in z['names']],open('zoo.json','w'),ensure_ascii=False);print(len(z['names']),z['names'][:3])
    for k in range(0,33,4):
        m=struct.unpack('<I',b[k:k+4])[0]
        if 1e5<m<3e7 and b[k+4:k+5]==b'{': h=json.loads(b[k+4:k+4+m]);break
    print(h.keys());json.dump(h['names'],open('birds.json','w'),ensure_ascii=False);print(len(h['names']),h['names'][:3])
    A=sorted({x[1] for x in z['names']}|{x[1] for x in h['names']});json.dump(A,open('taxa.json','w'))
print(len(A))
L="fr es de it pt pt-br nl sv da nb no nn fi pl cs sk hu ro bg el tr ru uk hr sr sr-ec sl lt lv et ca id ms zh zh-hans zh-cn zh-hant zh-tw zh-hk ja ko th vi".split()
lang=','.join(f'"{l}"' for l in L);S=requests.Session();S.headers['User-Agent']='PureViewWithAi/0.2 (https://pureeye.art; bird names)'
os.makedirs('w',exist_ok=True);N=250
def go(i):
    f=f'w/{i}.json'
    if os.path.exists(f):return
    v=' '.join(json.dumps(x) for x in A[i:i+N])
    q=f'SELECT ?n ?k ?l WHERE {{ VALUES ?n {{ {v} }} ?i wdt:P225 ?n . {{ ?i rdfs:label ?l BIND("L" AS ?k) }} UNION {{ ?i wdt:P1843 ?l BIND("C" AS ?k) }} FILTER(LANG(?l) IN ({lang})) }}'
    for t in range(8):
        try:
            r=S.post('https://query.wikidata.org/sparql',data={'query':q},headers={'Accept':'application/sparql-results+json'},timeout=90)
            if r.status_code==200:
                o=[(b['n']['value'],b['k']['value'],b['l']['xml:lang'],b['l']['value']) for b in r.json()['results']['bindings']];o=[x for x in o if x[3].lower()!=x[0].lower()];json.dump(o,open(f,'w'),ensure_ascii=False);return
            time.sleep(int(r.headers.get('Retry-After',5))+3*t)
        except Exception as e: time.sleep(5+5*t)
    print('fail',i,flush=True)
with ThreadPoolExecutor(3) as ex: list(ex.map(go,range(0,len(A),N)))
print('done',len(os.listdir('w')))
