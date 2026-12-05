use crate::dominant_colour::Order;

const SHIFT: u32 = 3;
const FRACTION: f32 = 0.75;
const LIMIT: usize = 1000;

#[derive(Clone, Copy)]
struct Box3 {
    low: [usize; 3],
    high: [usize; 3],
}

fn index(r: usize, g: usize, b: usize) -> usize {
    (r << 10) | (g << 5) | b
}

impl Box3 {
    fn volume(&self) -> usize {
        (0..3)
            .map(|at| (self.high[at] + 1).saturating_sub(self.low[at]))
            .product()
    }

    fn count(&self, histo: &[u32]) -> usize {
        let mut total = 0;
        for r in self.low[0]..=self.high[0] {
            for g in self.low[1]..=self.high[1] {
                for b in self.low[2]..=self.high[2] {
                    total += histo[index(r, g, b)] as usize;
                }
            }
        }
        total
    }

    fn average(&self, histo: &[u32]) -> u32 {
        let (mut total, mut sums) = (0.0f64, [0.0f64; 3]);
        for r in self.low[0]..=self.high[0] {
            for g in self.low[1]..=self.high[1] {
                for b in self.low[2]..=self.high[2] {
                    let weight = f64::from(histo[index(r, g, b)]);
                    total += weight;
                    for (sum, at) in sums.iter_mut().zip([r, g, b]) {
                        *sum += weight * (at as f64 + 0.5) * 8.0;
                    }
                }
            }
        }
        let channels: [u32; 3] = if total > 0.0 {
            sums.map(|sum| (sum / total) as u32)
        } else {
            std::array::from_fn(|at| (8 * (self.low[at] + self.high[at] + 1) / 2) as u32)
        };
        (channels[0] << 16) | (channels[1] << 8) | channels[2]
    }

    fn cut(&self, histo: &[u32]) -> Option<(Box3, Option<Box3>)> {
        if self.count(histo) == 0 {
            return None;
        }
        let widths: [usize; 3] =
            std::array::from_fn(|at| (self.high[at] + 1).saturating_sub(self.low[at]));
        if self.count(histo) == 1 {
            return Some((*self, None));
        }
        let longest = (0..3).find(|at| widths[*at] == widths.iter().copied().max().unwrap_or(0))?;
        let (first, second) = match longest {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let mut partial = vec![0usize; self.high[longest] + 1];
        let mut total = 0;
        for along in self.low[longest]..=self.high[longest] {
            for a in self.low[first]..=self.high[first] {
                for b in self.low[second]..=self.high[second] {
                    let mut at = [0; 3];
                    (at[longest], at[first], at[second]) = (along, a, b);
                    total += histo[index(at[0], at[1], at[2])] as usize;
                }
            }
            partial[along] = total;
        }
        for along in self.low[longest]..=self.high[longest] {
            if partial[along] * 2 <= total {
                continue;
            }
            let (left, right) = (
                (along - self.low[longest]) as isize,
                (self.high[longest] - along) as isize,
            );
            let (low, high, along) = (
                self.low[longest] as isize,
                self.high[longest] as isize,
                along as isize,
            );
            let mut cut = if left <= right {
                (high - 1).min(along + right / 2)
            } else {
                low.max(along - 1 - left / 2)
            };
            let sum = |at: isize| {
                usize::try_from(at)
                    .ok()
                    .filter(|at| (self.low[longest]..partial.len()).contains(at))
                    .map_or(0, |at| partial[at])
            };
            let ahead = |at: isize| {
                if sum(at) == 0 { 0 } else { total - sum(at) }
            };
            while sum(cut) == 0 {
                cut += 1;
            }
            let mut rest = ahead(cut);
            while rest == 0 && sum(cut - 1) != 0 {
                cut -= 1;
                rest = ahead(cut);
            }
            let cut = cut as usize;
            let (mut one, mut two) = (*self, *self);
            one.high[longest] = cut;
            two.low[longest] = cut + 1;
            return Some((one, Some(two)));
        }
        None
    }
}

fn split(queue: &mut Vec<Box3>, histo: &[u32], target: f32, key: impl Fn(&Box3) -> usize) {
    let mut colours = 1.0;
    for _ in 0..LIMIT {
        queue.sort_by_key(|vbox| key(vbox));
        let Some(vbox) = queue.pop() else { return };
        let Some((one, two)) = vbox.cut(histo) else {
            queue.push(vbox);
            continue;
        };
        queue.push(one);
        if let Some(two) = two {
            queue.push(two);
            colours += 1.0;
        }
        if colours >= target {
            return;
        }
    }
}

pub fn palette(pixels: &[u8], order: Order, count: usize) -> Vec<u32> {
    let mut histo = vec![0u32; 1 << 15];
    let mut low = [usize::MAX; 3];
    let mut high = [0usize; 3];
    let mut any = false;
    for pixel in pixels.chunks_exact(4).step_by(10) {
        let [r, g, b] = match order {
            Order::Rgba => [pixel[0], pixel[1], pixel[2]],
            Order::Bgra => [pixel[2], pixel[1], pixel[0]],
        };
        if pixel[3] < 125 || (r > 250 && g > 250 && b > 250) {
            continue;
        }
        let at = [r, g, b].map(|channel| usize::from(channel) >> SHIFT);
        histo[index(at[0], at[1], at[2])] += 1;
        any = true;
        for (axis, value) in at.into_iter().enumerate() {
            low[axis] = low[axis].min(value);
            high[axis] = high[axis].max(value);
        }
    }
    if !any || !(2..=256).contains(&count) {
        return Vec::new();
    }
    let mut queue = vec![Box3 { low, high }];
    split(&mut queue, &histo, FRACTION * count as f32, |vbox| {
        vbox.count(&histo)
    });
    let wanted = count.saturating_sub(queue.len()) as f32;
    split(&mut queue, &histo, wanted, |vbox| {
        vbox.count(&histo) * vbox.volume()
    });
    queue.sort_by_key(|vbox| vbox.count(&histo) * vbox.volume());
    queue
        .iter()
        .rev()
        .map(|vbox| vbox.average(&histo))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_and_blue_pixels_make_a_red_and_a_blue_colour() {
        let mut rgba = Vec::new();
        for at in 0..4000 {
            rgba.extend(if at % 3 == 0 {
                [20, 30, 200, 255]
            } else {
                [200, 30, 20, 255]
            });
        }
        let colours = palette(&rgba, Order::Rgba, 5);
        assert!(colours.len() >= 2, "{colours:?}");
        let near = |colour: u32, want: [u32; 3]| {
            [colour >> 16, (colour >> 8) & 0xff, colour & 0xff]
                .iter()
                .zip(want)
                .all(|(got, want)| got.abs_diff(want) < 16)
        };
        let [first, second] = [colours[0], colours[1]];
        let both = (near(first, [200, 30, 20]) && near(second, [20, 30, 200]))
            || (near(first, [20, 30, 200]) && near(second, [200, 30, 20]));
        assert!(both, "red and blue: {first:06x} {second:06x}");
        assert!(
            palette(&[255; 40], Order::Rgba, 5).is_empty(),
            "white is left out"
        );
    }
}
