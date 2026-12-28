# How the models and names were made

Working scripts, kept so that others can follow what was done. They expect files in fixed places and are not a finished tool.

- **OSEA** (`osea.onnx`, GPL-3.0): the network of [sun-jiao/osea](https://github.com/sun-jiao/osea), trained on DongNiao DIB-10K. Changes: exported to ONNX, weights stored with 8 bits by `models/q.py`. Nothing was trained again.
- **BirdTrace** (`birdtrace.onnx`, CC BY-NC 4.0): [warden123/BirdTrace-FastViT-MA36-10K](https://huggingface.co/warden123/BirdTrace-FastViT-MA36-10K). Changes: `allowzero` taken out of the Reshape steps, weights stored with 8 bits by `models/q.py`.
- **BioCLIP 2.5** (`bioclip.bin` with two small ONNX files, MIT): the picture part, exported by `models/exp.py`, stored by `q.py`, `ext.py`; `dyn3.py` makes the version for the processor.
- `pack2.py` writes `birds.dat`: names (AviList 2026, Wikidata, Vietnamese names), countries and months (GBIF), example photos. `autovi.py` makes Vietnamese names with a star.
- `learn.py`, `score.py`: how the models are weighed against country and month. `real.py`, `neg.py`: the check "is there a bird?".
- `lang/`: translations with MADLAD-400 and names from Wikidata.
