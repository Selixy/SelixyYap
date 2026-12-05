// Les fils sous leur salon : lesquels sont suivis d'un autre.

pub trait ThreadRow {
    fn is_thread(&self) -> bool;
    fn continue_thread(&mut self);
}

pub fn join_threads<R: ThreadRow>(rows: &mut [R]) {
    for index in 1..rows.len() {
        let next_is_thread = rows[index].is_thread();
        let row = &mut rows[index - 1];
        if row.is_thread() && next_is_thread {
            row.continue_thread();
        }
    }
}
