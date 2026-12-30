use std::{env, io, path::PathBuf};

/// The two programs. They are always in the same folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
    Agent,
    Settings,
}

impl Program {
    /// Where it is, seen from the program that is running now. Fails when the
    /// file is missing, because Explorer would show the user's documents
    /// instead of an error.
    pub fn path(self) -> io::Result<PathBuf> {
        let path = env::current_exe()?.with_file_name(match self {
            Self::Agent => "wenter.exe",
            Self::Settings => "wenter-settings.exe",
        });
        path.metadata()?;
        Ok(path)
    }
}
