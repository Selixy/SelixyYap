const PAIR_HEIGHT: f32 = 280.0;
const SQUARE_HEIGHT: f32 = 173.0;
const WIDE_HEIGHT: f32 = 280.0;
const TRIPLE_HEIGHT: f32 = 180.0;
const PER_ROW: usize = 3;

#[derive(Debug, PartialEq)]
pub(crate) enum Block {
    Single(usize),
    Split { solo: usize, duo: [usize; 2] },
    Row { height: f32, items: Vec<usize> },
}

fn row(height: f32, items: &[usize]) -> Block {
    Block::Row {
        height,
        items: items.to_vec(),
    }
}

pub(crate) fn mosaic(items: &[usize]) -> Vec<Block> {
    match *items {
        [] => Vec::new(),
        [only] => vec![Block::Single(only)],
        [_, _] => vec![row(PAIR_HEIGHT, items)],
        [solo, first, second] => vec![Block::Split {
            solo,
            duo: [first, second],
        }],
        [_, _, _, _] => items
            .chunks(2)
            .map(|pair| row(SQUARE_HEIGHT, pair))
            .collect(),
        _ => {
            let (head, rest) = items.split_at(items.len() % PER_ROW);
            let height = if head.len() == 1 {
                WIDE_HEIGHT
            } else {
                PAIR_HEIGHT
            };
            let head = (!head.is_empty()).then(|| row(height, head));
            let rows = rest.chunks(PER_ROW).map(|three| row(TRIPLE_HEIGHT, three));
            head.into_iter().chain(rows).collect()
        }
    }
}
