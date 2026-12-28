import onnx,sys,subprocess,os
for w in ['b2','b25']:
    os.path.exists(f'pack/{w}.bin') and os.remove(f'pack/{w}.bin')
    g=onnx.load(f'{w}-w8.onnx');onnx.save(g,f'pack/{w}-gpu.onnx',save_as_external_data=True,all_tensors_to_one_file=True,location=f'{w}.bin',size_threshold=1024);del g
