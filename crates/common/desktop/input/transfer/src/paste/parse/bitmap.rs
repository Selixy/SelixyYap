#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "only Windows' clipboard holds bitmaps")
)]
pub(in crate::paste) fn bitmap(dib: &[u8]) -> Option<image::RgbaImage> {
    const BI_RGB: u32 = 0;
    let u32_at = |at: usize| Some(u32::from_le_bytes(dib.get(at..at + 4)?.try_into().ok()?));
    let header = u32_at(0)? as usize;
    let bits = u16::from_le_bytes(dib.get(14..16)?.try_into().ok()?);
    let mut pixels = if header >= 40 && bits == 32 && u32_at(16)? == BI_RGB {
        let width = u32_at(4)? as i32;
        let height = u32_at(8)? as i32;
        let colours = u32_at(32)? as usize;
        let columns = u32::try_from(width).ok().filter(|&width| width > 0)?;
        let rows = height.unsigned_abs();
        let stride = columns as usize * 4;
        let start = header.checked_add(colours.checked_mul(4)?)?;
        let end = start.checked_add(stride.checked_mul(rows as usize)?)?;
        let data = dib.get(start..end)?;
        let mut pixels = image::RgbaImage::new(columns, rows);
        let rows_out = pixels.chunks_exact_mut(stride);
        let rows_in: Box<dyn Iterator<Item = &[u8]>> = if height > 0 {
            Box::new(data.chunks_exact(stride).rev())
        } else {
            Box::new(data.chunks_exact(stride))
        };
        for (out, row) in rows_out.zip(rows_in) {
            for (out, pixel) in out.chunks_exact_mut(4).zip(row.chunks_exact(4)) {
                out.copy_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
            }
        }
        pixels
    } else {
        let decoder =
            image::codecs::bmp::BmpDecoder::new_without_file_header(std::io::Cursor::new(dib))
                .ok()?;
        image::DynamicImage::from_decoder(decoder)
            .ok()?
            .into_rgba8()
    };
    if pixels.pixels().all(|pixel| pixel[3] == 0) {
        pixels.pixels_mut().for_each(|pixel| pixel[3] = u8::MAX);
    }
    Some(pixels)
}
