//! The film part: photos and videos become a film with music, titles and a travel map.
//! It is the source of the free program Memory Film Studio 2.1.0 (https://github.com/PureEye108/memory-film-studio, MIT, the same maker),
//! changed only where it has to live inside this window. The map and the list of places are used by the photo map too.
#![allow(clippy::all, dead_code)]
mod draw2d; mod engine; pub mod export; pub mod lang; pub mod map; pub mod media; pub mod music; mod packs; pub mod project; pub mod scene; pub mod ui; pub mod util; pub mod world;
pub use draw2d::fill;
