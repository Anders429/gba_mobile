use super::super::request::{packet, packet::payload};
use core::{
    fmt,
    fmt::{Display, Formatter},
};

#[derive(Clone, Debug)]
pub(in crate::driver) struct Error {
    error: packet::Error<payload::WriteConfig>,
    segment: usize,
}

impl Error {
    pub(super) fn new(error: packet::Error<payload::WriteConfig>, segment: usize) -> Self {
        Self { error, segment }
    }
}

impl Display for Error {
    fn fmt(&self, formatter: &mut Formatter) -> fmt::Result {
        write!(formatter, "error writing config segment {}", self.segment)
    }
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.error)
    }
}
