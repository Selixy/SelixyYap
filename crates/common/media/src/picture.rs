use std::{
    any::Any,
    ffi::{c_int, c_uchar},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

#[repr(C)]
pub struct RawPicture {
    pub width: c_int,
    pub height: c_int,
    pub y: *const c_uchar,
    pub u: *const c_uchar,
    pub v: *const c_uchar,
    pub y_stride: c_int,
    pub u_stride: c_int,
    pub v_stride: c_int,
}

unsafe extern "C" {
    fn selixyyap_i420_to_rgba(
        picture: *const RawPicture,
        scratch: *mut c_uchar,
        rgba: *mut c_uchar,
        stride: c_int,
        width: c_int,
        height: c_int,
    );
}

#[derive(Clone, Copy)]
pub struct I420<'a> {
    pub width: u32,
    pub height: u32,
    pub y: &'a [u8],
    pub u: &'a [u8],
    pub v: &'a [u8],
    pub strides: [u32; 3],
}

impl<'a> I420<'a> {
    #[cfg(any(target_os = "linux", windows))]
    pub unsafe fn from_raw(raw: &RawPicture) -> Option<Self> {
        if raw.width <= 0
            || raw.height <= 0
            || raw.y_stride <= 0
            || raw.u_stride <= 0
            || raw.v_stride <= 0
        {
            return None;
        }
        let (width, height) = (raw.width as u32, raw.height as u32);
        let chroma = height.div_ceil(2) as usize;
        let plane = |data: *const c_uchar, stride: c_int, rows: usize| unsafe {
            std::slice::from_raw_parts(data, stride as usize * rows)
        };
        Some(Self {
            width,
            height,
            y: plane(raw.y, raw.y_stride, height as usize),
            u: plane(raw.u, raw.u_stride, chroma),
            v: plane(raw.v, raw.v_stride, chroma),
            strides: [
                raw.y_stride as u32,
                raw.u_stride as u32,
                raw.v_stride as u32,
            ],
        })
    }

    pub fn raw(&self) -> RawPicture {
        RawPicture {
            width: self.width as c_int,
            height: self.height as c_int,
            y: self.y.as_ptr(),
            u: self.u.as_ptr(),
            v: self.v.as_ptr(),
            y_stride: self.strides[0] as c_int,
            u_stride: self.strides[1] as c_int,
            v_stride: self.strides[2] as c_int,
        }
    }

    pub fn to_rgba(&self, scratch: &mut Vec<u8>, rgba: &mut [u8], width: u32, height: u32) {
        assert!(rgba.len() >= width as usize * height as usize * 4);
        let (w, h) = (self.width as usize, self.height as usize);
        let rows = [h, h.div_ceil(2), h.div_ceil(2)];
        let widths = [w, w.div_ceil(2), w.div_ceil(2)];
        for (index, plane) in [self.y, self.u, self.v].into_iter().enumerate() {
            let stride = self.strides[index] as usize;
            assert!(stride >= widths[index] && plane.len() >= stride * rows[index]);
        }
        if (width, height) != (self.width, self.height) {
            let chroma = width.div_ceil(2) as usize * height.div_ceil(2) as usize;
            scratch.resize(width as usize * height as usize + 2 * chroma, 0);
        }
        let raw = self.raw();
        unsafe {
            selixyyap_i420_to_rgba(
                &raw,
                scratch.as_mut_ptr(),
                rgba.as_mut_ptr(),
                (width * 4) as c_int,
                width as c_int,
                height as c_int,
            );
        }
    }
}

pub fn fit(width: u32, height: u32, (max_width, max_height): (u32, u32)) -> (u32, u32) {
    let scale = f64::min(
        1.0,
        f64::min(
            f64::from(max_width) / f64::from(width.max(1)),
            f64::from(max_height) / f64::from(height.max(1)),
        ),
    );
    let even = |value: f64| ((value as u32) & !1).max(2);
    (
        even(f64::from(width) * scale),
        even(f64::from(height) * scale),
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turn {
    pub turns: u8,
    pub flip: bool,
}

impl Turn {
    pub fn upright(self, width: u32, height: u32) -> (u32, u32) {
        if self.turns % 2 == 1 {
            (height, width)
        } else {
            (width, height)
        }
    }
}

fn turn_quarter(pixels: &[u8], width: u32, height: u32, turns: u8, upright: &mut [u8]) {
    let (width, height) = (width as usize, height as usize);
    let from = pixels.as_chunks::<4>().0;
    let to = &mut upright.as_chunks_mut::<4>().0[..width * height];
    for (y, row) in to.chunks_exact_mut(height).enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            let (column, line) = if turns == 1 {
                (y, height - 1 - x)
            } else {
                (width - 1 - y, x)
            };
            *pixel = from[line * width + column];
        }
    }
}

pub trait FrameBuffer: Any + Send {
    fn size(&self) -> (u32, u32);
    fn pixels_mut(&mut self) -> &mut [u8];
}

struct Plain {
    size: (u32, u32),
    pixels: Vec<u8>,
}

impl FrameBuffer for Plain {
    fn size(&self) -> (u32, u32) {
        self.size
    }

    fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }
}

pub type MakeFrame = fn(u32, u32) -> Box<dyn FrameBuffer>;

static MAKE_FRAME: OnceLock<MakeFrame> = OnceLock::new();

pub fn set_frame_buffers(make: MakeFrame) {
    let _ = MAKE_FRAME.set(make);
}

static FRAME_WAKE: OnceLock<fn()> = OnceLock::new();

pub fn set_frame_wake(wake: fn()) {
    let _ = FRAME_WAKE.set(wake);
}

#[cfg_attr(
    not(feature = "discord"),
    allow(dead_code, reason = "only Discord uses it")
)]
pub fn wakes_for_frames() -> bool {
    FRAME_WAKE.get().is_some()
}

pub fn frame_made() {
    if let Some(wake) = FRAME_WAKE.get() {
        wake();
    }
}

fn make_frame(width: u32, height: u32) -> Box<dyn FrameBuffer> {
    match MAKE_FRAME.get() {
        Some(make) => make(width, height),
        None => Box::new(Plain {
            size: (width, height),
            pixels: vec![0; width as usize * height as usize * 4],
        }),
    }
}

const BUFFERS: usize = 4;

#[derive(Clone, Default)]
pub struct Feed(Arc<Shared>);

#[derive(Default)]
struct Shared {
    shown_at: AtomicU64,
    large: AtomicBool,
    buffers: Mutex<Buffers>,
    shown: Option<Arc<tokio::sync::Notify>>,
}

#[derive(Default)]
struct Buffers {
    fresh: Option<Box<dyn FrameBuffer>>,
    shown: Option<Box<dyn FrameBuffer>>,
    retired: Option<Box<dyn FrameBuffer>>,
    spare: Vec<Box<dyn FrameBuffer>>,
    made: usize,
}

impl Buffers {
    fn give_back(&mut self, buffer: Box<dyn FrameBuffer>) {
        self.spare.push(buffer);
    }
}

impl std::fmt::Debug for Feed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Feed")
            .field("shown_at", &self.shown_at())
            .finish_non_exhaustive()
    }
}

impl PartialEq for Feed {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Feed {}

impl Feed {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn watched(shown: Arc<tokio::sync::Notify>) -> Self {
        Self(Arc::new(Shared {
            shown: Some(shown),
            ..Shared::default()
        }))
    }

    pub fn show_at(&self, size: Option<(u32, u32)>) {
        let word = size.map_or(0, |(width, height)| {
            u64::from(width) << 32 | u64::from(height)
        });
        if self.0.shown_at.swap(word, Ordering::Relaxed) != word {
            if size.is_none() {
                self.release();
            }
            if let Some(shown) = &self.0.shown {
                shown.notify_one();
            }
        }
    }

    pub fn show_large(&self, large: bool) {
        if self.0.large.swap(large, Ordering::Relaxed) != large
            && let Some(shown) = &self.0.shown
        {
            shown.notify_one();
        }
    }

    pub fn shown_large(&self) -> bool {
        self.0.large.load(Ordering::Relaxed)
    }

    pub fn shown_at(&self) -> Option<(u32, u32)> {
        let word = self.0.shown_at.load(Ordering::Relaxed);
        (word != 0).then_some(((word >> 32) as u32, word as u32))
    }

    pub fn size_for(&self, width: u32, height: u32) -> Option<(u32, u32)> {
        self.shown_at().map(|bounds| fit(width, height, bounds))
    }

    pub fn write(&self, width: u32, height: u32, fill: impl FnOnce(&mut [u8])) {
        let reuse = {
            let mut buffers = self.lock();
            let reused = buffers.fresh.take().or_else(|| buffers.spare.pop());
            match reused {
                Some(buffer) if buffer.size() == (width, height) => Some(buffer),
                Some(_) => None,
                None if buffers.made >= BUFFERS => {
                    return;
                }
                None => {
                    buffers.made += 1;
                    None
                }
            }
        };
        let mut buffer = reuse.unwrap_or_else(|| make_frame(width, height));
        fill(buffer.pixels_mut());
        {
            let mut buffers = self.lock();
            buffers.made = buffers.made.max(1);
            if let Some(older) = buffers.fresh.replace(buffer) {
                buffers.give_back(older);
            }
        }
        frame_made();
    }

    pub fn sink(&self) -> impl FnMut(&I420<'_>) + Send + 'static {
        let mut sink = self.turning_sink(false);
        move |picture| sink(picture, Turn::default())
    }

    pub fn mirrored_sink(&self) -> impl FnMut(&I420<'_>) + Send + 'static {
        let mut sink = self.turning_sink(true);
        move |picture| sink(picture, Turn::default())
    }

    pub fn turning_sink(&self, mirror: bool) -> impl FnMut(&I420<'_>, Turn) + Send + 'static {
        let feed = self.clone();
        let (mut scratch, mut turned) = (vec![], vec![]);
        move |picture, turn| {
            let quarter = turn.turns % 2 == 1;
            let (upright_width, upright_height) = turn.upright(picture.width, picture.height);
            let Some((width, height)) = feed.size_for(upright_width, upright_height) else {
                return;
            };
            if !quarter {
                turned = vec![];
            }
            feed.write(width, height, |rgba| {
                let rgba = &mut rgba[..width as usize * height as usize * 4];
                if quarter {
                    turned.resize(rgba.len(), 0);
                    picture.to_rgba(&mut scratch, &mut turned, height, width);
                    turn_quarter(&turned, height, width, turn.turns, rgba);
                } else {
                    picture.to_rgba(&mut scratch, rgba, width, height);
                    if turn.turns == 2 {
                        rgba.as_chunks_mut::<4>().0.reverse();
                    }
                }
                if mirror != turn.flip {
                    for row in rgba.chunks_exact_mut(width as usize * 4) {
                        row.as_chunks_mut::<4>().0.reverse();
                    }
                }
            });
        }
    }

    pub fn take<T>(&self, show: impl FnOnce(&dyn FrameBuffer) -> T) -> Option<T> {
        let mut buffers = self.lock();
        let fresh = buffers.fresh.take()?;
        let shown = show(fresh.as_ref());
        let retired = buffers.shown.replace(fresh);
        if let Some(gone) = std::mem::replace(&mut buffers.retired, retired) {
            buffers.give_back(gone);
        }
        Some(shown)
    }

    pub fn release(&self) {
        *self.lock() = Buffers::default();
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Buffers> {
        self.0
            .buffers
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(buffer: &dyn FrameBuffer) -> u8 {
        (buffer as &dyn Any)
            .downcast_ref::<Plain>()
            .map_or(0, |plain| plain.pixels[0])
    }

    #[test]
    fn the_newest_frame_shows_and_buffers_come_round_again() {
        let feed = Feed::new();
        assert_eq!(feed.size_for(1280, 720), None, "not on screen");
        feed.show_at(Some((320, 240)));
        assert_eq!(feed.size_for(1280, 720), Some((320, 180)));
        assert!(feed.take(first).is_none());
        feed.write(2, 2, |pixels| pixels.fill(1));
        feed.write(2, 2, |pixels| pixels.fill(2));
        assert_eq!(feed.take(first), Some(2), "only the newest");
        assert!(feed.take(first).is_none(), "taken once");
        for value in 3..20 {
            feed.write(2, 2, |pixels| pixels.fill(value));
            assert_eq!(feed.take(first), Some(value));
        }
        assert!(feed.lock().made <= BUFFERS, "{} buffers", feed.lock().made);
        feed.show_at(None);
        assert_eq!(feed.lock().made, 0);
        assert!(feed.lock().shown.is_none());
    }

    #[test]
    fn a_watched_feed_says_when_its_size_changes() {
        let shown = Arc::new(tokio::sync::Notify::new());
        let feed = Feed::watched(shown.clone());
        let told = || futures_util::FutureExt::now_or_never(shown.notified()).is_some();
        feed.show_at(None);
        assert!(!told(), "nothing changed");
        feed.show_at(Some((320, 180)));
        assert!(told());
        feed.show_at(Some((320, 180)));
        assert!(!told(), "the same size");
        feed.show_at(None);
        assert!(told(), "scrolled away");
        feed.show_large(true);
        assert!(told(), "in focus");
        feed.show_large(true);
        assert!(!told(), "still in focus");
    }

    #[test]
    fn each_frame_made_wakes_the_ui() {
        use std::sync::atomic::AtomicUsize;
        static WAKES: AtomicUsize = AtomicUsize::new(0);
        set_frame_wake(|| {
            WAKES.fetch_add(1, Ordering::Relaxed);
        });
        let feed = Feed::new();
        let before = WAKES.load(Ordering::Relaxed);
        feed.write(2, 2, |pixels| pixels.fill(1));
        assert!(WAKES.load(Ordering::Relaxed) > before);
        assert!(feed.take(|_| ()).is_some(), "the frame is there to take");
    }

    #[test]
    fn a_new_size_replaces_the_buffers() {
        let feed = Feed::new();
        feed.write(2, 2, |pixels| pixels.fill(1));
        feed.write(4, 2, |pixels| {
            assert_eq!(pixels.len(), 32);
            pixels.fill(5);
        });
        assert_eq!(feed.take(|buffer| buffer.size()), Some((4, 2)));
    }

    #[test]
    fn converts_and_scales_to_rgba() {
        let (y, u, v) = ([126u8; 8], [128u8; 2], [128u8; 2]);
        let picture = I420 {
            width: 4,
            height: 2,
            y: &y,
            u: &u,
            v: &v,
            strides: [4, 2, 2],
        };
        let (mut scratch, mut rgba) = (vec![], vec![0; 16]);
        picture.to_rgba(&mut scratch, &mut rgba, 2, 2);
        assert!(
            rgba.chunks(4)
                .all(|pixel| pixel[0].abs_diff(128) < 4 && pixel[3] == 255),
            "{rgba:?}"
        );
        assert_eq!(fit(1920, 1080, (640, 640)), (640, 360));
    }

    #[test]
    fn turns_pictures_upright() {
        let pixels: Vec<u8> = (0..6u8).flat_map(|n| [n, 0, 0, 255]).collect();
        let turned = |turns| {
            let mut upright = vec![0; 24];
            turn_quarter(&pixels, 3, 2, turns, &mut upright);
            upright.chunks(4).map(|pixel| pixel[0]).collect::<Vec<_>>()
        };
        assert_eq!(turned(1), [3, 0, 4, 1, 5, 2]);
        assert_eq!(turned(3), [2, 5, 1, 4, 0, 3]);
        assert_eq!(
            Turn {
                turns: 1,
                flip: false
            }
            .upright(1280, 720),
            (720, 1280)
        );
        assert_eq!(
            Turn {
                turns: 2,
                flip: true
            }
            .upright(1280, 720),
            (1280, 720)
        );
    }

    #[test]
    fn a_turning_sink_shows_pictures_upright() {
        let y = [16, 16, 235, 235, 16, 16, 235, 235];
        let (u, v) = ([128u8; 2], [128u8; 2]);
        let picture = I420 {
            width: 4,
            height: 2,
            y: &y,
            u: &u,
            v: &v,
            strides: [4, 2, 2],
        };
        let shown = |turn: Turn| {
            let feed = Feed::new();
            feed.show_at(Some((40, 40)));
            feed.turning_sink(false)(&picture, turn);
            feed.take(|buffer| {
                let plain = (buffer as &dyn Any).downcast_ref::<Plain>().unwrap();
                let (width, _) = plain.size;
                let light = |x: u32, y: u32| plain.pixels[((y * width + x) * 4) as usize] > 128;
                (plain.size, light(0, 0), light(width - 1, plain.size.1 - 1))
            })
            .unwrap()
        };
        let turns = |turns| Turn { turns, flip: false };
        assert_eq!(shown(turns(0)), ((4, 2), false, true), "as it came");
        assert_eq!(shown(turns(1)), ((2, 4), false, true), "a quarter");
        assert_eq!(shown(turns(2)), ((4, 2), true, false), "upside down");
        assert_eq!(shown(turns(3)), ((2, 4), true, false), "three quarters");
        assert_eq!(
            shown(Turn {
                turns: 0,
                flip: true
            }),
            ((4, 2), true, false),
            "flipped"
        );
    }
}
