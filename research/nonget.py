import json,urllib.request,concurrent.futures as cf,time
U=[]
for k,q,n in (('plant','iconic_taxa=Plantae',200),('insect','iconic_taxa=Insecta',180),('mammal','iconic_taxa=Mammalia',100),('reptile','iconic_taxa=Reptilia,Amphibia',100),('fungi','iconic_taxa=Fungi',50),('spider','iconic_taxa=Arachnida',50),('fish','iconic_taxa=Actinopterygii,Mollusca',40)):
    j=json.load(urllib.request.urlopen(urllib.request.Request(f'https://api.inaturalist.org/v1/observations?place_id=6967&photos=true&quality_grade=research&per_page={n}&order_by=random&d2=2026-05-31&{q}',headers={'User-Agent':'bird-test'}),timeout=60));time.sleep(1)
    for i,o in enumerate(j['results']):U.append((f'non2/{k}{i}.jpg',o['photos'][0]['url'].replace('square','large')))
def g(x):
    try:open(x[0],'wb').write(urllib.request.urlopen(x[1],timeout=40).read());return 1
    except Exception as e:return str(e)
with cf.ThreadPoolExecutor(8) as p:r=list(p.map(g,U));print(len(U),sum(x==1 for x in r))
