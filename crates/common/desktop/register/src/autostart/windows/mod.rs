mod registry;
mod run;
#[cfg(test)]
mod tests;

pub use run::*;

const NAME: &str = "SelixyYap";

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
