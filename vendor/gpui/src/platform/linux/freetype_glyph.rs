// Glyph masks rasterized by FreeType with the settings Chromium and Skia use on Linux:
// light hinting, no embedded bitmaps, grayscale, horizontal subpixel offset.
// One FreeType face per font, kept for the life of the text system.
use crate::{Bounds, DevicePixels, RenderGlyphParams, SUBPIXEL_VARIANTS_X, point, size};
use collections::HashMap;
use cosmic_text::{Font, fontdb};
use freetype_sys::*;
use std::sync::Arc;

pub(crate) struct FreeTypeGlyphs {
    library: FT_Library,
    faces: HashMap<fontdb::ID, (FT_Face, Arc<Font>)>,
}

unsafe impl Send for FreeTypeGlyphs {}
unsafe impl Sync for FreeTypeGlyphs {}

impl FreeTypeGlyphs {
    pub(crate) fn new() -> Option<Self> {
        let mut library = std::ptr::null_mut();
        let error = unsafe { FT_Init_FreeType(&mut library) };
        (error == 0).then(|| Self {
            library,
            faces: HashMap::default(),
        })
    }

    fn load_outline(
        &mut self,
        font: &Arc<Font>,
        face_index: u32,
        params: &RenderGlyphParams,
    ) -> Option<(*mut FT_Outline, FT_BBox)> {
        let face = match self.faces.get(&font.id()) {
            Some((face, _)) => *face,
            None => {
                let data = font.data();
                let mut face = std::ptr::null_mut();
                let error = unsafe {
                    FT_New_Memory_Face(
                        self.library,
                        data.as_ptr(),
                        data.len() as FT_Long,
                        face_index as FT_Long,
                        &mut face,
                    )
                };
                if error != 0 {
                    return None;
                }
                self.faces.insert(font.id(), (face, font.clone()));
                face
            }
        };
        let pixel_size = params.font_size.0 * params.scale_factor;
        let char_size = (pixel_size * 64.).round() as FT_F26Dot6;
        let flags = FT_LOAD_TARGET_LIGHT | FT_LOAD_NO_BITMAP;
        unsafe {
            if FT_Set_Char_Size(face, 0, char_size, 72, 72) != 0
                || FT_Load_Glyph(face, params.glyph_id.0, flags) != 0
            {
                return None;
            }
            let slot = (*face).glyph;
            if (*slot).format != FT_GLYPH_FORMAT_OUTLINE {
                return None;
            }
            let outline = &mut (*slot).outline as *mut FT_Outline;
            let shift = params.subpixel_variant.x as FT_Pos * 64 / SUBPIXEL_VARIANTS_X as FT_Pos;
            FT_Outline_Translate(outline, shift, 0);
            let mut bbox = std::mem::zeroed::<FT_BBox>();
            FT_Outline_Get_CBox(outline, &mut bbox);
            bbox.xMin &= !63;
            bbox.yMin &= !63;
            bbox.xMax = (bbox.xMax + 63) & !63;
            bbox.yMax = (bbox.yMax + 63) & !63;
            Some((outline, bbox))
        }
    }

    pub(crate) fn raster_bounds(
        &mut self,
        font: &Arc<Font>,
        face_index: u32,
        params: &RenderGlyphParams,
    ) -> Option<Bounds<DevicePixels>> {
        let (_, bbox) = self.load_outline(font, face_index, params)?;
        Some(Bounds {
            origin: point(
                DevicePixels((bbox.xMin >> 6) as i32),
                DevicePixels((-bbox.yMax >> 6) as i32),
            ),
            size: size(
                DevicePixels(((bbox.xMax - bbox.xMin) >> 6) as i32),
                DevicePixels(((bbox.yMax - bbox.yMin) >> 6) as i32),
            ),
        })
    }

    pub(crate) fn rasterize(
        &mut self,
        font: &Arc<Font>,
        face_index: u32,
        params: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> Option<Vec<u8>> {
        let (outline, bbox) = self.load_outline(font, face_index, params)?;
        let width = bounds.size.width.0.max(0) as usize;
        let rows = bounds.size.height.0.max(0) as usize;
        let mut buffer = vec![0u8; width * rows];
        unsafe {
            FT_Outline_Translate(outline, -bbox.xMin, -bbox.yMin);
            let mut bitmap = std::mem::zeroed::<FT_Bitmap>();
            bitmap.rows = rows as _;
            bitmap.width = width as _;
            bitmap.pitch = width as _;
            bitmap.buffer = buffer.as_mut_ptr();
            bitmap.num_grays = 256;
            bitmap.pixel_mode = FT_PIXEL_MODE_GRAY as _;
            (FT_Outline_Get_Bitmap(self.library, outline, &bitmap) == 0).then_some(buffer)
        }
    }
}

impl Drop for FreeTypeGlyphs {
    fn drop(&mut self) {
        unsafe {
            for (face, _) in self.faces.values() {
                FT_Done_Face(*face);
            }
            FT_Done_FreeType(self.library);
        }
    }
}
