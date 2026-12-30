//! ethang.dev as a fully static site, rendered by Rust.
//!
//! Every module here exists to turn `content/` into `dist/`: HTML, CSS, and
//! assets, plus the one inline script a page opts into. Nothing is fetched from
//! another origin and nothing runs on a server.

pub mod content;
pub mod css;
pub mod diagrams;
pub mod highlight;
pub mod html;
pub mod images;
pub mod links;
pub mod llms;
pub mod markdown;
pub mod math;
pub mod pages;
pub mod probe;
pub mod rss;
