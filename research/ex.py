# openly licensed example pictures (CC0, CC BY, CC BY-SA) of the birds of Vietnam, from iNaturalist taxon photos
import json,urllib.request,urllib.parse,time,names as n,os
P=json.load(open('../m/pack/names.json'));vn=P['vn'];out=json.load(open('ex.json')) if os.path.exists('ex.json') else {}
def g(u):
    for k in range(5):
        try:return json.load(urllib.request.urlopen(urllib.request.Request(u,headers={'User-Agent':'pure-view/1.0'}),timeout=60))
        except Exception as e:time.sleep(5+10*k)
    return {}
for i in vn:
    if str(i) in out:continue
    s=n.S[i];r=g('https://api.inaturalist.org/v1/observations?taxon_name=%s&quality_grade=research&photo_license=cc0,cc-by,cc-by-sa&photos=true&order_by=votes&per_page=12&iconic_taxa=Aves'%urllib.parse.quote(s)).get('results',[])
    L=[]
    for o in r:
        for p in o['photos'][:1]:
            if p.get('license_code') in('cc0','cc-by','cc-by-sa'):L.append(dict(url=p['url'].replace('square','medium'),lic=p['license_code'],att=p['attribution'],vn=6847 in (o.get('place_ids') or [])))
    out[str(i)]=L
    if len(out)%25==0:json.dump(out,open('ex.json','w'));print(len(out),sum(bool(v) for v in out.values()),flush=True)
    time.sleep(1.0)
json.dump(out,open('ex.json','w'));print('end',len(out),sum(bool(v) for v in out.values()))
