pub mod format;
pub mod mobile_system_gb;

mod pending;

#[doc(inline)]
pub use format::Format;
pub use pending::WriteSuccess;

pub(crate) use pending::Pending;

use crate::{
    dns,
    driver::active::{
        flow::{self, ConfigFlow, ConfigSubFlow},
        queue::item::{self, ConfigSubItem},
    },
    socket,
    Generation,
};
use core::{
    fmt,
    fmt::{Debug, Formatter},
};

pub(crate) trait Sealed: Sized {
    type Item<Socket1, Socket2, Dns>: ConfigSubItem<Socket1, Socket2, Dns, Self>
    where
        Socket1: socket::Slot,
        Socket2: socket::Slot,
        Dns: dns::Sealed;
    type Flow: ConfigSubFlow<Self>;
}

#[allow(private_bounds)]
pub trait Mode: Sealed {}

#[derive(Debug)]
pub struct NoConfig;

impl Sealed for NoConfig {
    type Item<Socket1, Socket2, Dns>
        = item::Empty
    where
        Socket1: socket::Slot,
        Socket2: socket::Slot,
        Dns: dns::Sealed;
    type Flow = flow::Empty;
}

impl Mode for NoConfig {}

pub(crate) enum Data<Format>
where
    Format: self::Format,
{
    Segments(Format::Segments),
    Config(Format),
    Error(Format::Error),
}

impl<Format> Debug for Data<Format>
where
    Format: self::Format + Debug,
    Format::Segments: Debug,
{
    fn fmt(&self, formatter: &mut Formatter) -> fmt::Result {
        match self {
            Self::Segments(segments) => formatter.debug_tuple("Segments").field(segments).finish(),
            Self::Config(format) => formatter.debug_tuple("Config").field(format).finish(),
            Self::Error(error) => formatter.debug_tuple("Error").field(error).finish(),
        }
    }
}

pub struct Config<Format>
where
    Format: self::Format,
{
    pub(crate) data: Data<Format>,
    pub(crate) generation: Generation,
    pub(crate) write_completed: bool,
}

impl<Format> Config<Format>
where
    Format: self::Format,
{
    pub const fn new(segments: Format::Segments) -> Self {
        Self {
            // This value will be initialized upon linking with the adapter.
            data: Data::Segments(segments),
            generation: Generation::new(),
            // No write is queued upon construction, so we default to no write pending.
            write_completed: true,
        }
    }
}

impl<Format> Debug for Config<Format>
where
    Format: self::Format + Debug,
    Format::Segments: Debug,
{
    fn fmt(&self, formatter: &mut Formatter) -> fmt::Result {
        formatter
            .debug_struct("Config")
            .field("data", &self.data)
            .field("generation", &self.generation)
            .field("write_completed", &self.write_completed)
            .finish()
    }
}

impl<Format> Sealed for Config<Format>
where
    Format: self::Format,
{
    type Item<Socket1, Socket2, Dns>
        = item::WriteConfig
    where
        Socket1: socket::Slot,
        Socket2: socket::Slot,
        Dns: dns::Sealed;
    type Flow = ConfigFlow<Format>;
}

impl<Format> Mode for Config<Format> where Format: self::Format {}
