import json,glob,os
exec(open('go.py').read().split("os.makedirs('out'")[0].replace("max_batch_size=200","max_batch_size=90"))
X={'My own order':'My own sorting','Forget my own order':'Delete my own sorting','Your own order is remembered for this folder.':'Your own sorting of the photos is saved for this folder.','Mixed order':'Random sorting','Turn the order around':'Reverse the sorting'}
for f in sorted(glob.glob('out/*.json')):
    l=os.path.basename(f)[:-5]
    if l in('fr','es','de'):continue
    d=json.load(open(f))
    for k,o in zip(X,tr(l,list(X.values()))):
        if '\0' not in o:d[k]=o
    json.dump(d,open(f,'w'),ensure_ascii=False,indent=0);print(l,[d.get(k) for k in X],flush=True)
