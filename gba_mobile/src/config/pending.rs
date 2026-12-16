use super::Config;
use crate::{
    Driver, Generation, dns,
    pending::{self, Pendable, PendableError},
    socket,
};

#[derive(Debug)]
pub(crate) struct Pending {
    pub(crate) link_generation: Generation,
    pub(crate) config_generation: Generation,
}

#[derive(Debug)]
pub struct WriteSuccess;

impl<Socket1, Socket2, Dns, Format> PendableError<Socket1, Socket2, Dns, Config<Format>>
    for WriteSuccess
where
    Socket1: socket::Slot,
    Socket2: socket::Slot,
    Dns: dns::Mode,
    Format: super::Format,
{
    type Error = !;
}

impl<Socket1, Socket2, Dns, Format> pending::Sealed<Socket1, Socket2, Dns, Config<Format>>
    for WriteSuccess
where
    Socket1: socket::Slot,
    Socket2: socket::Slot,
    Dns: dns::Mode,
    Format: super::Format,
{
    type State = Pending;

    fn status(
        state: &Self::State,
        driver: &Driver<Socket1, Socket2, Dns, Config<Format>>,
    ) -> Option<Result<Self, Self::Error>> {
        todo!()
    }

    fn cancel(
        state: Self::State,
        driver: &mut Driver<Socket1, Socket2, Dns, Config<Format>>,
    ) -> Result<(), Self::Error> {
        todo!()
    }
}

impl<Socket1, Socket2, Dns, Format> Pendable<Socket1, Socket2, Dns, Config<Format>> for WriteSuccess
where
    Socket1: socket::Slot,
    Socket2: socket::Slot,
    Dns: dns::Mode,
    Format: super::Format,
{
}
