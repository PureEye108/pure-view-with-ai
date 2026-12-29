<p align="center"><img src="docs/img/icon.png" width="130" alt=""></p>
<h1 align="center">Pure View with Ai</h1>
<p align="center">A free photo viewer that names the birds in your photos, shows them on a map and makes films. On your own computer, with AI or without.<br><a href="https://github.com/PureEye108/pure-view-with-ai/releases/latest"><b>Download for Windows</b></a> · <a href="https://pureeye108.github.io/pure-view-with-ai/">Web page</a> · <a href="README.vi.md">Tiếng Việt</a></p>

![A photo of a White-throated Kingfisher with its name](docs/img/en-browse.jpg)

## What it does

- **Names of birds by itself**: 11,172 kinds. It says *sure*, *probably*, *only the type* or *I do not know*, and uses the country and month of the photo.
- **Bird name** button in the main menu (N): the most likely names, one click to correct.
- **Check the names** (Q): the doubtful photos one after the other, with example photos for birds of Vietnam.
- **Folders by bird**, a **bird list** with dates and places, search by bird name.
- **News** in the language of the program: birds in Vietnam, birds around the world, and international news.
- **AI helper**, opened and closed with the button at the right edge (F8): how to use the program, questions about birds, the weather, or anything else. It knows the calendar of 764 birds of Vietnam and the bird news from [Chim Về](https://chim-ve.pureeye.workers.dev/) and gives the links. The program shows AI models and says for each one if it is quick, slow or too large for your computer; room for opening RAW photos is kept free. One click puts the free AI ([Ollama](https://ollama.com) and the model) into the folder of the program. Nothing is installed in Windows. Your own key for Gemini, ChatGPT or Claude works too.
- **Photo map** (M) inside the program, without the internet: photos with GPS or with a city. Hoàng Sa and Trường Sa are always on it.
- **City folders**: drag photos onto a city. Nothing is copied; the place is written into a small `.xmp` file beside the photo. Similar photos of the same moment get it too, and one click takes it back.
- **Which city?** (P) A suggestion from the folder name and from photos of the same time. The AI on your computer can look at the picture; it is saved only when you click it.
- **Films**: [Memory Film Studio](https://github.com/PureEye108/memory-film-studio) is built in, with ten styles, free music and a travel map.
- A complete viewer: stars, sharpness check, compare, RAW files of all camera makers (tried with 220 samples from about 190 cameras), edit, convert, import from camera. It is made from [Pure Photo Viewer](https://github.com/PureEye108/pure-photo-viewer).
- 36 languages: English and Vietnamese by hand, the others translated by a computer.

![Checking a name](docs/img/en-check.webp)

![Photos on the map](docs/img/en-map.webp)

## With AI, or simple and offline

There are two downloads. The large one has everything. The *simple* one has no AI and no bird names and never goes to the internet; viewer, map, city folders and films are the same. In the large one you choose at the first start and can change it in the settings.

## Install

Windows 10 or 11, 64 bit, 8 GB of memory. Unpack the zip, then open *Pure View with Ai*. The program is not signed, so Windows may show a blue warning: *More info*, then *Run anyway*. There is no Mac or Linux download yet.

The program asks for a size. *Light* and *medium* are in the zip. *Heavy* gets one more file (636 MB) inside the program and is best with a graphics card.

## How good is it?

521 public photos from Vietnam that were not used to build it: the light size had the right name first for 88 of 100 birds, and one of the first three names was right for 92 of 100. Of the names marked *sure*, 7 of 361 were wrong. Small and distant birds are much harder. No program is always right: check rare birds.

## Privacy

Birds are named on your computer. Photo files are never changed. Only if you say yes, the program sends the small cut-out of a bird, the wrong and the right name, the country and the month when you correct a name, and the error text when something fails. Never whole photos, file names or GPS. Everything can be deleted with one click. [What is sent, and what is not](https://birdnames.pureeye.art/privacy). The server is in the folder [server](server).

## Build it yourself

See [BUILD.md](BUILD.md).

## Licence

The source code is under the [MIT licence](LICENSE). The bird models have their own: BirdTrace is CC BY-NC 4.0, so **the program together with its bird models may not be used to earn money** (the simple download does not contain them); OSEA is GPL-3.0. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

Birds in the pictures: danielarah, don54, james_birdtourasia, svetlanarussia and terolinjama on iNaturalist (CC0).
