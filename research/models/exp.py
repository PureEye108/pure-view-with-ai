import torch,open_clip,json,sys,onnx,numpy as np,gc,time
from safetensors.torch import load_file
from open_clip.model import CLIPVisionCfg,_build_vision_tower
torch.set_grad_enabled(False)
which=sys.argv[1]
if which=='b2': cfg=dict(image_size=224,layers=24,width=1024,patch_size=14);dim=768;sd={k[7:]:v for k,v in load_file('bioclip2.safetensors').items() if k.startswith('visual.')};act=False;print(open('bioclip2.json').read())
else: cfg=dict(image_size=224,layers=32,width=1280,head_width=80,patch_size=14);dim=1024;sd=load_file('bioclip-2.5-vith14-visual-fp16.safetensors')
m=_build_vision_tower(dim,CLIPVisionCfg(**cfg),quick_gelu=False).eval()
m.load_state_dict({k:v.float() for k,v in sd.items()});del sd;gc.collect()
class W(torch.nn.Module):
    def __init__(s,m):super().__init__();s.m=m
    def forward(s,x):return torch.nn.functional.normalize(s.m(x),dim=-1)
x=torch.randn(1,3,224,224);t=time.time();y=W(m)(x);print('torch',time.time()-t,y.shape)
np.save(which+'_t.npy',np.concatenate([x.numpy().ravel(),y.numpy().ravel()]))
torch.onnx.export(W(m),(x,),which+'/fp32.onnx',input_names=['image'],output_names=['v'],opset_version=17,dynamo=False,dynamic_axes={'image':{0:'b'},'v':{0:'b'}})
