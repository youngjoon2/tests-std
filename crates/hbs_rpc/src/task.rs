use crate::{Error, ErrorKind};
use futures::channel::oneshot;

pub(crate) async fn background<T: Send + 'static>(
    name: &str,
    work: impl FnOnce() -> Result<T, Error> + Send + 'static,
) -> Result<T, Error> {
    let (send, receive) = oneshot::channel();
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            // A dropped receiver cancels ownership: the returned value is dropped.
            let _ = send.send(work());
        })
        .map_err(|e| Error::new(ErrorKind::Worker, name, e))?;
    receive
        .await
        .map_err(|e| Error::new(ErrorKind::Worker, name, e))?
}
