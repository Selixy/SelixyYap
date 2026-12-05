use std::ops::Range;

pub(crate) type Splice = (Range<usize>, usize);

pub(crate) fn splices<T: PartialEq>(
    old: &[T],
    new: &[T],
    same: impl Fn(&T, &T) -> bool,
) -> Vec<Splice> {
    let head = old
        .iter()
        .zip(new)
        .take_while(|(old, new)| same(old, new))
        .count();
    let room = old.len().min(new.len()) - head;
    let tail = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(room)
        .take_while(|(old, new)| same(old, new))
        .count();
    let (old_end, new_end) = (old.len() - tail, new.len() - tail);
    let mut splices = changed(&old[old_end..], &new[new_end..], old_end);
    if old_end > head || new_end > head {
        splices.push((head..old_end, new_end - head));
    }
    splices.extend(changed(&old[..head], &new[..head], 0));
    splices
}

fn changed<T: PartialEq>(old: &[T], new: &[T], start: usize) -> Vec<Splice> {
    old.iter()
        .zip(new)
        .enumerate()
        .filter(|(_, (old, new))| old != new)
        .map(|(index, _)| (start + index..start + index + 1, 1))
        .collect()
}
