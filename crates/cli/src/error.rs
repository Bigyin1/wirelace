use std::{fmt::Display, io, path::Path};

pub type Result<T> = io::Result<T>;

pub fn io(path: &Path, err: io::Error) -> io::Error {
    io::Error::new(err.kind(), format!("{}: {err}", path.display()))
}

pub fn filelist(path: &Path, line: usize, message: impl Display) -> io::Error {
    io::Error::other(format!("{}:{line}: {message}", path.display()))
}
