#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cosmetics {
    pub effects: bool,
    pub decorations: bool,
    pub moving: bool,
    pub name_styles: bool,
    pub server_tags: bool,
    pub frames: bool,
}

impl Default for Cosmetics {
    fn default() -> Self {
        Self {
            effects: true,
            decorations: true,
            moving: true,
            name_styles: true,
            server_tags: true,
            frames: true,
        }
    }
}

impl Cosmetics {
    pub fn decoration(self, url: Option<&str>) -> Option<&str> {
        url.filter(|_| self.decorations)
    }

    pub fn tag<T>(self, tag: Option<&T>) -> Option<&T> {
        tag.filter(|_| self.server_tags)
    }

    pub fn style<T>(self, style: Option<T>) -> Option<T> {
        style.filter(|_| self.name_styles)
    }

    pub fn frame<T>(self, frame: Option<T>) -> Option<T> {
        frame.filter(|_| self.frames)
    }

    pub fn effect<T>(self, effect: Option<T>) -> Option<T> {
        effect.filter(|_| self.effects)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_leaves_out_each_cosmetic() {
        let off = Cosmetics {
            effects: false,
            decorations: false,
            moving: false,
            name_styles: false,
            server_tags: false,
            frames: false,
        };
        assert_eq!(off.decoration(Some("https://cdn/static")), None);
        assert_eq!(off.tag(Some(&"TAG")), None);
        assert_eq!(off.style(Some(1)), None);
        assert_eq!(off.effect(Some("sku")), None);
        assert_eq!(off.frame(Some("sku")), None);
    }

    #[test]
    fn on_shows_each_as_discord_gives_it() {
        let on = Cosmetics {
            effects: true,
            decorations: true,
            moving: true,
            name_styles: true,
            server_tags: true,
            frames: true,
        };
        assert_eq!(on.decoration(Some("url")), Some("url"));
        assert_eq!(on.tag(Some(&"TAG")), Some(&"TAG"));
        assert_eq!(on.style(Some(1)), Some(1));
        assert_eq!(on.effect(Some("sku")), Some("sku"));
        assert_eq!(Cosmetics::default(), on);
    }
}
