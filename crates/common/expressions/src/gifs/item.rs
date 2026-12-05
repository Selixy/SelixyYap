pub enum GifItem {
    Gif {
        url: String,
        src: String,
        favorite: bool,
    },
    Favorites(String),
    Trending(String),
    Term {
        name: String,
        src: String,
    },
    Placeholder,
    Suggestions,
}

impl GifItem {
    pub fn src(&self) -> &str {
        match self {
            Self::Gif { src, .. } | Self::Favorites(src) | Self::Trending(src) => src,
            Self::Term { src, .. } => src,
            Self::Placeholder | Self::Suggestions => "",
        }
    }
}
