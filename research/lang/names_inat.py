import csv,io,zipfile,json
A=set(json.load(open('taxa.json')));z=zipfile.ZipFile('inat.zip');csv.field_size_limit(10**7)
F=dict(fr='french',es='spanish',de='german',it='italian',pt='portuguese',nl='dutch',sv='swedish',da='danish',no='norwegian',fi='finnish',pl='polish',cs='czech',sk='slovak',hu='hungarian',ro='romanian',bg='bulgarian',el='greek',tr='turkish',ru='russian',uk='ukrainian',hr='croatian',sr='serbian',sl='slovenian',lt='lithuanian',lv='latvian',et='estonian',ca='catalan',id='indonesian',ms='malay',zh='chinese-simplified',zt='chinese-traditional',ja='japanese',ko='korean',th='thai',vi='vietnamese')
nm={}
with z.open('taxa.csv') as f:
    for r in csv.DictReader(io.TextIOWrapper(f,'utf-8')):
        n=r.get('scientificName')
        if n in A: nm[(r.get('id') or '').rsplit('/',1)[-1]]=n
print(len(nm));o={};names=z.namelist()
for l,x in F.items():
    fn=[n for n in names if n==f'VernacularNames-{x}.csv' or n.startswith(f'VernacularNames-{x}') and x in('norwegian','portuguese')]
    d={}
    for q in fn:
        with z.open(q) as f:
            for r in csv.DictReader(io.TextIOWrapper(f,'utf-8')):
                n=nm.get(r['id'].rsplit('/',1)[-1])
                if n:d.setdefault(n,[]).append(r['vernacularName'])
    o[l]={n:v[0] for n,v in d.items()};print(l,fn,len(o[l]))
json.dump(o,open('inat.json','w'),ensure_ascii=False)
