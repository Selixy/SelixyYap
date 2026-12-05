pub struct Masonry {
    pub(super) columns: Vec<f32>,
    pub width: f32,
}

impl Masonry {
    pub const GUTTER: f32 = 12.0;
    const DESIRED: f32 = 200.0;
    const MOST: f32 = 8.0;

    pub fn new(width: f32) -> Self {
        let count = (width / Self::DESIRED).floor().clamp(1.0, Self::MOST);
        Self {
            columns: vec![Self::GUTTER; count as usize],
            width: (width - Self::GUTTER * (count - 1.0)) / count,
        }
    }

    pub fn place(&mut self, height: f32) -> (f32, f32) {
        let (column, top) = self
            .columns
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(column, top)| (column, *top))
            .unwrap_or((0, Self::GUTTER));
        self.columns[column] = top + height + Self::GUTTER;
        (
            Self::GUTTER + column as f32 * (self.width + Self::GUTTER),
            top,
        )
    }

    pub fn bottom(&self) -> f32 {
        self.columns.iter().copied().fold(0.0, f32::max)
    }
}
