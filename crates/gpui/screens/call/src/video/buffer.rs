use std::{
    any::Any,
    sync::{Arc, Mutex, PoisonError},
};

use gpui::RenderImage;
use image::{Frame, RgbaImage};
use selixyyap_core::picture::{self, FrameBuffer};

struct Pixels {
    size: (u32, u32),
    bytes: Mutex<Vec<u8>>,
}

impl FrameBuffer for Pixels {
    fn size(&self) -> (u32, u32) {
        self.size
    }

    fn pixels_mut(&mut self) -> &mut [u8] {
        let (width, height) = self.size;
        let length = width as usize * height as usize * 4;
        let bytes = self.bytes.get_mut().unwrap_or_else(PoisonError::into_inner);
        if bytes.len() != length {
            *bytes = vec![0; length];
        }
        bytes
    }
}

pub(crate) fn install_buffers() {
    picture::set_frame_buffers(|width, height| {
        Box::new(Pixels {
            size: (width, height),
            bytes: Mutex::default(),
        })
    });
}

pub(crate) fn taken(buffer: &dyn FrameBuffer) -> Option<(u32, u32, Vec<u8>)> {
    let pixels = (buffer as &dyn Any).downcast_ref::<Pixels>()?;
    let mut bytes = pixels.bytes.lock().unwrap_or_else(PoisonError::into_inner);
    let (width, height) = pixels.size;
    Some((width, height, std::mem::take(&mut *bytes)))
}

pub(crate) fn rendered(width: u32, height: u32, mut rgba: Vec<u8>) -> Option<Arc<RenderImage>> {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(width, height, rgba)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(buffer)])))
}
