import sys,os,glob,json,numpy as np,onnxruntime as o,random
from PIL import Image,ImageOps
R=json.load(open('set.json'));B=json.load(open('o/boxes.json'));random.seed(1);J=[]
for f in sorted(glob.glob('non2/*.jpg')):J.append((f,'mid',0));J.append((f,'rand',0))
for f in sorted(glob.glob('non/*.jpg')):J.append((f,'mid',2))
for r,b in zip(R,B):
    ex=r['part']=='exam';f='full/'+r['f']
    if ex:J.append((f,'mid',3))
    else:
        if b:J.append((f,('k',b,2.5),1));J.append((f,('bg',b),0))
        J.append((f,'mid',1))
w,n=int(sys.argv[1]),int(sys.argv[2]);s=o.SessionOptions();s.intra_op_num_threads=1;m=o.InferenceSession('../m/pack/birdtrace.onnx',s);O=[];K=[]
for q,(f,h,y) in enumerate(J):
    if q%n!=w:continue
    try:im=ImageOps.exif_transpose(Image.open(f)).convert('RGB')
    except Exception:continue
    lo=min(im.size);W,H=im.size
    if h=='mid':a=max(int(max(W,H)*.62),16);a=min(a,lo);x,y0=(W-a)/2,(H-a)/2
    elif h=='rand':a=int(lo*random.uniform(.2,.6));x,y0=random.uniform(0,W-a),random.uniform(0,H-a)
    elif h[0]=='k':b=h[1];a=int(min(max(b['w']*W,b['h']*H)*h[2],lo));x=min(max(b['x']*W-a/2,0),W-a);y0=min(max(b['y']*H-a/2,0),H-a)
    else:
        b=h[1];cx,cy,bw,bh=b['x']*W,b['y']*H,b['w']*W,b['h']*H;ok=False
        for _ in range(60):
            a=int(lo*random.uniform(.12,.5));x,y0=random.uniform(0,W-a),random.uniform(0,H-a)
            if x+a<cx-bw*.6 or x>cx+bw*.6 or y0+a<cy-bh*.6 or y0>cy+bh*.6:ok=True;break
        if not ok:continue
    z=np.asarray(im.crop((int(x),int(y0),int(x)+a,int(y0)+a)).resize((384,384),3),np.float32).transpose(2,0,1)[None]/255
    r=m.run(None,{m.get_inputs()[0].name:z});p=r[1].ravel();O.append(p/np.linalg.norm(p));K.append((f,h if isinstance(h,str) else h[0],y))
np.save(f'neg{w}.npy',np.stack(O).astype(np.float32));json.dump(K,open(f'neg{w}.json','w'));print('done',len(K))
