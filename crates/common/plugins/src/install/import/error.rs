#[derive(Debug)]
pub enum ImportError {
    NotZip,
    Unknown,
    TooLarge,
    Io(std::io::Error),
}

impl From<std::io::Error> for ImportError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<zip::result::ZipError> for ImportError {
    fn from(error: zip::result::ZipError) -> Self {
        Self::Io(error.into())
    }
}
