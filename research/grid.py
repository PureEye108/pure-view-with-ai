import shapefile,numpy as np,json
from PIL import Image,ImageDraw
from scipy import ndimage as nd
r=shapefile.Reader('/tmp/geo/g/geopandas/datasets/naturalearth_lowres/naturalearth_lowres.shp')
FIX={'France':'FR','Norway':'NO','Kosovo':'XK','N. Cyprus':'CY','Somaliland':'SO'}
def make(names):
    # names: iso list; 1440 x 720 cells of a quarter degree, 0 = sea
    import pycountry
    G=Image.new('I',(1440,720),0);d=ImageDraw.Draw(G);miss=[]
    for s in r.iterShapeRecords():
        n=s.record['name'];a=s.record['iso_a3'];c=FIX.get(n) or getattr(pycountry.countries.get(alpha_3=a),'alpha_2',None)
        if c not in names:miss.append(n);continue
        k=names.index(c)+1;P=list(s.shape.parts)+[len(s.shape.points)]
        for x,y in zip(P,P[1:]):
            q=[((lo+180)*4,(90-la)*4) for lo,la in s.shape.points[x:y]];d.polygon(q,fill=k,outline=k)
    g=np.array(G);m=g==0;D,(iy,ix)=nd.distance_transform_edt(m,return_indices=True);g=np.where(m&(D<=5),g[iy,ix],g).ravel()
    e=np.r_[0,np.nonzero(np.diff(g))[0]+1,len(g)];print('grid runs',len(e)-1,'no country in list:',miss);return [[int(g[a]),int(b-a)] for a,b in zip(e,e[1:])]
