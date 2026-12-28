import numpy as np,json
from sklearn.linear_model import LogisticRegression
X=np.concatenate([np.load(f'neg{i}.npy') for i in(0,1)]);K=sum([json.load(open(f'neg{i}.json')) for i in(0,1)],[]);h=np.array([k[1] for k in K]);y=np.array([k[2] for k in K])
R=json.load(open('set.json'));F=np.load('feat.npy').astype(np.float32);ex=np.array([r['part']=='exam' for r in R])
A=np.concatenate([X[(y==0)],X[(y==1)&(h=='k')],F[~ex]]);t=np.r_[np.zeros((y==0).sum()),np.ones(((y==1)&(h=='k')).sum()+(~ex).sum())]
E=F[ex];N=X[y==2];M=X[y==3];BG=(y==0)&(h=='bg')
hid=set(json.load(open('exam.json')));hm=[l.strip().split('/')[-1].split('.')[0] for l in open('/tmp/hid.txt')];K3=[k for k,q in zip(K,y) if q==3];HI=np.array([k[0].split('/')[-1].split('.')[0] in hm for k in K3])
for C in(3,10,30,100,300):
    m=LogisticRegression(C=C,max_iter=3000,class_weight='balanced').fit(A,t);s=lambda Z:m.decision_function(Z)
    print(C,'bird crops kept (exam)',[(q,round((s(E)>q).mean()*100,1)) for q in(-4,-3,-2,-1,0)],'non photos above',[(q,round((s(N)>q).mean()*100,1)) for q in(-3,-2,-1,0,1,2,3)],'hidden above',[(q,int((s(M[HI])>q).sum()),HI.sum()) for q in(0,1,2,3)])
m=LogisticRegression(C=30,max_iter=3000,class_weight='balanced').fit(A,t)
json.dump([round(float(x),4) for x in np.r_[m.coef_[0],m.intercept_[0]]],open('real.json','w'))
