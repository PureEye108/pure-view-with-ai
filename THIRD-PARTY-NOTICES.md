# Other people's work in Pure View with Ai

The source code of Pure View with Ai is under the MIT licence. It was written new in Rust. No code was taken from FastStone Image Viewer (closed source), nor from Diffractor, nomacs, digiKam, ImageGlass or PicView; they were looked at for ideas on what a good viewer should do.

| Part | What for | Licence |
|---|---|---|
| [LibRaw](https://www.libraw.org) (in `vendor/LibRaw`, commit in `COMMIT.txt`, unchanged) | camera RAW files, also Nikon High Efficiency | LGPL 2.1 or CDDL 1.0 |
| [libjpeg-turbo](https://libjpeg-turbo.org) | JPEG | BSD and IJG |
| [heifer](https://crates.io/crates/heifer) | HEIC and AVIF | MIT or Apache-2.0 |
| [jxl-oxide](https://github.com/tirr-c/jxl-oxide) | JPEG XL | MIT or Apache-2.0 |
| [image](https://github.com/image-rs/image), [psd](https://crates.io/crates/psd), [resvg](https://github.com/linebender/resvg), [libwebp](https://chromium.googlesource.com/webm/libwebp) | other formats | MIT, Apache-2.0, BSD |
| [moxcms](https://crates.io/crates/moxcms) | colour profiles | BSD-3-Clause or Apache-2.0 |
| [egui](https://github.com/emilk/egui) | the window | MIT or Apache-2.0 |
| [SQLite](https://sqlite.org) | saved thumbnails | public domain |
| [rodio](https://github.com/RustAudio/rodio), [Symphonia](https://github.com/pdeljanov/Symphonia) and others | music in the slide show | MIT, Apache-2.0, MPL-2.0 |
| [YOLOX-s](https://github.com/Megvii-BaseDetection/YOLOX) by Megvii (`assets/subjects.onnx`, stored with 16 bits), trained on the COCO pictures | finding birds, animals and people | Apache-2.0 |
| [YuNet](https://huggingface.co/opencv/face_detection_yunet) (`assets/faces.onnx`, stored with 16 bits) | finding faces | MIT |
| [SFace](https://huggingface.co/opencv/face_recognition_sface) (`assets/people.onnx`, stored with 16 bits) | telling people apart | Apache-2.0 |
| [tract](https://github.com/sonos/tract) | runs that network | MIT or Apache-2.0 |
| [Phosphor Icons](https://phosphoricons.com) | icons | MIT |
| [Be Vietnam Pro](https://github.com/bettergui/BeVietnamPro) | font | SIL OFL 1.1 |

## Map and films (in both downloads)

| Part | What for | Licence |
|---|---|---|
| [Memory Film Studio](https://github.com/PureEye108/memory-film-studio) 2.1.0 (in `src/film`, `assets/film`) | films, map, list of places | MIT, same maker |
| [FFmpeg](https://ffmpeg.org) (`film/tools`, a separate program, unchanged "gpl" build of [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)) | reading and writing video | GPL v3, `licenses/FFmpeg-GPLv3.txt`; source: [FFmpeg](https://github.com/FFmpeg/FFmpeg). You may put another build in its place |
| Music (`film/music`) | films | CC0 |
| [Natural Earth](https://www.naturalearthdata.com), [world-atlas](https://github.com/topojson/world-atlas) | countries, lakes, rivers, provinces | public domain; ISC, Michael Bostock |
| [GeoNames](https://www.geonames.org) | names and positions of places (shortened, some Vietnamese names corrected and added) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| [Dancing Script](https://github.com/googlefonts/DancingScript), [Playfair Display](https://github.com/clauseggers/Playfair) | fonts in films | SIL OFL 1.1 |

## Bird models and data (only in the download with AI; separate files in `models/`, each with its own licence)

| File | What | Licence |
|---|---|---|
| `birdtrace.onnx` | [BirdTrace](https://huggingface.co/warden123/BirdTrace-FastViT-MA36-10K), turned into 8 bit | CC BY-NC 4.0: not for earning money |
| `osea.onnx` | [OSEA](https://github.com/sun-jiao/osea) by Sun Jiao, turned into 8 bit | GPL-3.0 (`licenses/GPL-3.0.txt`), changes and scripts: `research/README.md` |
| `bioclip.bin`, `bioclip-*.onnx`, `bioclip-names.bin` | [BioCLIP 2.5](https://huggingface.co/imageomics) by the Imageomics Institute, turned into 8 bit | MIT |
| `finder.onnx` | [YOLOX-s](https://github.com/Megvii-BaseDetection/YOLOX) by Megvii | Apache-2.0 |
| `birds.dat` | names: [AviList 2026](https://www.avilist.org) (CC BY 4.0), Wikidata (CC0), Vietnamese names (with a star: translated automatically); places and months: counts from [GBIF](https://www.gbif.org); example photos from [iNaturalist](https://www.inaturalist.org), CC0, CC BY and CC BY-SA, cut out and made smaller, with the photographer and licence under every photo in the program | as named; photos under CC BY-SA stay under CC BY-SA |
| `languages/*.txt` | translated with [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) | Apache-2.0 |
| `languages/*.names` | Wikidata (CC0) and iNaturalist | as named |

[ONNX Runtime](https://github.com/microsoft/onnxruntime) (MIT) and [DirectML](https://www.nuget.org/packages/Microsoft.AI.DirectML) (Microsoft licence, may be shipped with programs) run the models. The program can download [Ollama](https://ollama.com) (MIT) from its page on GitHub and a model (Qwen 3.5 by Alibaba or Gemma 4 by Google, both Apache-2.0) from ollama.com when the user asks for it. They are put into the folder `ai` next to the program.

RAW files: [LibRaw](https://www.libraw.org) (LGPL-2.1 or CDDL-1.0), [rawler](https://github.com/dnglab/dnglab) (LGPL-2.1) and the VC-5 decoder of [GoPro GPR](https://github.com/gopro/gpr) (Apache-2.0 or MIT, in `vendor/gpr`).

The news come from [Chim Về](https://chim-ve.pureeye.workers.dev/) and from the feeds of Google News, which may only be read for personal, non-commercial use. The program shows titles and links, nothing is stored on a server.

The complete list with exact versions is in `Cargo.lock`. You can rebuild the app with another version of LibRaw: replace `vendor/LibRaw` and run `cargo build --release`.

Birds in the pictures on GitHub: danielarah, don54, james_birdtourasia, svetlanarussia and terolinjama on iNaturalist (CC0).

**The separate file `animal-names.ppv`** is not a part of the program either. The network and the numbers of the species are [BioCLIP 2](https://huggingface.co/imageomics/bioclip-2) by the Imageomics Institute (MIT), the picture part as an 8-bit ONNX file by Tom Harteveld; the numbers of most species come from [TreeOfLife-200M](https://huggingface.co/datasets/imageomics/TreeOfLife-200M). How often a species is seen in a country and the English names come from [iNaturalist](https://www.inaturalist.org), Vietnamese names from [Wikidata](https://www.wikidata.org) (CC0). The folder `make/animals` of [Pure Photo Viewer](https://github.com/PureEye108/pure-photo-viewer) shows how the file is made.
