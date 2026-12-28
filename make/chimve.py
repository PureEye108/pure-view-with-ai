"""Takes the bird calendar of Vietnam from the website Chim Ve (https://chim-ve.pureeye.workers.dev) and writes assets/chimve.json.
Run it again after the data of the website changed. Places of threatened birds are left out."""
import json, os, urllib.request
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')); U = 'https://chim-ve.pureeye.workers.dev/'
s = urllib.request.urlopen(urllib.request.Request(U, headers={'User-Agent': 'Mozilla/5.0'})).read().decode(); D, _ = json.JSONDecoder().raw_decode(s[s.index('D={"birds"') + 2:])
ids = [x['id'] for x in D['sites']]; B = []
for b in D['birds']:
    r = b['iucn'] in ('CR', 'EN', 'VU'); p = {}
    if not r:
        for i, m in sorted(b['s'].items(), key=lambda x: -sum(x[1]))[:12]:
            if i in ids and sum(m): p[ids.index(i)] = ''.join('0123456789'[0 if not v else min(9, 1 + v.bit_length())] for v in m)
    e = [b['k'], b['en'], b['sci'], b['vi'], b['c'], b.get('a', -1), b.get('l', -1), b['iucn'] if r else '', b.get('look', ''), b.get('lv', ''), '' if r else b.get('find', ''), '' if r else b.get('fv', ''), ''.join('0123456789'[min(9, v // 10)] for v in b['q']), p, b.get('sp') or [], b.get('au') or [], 1 if b.get('ay') else 0]; B.append(e)
P = [[x['id'], x['en'], x['vi'], x['prov'], D['places'][x['id']]['en'], D['places'][x['id']]['vi']] for x in D['sites']]
A = {v: k for k, v in D['alias'].items()}
json.dump({'built': D['meta']['built'], 'birds': B, 'places': P, 'same': A}, open('assets/chimve.json', 'w', encoding='utf8'), ensure_ascii=False, separators=(',', ':')); print(len(B), len(P), os.path.getsize('assets/chimve.json'))
