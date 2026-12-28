# picks up to 2 clear example photos per bird: the bird is large enough and the model names it rightly
import json,io,os,time,urllib.request,numpy as np,onnxruntime as o,concurrent.futures as cf
from PIL import Image,ImageOps
J=json.load(open('../m/pack/names.json'));E=json.load(open('ex.json'));VN=J['vn'];os.makedirs('ex',exist_ok=True)
s=o.SessionOptions();s.intra_op_num_threads=1
Y=o.InferenceSession('../m/pack/yolox.onnx',s);T=o.InferenceSession('../m/pack/birdtrace.onnx',s);tn=T.get_inputs()[0].name;yn=Y.get_inputs()[0].name
back={}
for k,l in enumerate(J['trace']):
    for i in l:back.setdefault(i,[]).append(k)
vnk=sorted({k for i in VN for k in back.get(i,[])})
def box(im):
    r=640/max(im.size);w,h=int(im.width*r),int(im.height*r);a=np.full((640,640,3),114,np.uint8);a[:h,:w]=np.asarray(im.resize((w,h),2));x=a[:,:,::-1].astype(np.float32).transpose(2,0,1)[None]
    p=Y.run(None,{yn:x})[0][0];g=[];st=[]
    for q in(8,16,32):
        n=640//q;yy,xx=np.mgrid[:n,:n];g.append(np.stack([xx.ravel(),yy.ravel()],1));st.append(np.full(n*n,q))
    g=np.concatenate(g);st=np.concatenate(st)[:,None];c=(p[:,:2]+g)*st;z=np.exp(p[:,2:4])*st;q=p[:,4]*p[:,5+14];i=q.argmax();return q[i],np.r_[c[i],z[i]]/r,(q>.5*q[i])&((np.abs(c-c[i])>z[i]*.6).any(1))
def get(u):
    for k in range(3):
        try:return Image.open(io.BytesIO(urllib.request.urlopen(u,timeout=30).read()))
        except Exception as e:time.sleep(1+k)
def one(i):
    out=[];sp=[]
    ks=back.get(i,[])
    for c in E.get(str(i),[])[:9]:
        im=get(c['url'])
        if im is None:continue
        im=ImageOps.exif_transpose(im).convert('RGB');q,(x,y,w,h),_=box(im);m=max(w,h);lo=min(im.size)
        if q<.5 or m<.3*lo:continue
        a=int(min(m*1.12,lo));x0=int(min(max(x-a/2,0),im.width-a));y0=int(min(max(y-a/2,0),im.height-a));z=np.asarray(im.crop((x0,y0,x0+a,y0+a)).resize((384,384),3),np.float32).transpose(2,0,1)[None]/255
        r=T.run(None,{tn:z})[0].ravel();r=r-r.max();ok=bool(ks) and max(ks,key=lambda k:r[k])==max(vnk,key=lambda k:r[k])
        a=int(min(m*1.45,lo));x0=int(min(max(x-a/2,0),im.width-a));y0=int(min(max(y-a/2,0),im.height-a));e=im.crop((x0,y0,x0+a,y0+a));e.thumbnail((340,340),1);e=(ok,c,e)
        (out if ok else sp).append(e)
        if len(out)==2 and out[0][1]['att']!=out[1][1]['att'] or len(out)==3:break
    l=out[:1]+[z for z in out[1:] if z[1]['att']!=out[0][1]['att']][:1];l=l if len(l)==2 else out[:2]
    if not l:l=sp[:1] if not ks else []
    for n,(ok,c,e) in enumerate(l):e.save(f'ex/{i}-{n}.jpg',quality=80)
    return i,[dict(f=f'{i}-{n}.jpg',att=c['att'],lic=c['lic'],ok=ok) for n,(ok,c,e) in enumerate(l)]
if __name__=='__main__':
    R={}
    with cf.ThreadPoolExecutor(4) as p:
        for k,(i,l) in enumerate(p.map(one,VN)):
            R[i]=l
            if k%20==0:json.dump(R,open('exsel.json','w'));print(k,sum(bool(v) for v in R.values()),sum(len(v) for v in R.values()),flush=True)
    json.dump(R,open('exsel.json','w'));print('done',sum(bool(v) for v in R.values()),sum(len(v) for v in R.values()))
