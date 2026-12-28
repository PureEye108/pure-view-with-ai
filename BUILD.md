# Build

Rust, CMake, NASM and a C++ compiler. The program is built on Linux for Windows; that is the only build that was tested on real Windows.

    sudo apt install g++-mingw-w64-x86-64-posix nasm cmake
    rustup target add x86_64-pc-windows-gnu
    cargo build --release --target x86_64-pc-windows-gnu

**Use plain `cargo build`, never `cargo zigbuild`**: Zig compiles the JPEG library with native thread memory and the program then crashes on real Windows at the first JPEG.

The program needs these beside it; the easiest way is to take them from the zip of the [last release](https://github.com/PureEye108/pure-view-with-ai/releases/latest):

- `models/` with birdtrace.onnx, osea.onnx, finder.onnx, birds.dat, bioclip-*.onnx, bioclip-names.bin
- `onnxruntime.dll` 1.24.4 (DirectML) and `DirectML.dll` 1.15.4
- `languages/`
- `film/` with `tools/ffmpeg.exe`, `music/` and `packs/provinces.jmg` (also in the download of [Memory Film Studio](https://github.com/PureEye108/memory-film-studio))

Without `models/` the program is the simple edition.

Tests: `PVAI_MODELS=<folder models> cargo test`. Names on the command line: `--birds VN --level 1 FILES`. Places: `--places FILES`. A film: `--film FOLDER --out film.mp4`. Own data folder: `PVAI_DATA`.

| Place | What |
|---|---|
| `src/brain.rs`, `src/know.rs` | models, names, countries and months |
| `src/ui/names.rs`, `src/ui/groups.rs` | checking names, bird list, folders by bird |
| `src/place.rs`, `src/ui/places.rs`, `src/ui/map.rs` | places, city folders, photo map |
| `src/film/`, `assets/film/` | films, from Memory Film Studio |
| `src/ai.rs`, `src/ui/chat.rs`, `assets/help.txt` | AI helper |
| `src/report.rs`, `server/` | corrections and errors that users agreed to send; the server (Cloudflare Worker and D1) |
| `research/` | how the models and names were made, see its README |
| `make/pages.py` | the web pages in `docs/` |
