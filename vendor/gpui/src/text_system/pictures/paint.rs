use crate::{App, Bounds, Corners, GlyphId, Pixels, Point, Window, point, size};
use util::ResultExt;

impl Window {
    /// Draws the picture of a picture glyph, centred on the line that starts at `origin`.
    pub fn paint_inline_picture(
        &mut self,
        glyph: GlyphId,
        origin: Point<Pixels>,
        line_height: Pixels,
        font_size: Pixels,
        cx: &mut App,
    ) {
        let rule = &cx.text_system().clone();
        let (Some(source), Some(key)) = (rule.pictures.source(), rule.pictures.key(glyph)) else {
            return;
        };
        let room = source.room(font_size);
        let Some(picture) = source.picture(&key, room.side, self, cx) else {
            return;
        };
        let corner = point(origin.x + room.gap, origin.y + (line_height - room.side) / 2.);
        let bounds = Bounds::new(corner, size(room.side, room.side));
        self.paint_image(bounds, Corners::default(), picture, 0, false)
            .log_err();
    }
}
