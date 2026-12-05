mod links;
#[cfg(test)]
mod tests;

#[cfg(windows)]
pub(crate) use links::*;
