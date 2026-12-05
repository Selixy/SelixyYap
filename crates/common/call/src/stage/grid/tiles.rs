use super::Rect;

const GAP: f32 = 12.0;
const INSET: f32 = 24.0;
const ASPECT: f32 = 0.5625;
const WIDEST: f32 = 420.0;

pub fn tiles(
    count: usize,
    focused: Option<usize>,
    (width, height): (f32, f32),
    full: bool,
) -> (Vec<Rect>, f32) {
    if count == 0 {
        return (Vec::new(), height);
    }
    let (gap, inset) = if full { (0.0, 0.0) } else { (GAP, INSET) };
    let span = width - 2.0 * inset;
    let focusing = focused.is_some_and(|focused| focused < count);
    let fitted = |columns: usize| {
        let rows = count.div_ceil(columns) as f32;
        let columns = columns as f32;
        WIDEST
            .min((span - (columns - 1.0) * gap) / columns)
            .min((height - 2.0 * inset - (rows - 1.0) * gap) / rows / ASPECT)
    };
    let fewest = ((span + gap) / (240.0 + gap))
        .floor()
        .min(count as f32)
        .max(1.0) as usize;
    let mut best_fit = 1;
    while best_fit < count.min(4) && fitted(best_fit + 1) * 1.1 > fitted(best_fit) {
        best_fit += 1;
    }
    let others = count - 1;
    let strip_width = if others == 0 {
        0.0
    } else {
        ((span - (others as f32 - 1.0) * gap) / others as f32).clamp(120.0, 192.0)
    };
    let strip_columns = ((span + gap) / (strip_width + gap))
        .floor()
        .min(others as f32)
        .max(1.0) as usize;
    let strip_rows = if full || others == 0 {
        0
    } else {
        others.div_ceil(strip_columns)
    };
    let strip_height =
        strip_rows as f32 * strip_width * ASPECT + (strip_rows as f32 - 1.0).max(0.0) * gap;
    let under_focus = if strip_rows > 0 {
        gap + strip_height
    } else {
        0.0
    };
    let focus_width = if full {
        width
    } else {
        span.min((height - 2.0 * inset - under_focus).max(160.0) / ASPECT)
    };
    let focus_height = if full { height } else { focus_width * ASPECT };
    let focus_top = if full {
        0.0
    } else {
        inset.max((height - focus_height - under_focus) / 2.0)
    };
    let columns = if focusing {
        strip_columns
    } else if count <= 4 {
        best_fit
    } else {
        fewest
    };
    let tile_width = if focusing {
        strip_width
    } else if count <= 4 {
        fitted(columns).max(160.0)
    } else {
        WIDEST.min((span - (columns as f32 - 1.0) * gap) / columns as f32)
    };
    let tile_height = tile_width * ASPECT;
    let placed = if focusing { others } else { count };
    let rows = placed.div_ceil(columns.max(1));
    let grid_height = rows as f32 * tile_height + (rows as f32 - 1.0).max(0.0) * gap;
    let grid_width = columns as f32 * tile_width + (columns as f32 - 1.0).max(0.0) * gap;
    let first_row = if focusing {
        focus_top + focus_height + gap
    } else {
        inset.max((height - grid_height) / 2.0)
    };
    let content = if focusing {
        height.max(focus_top + focus_height + under_focus + inset)
    } else {
        height.max(grid_height + 2.0 * inset)
    };
    let rects = (0..count)
        .map(|slot| {
            if focusing && Some(slot) == focused {
                return Rect::whole(
                    (width - focus_width) / 2.0,
                    focus_top,
                    focus_width,
                    focus_height,
                );
            }
            if focusing && full {
                return Rect {
                    y: height,
                    ..Rect::default()
                };
            }
            let place = if focusing && focused.is_some_and(|focused| slot > focused) {
                slot - 1
            } else {
                slot
            };
            let x =
                (width - grid_width) / 2.0 + (place % columns.max(1)) as f32 * (tile_width + gap);
            let y = first_row + (place / columns.max(1)) as f32 * (tile_height + gap);
            Rect::whole(x, y, tile_width, tile_height)
        })
        .collect();
    (rects, content)
}
