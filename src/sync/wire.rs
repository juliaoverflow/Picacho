//! Bounds response memory and total command time underneath verified TLS.
use std::{
    io::{self, Read, Write},
    net::{Shutdown, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

pub(crate) const RESPONSE_LIMIT: usize = 32 * 1024 * 1024;
const COMMAND_TIMEOUT: Duration = Duration::from_secs(90);
const IDLE_TIMEOUT: Duration = Duration::from_secs(30);
/// The longest progress reports (`progressed`) keep one command going: a
/// server that says it is working forever is taken to be stuck.
const MAX_PROGRESS: Duration = Duration::from_secs(30 * 60);
/// How often a wait looks whether it was stopped, where shutting the socket
/// down for reading doesn't end it (Windows).
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// Applied before TLS so both implicit TLS and STARTTLS use the same limits.
/// The budget includes TLS framing. Each outgoing command starts a new budget;
/// the protocol layer still enforces the stricter 25 MB decoded message limit.
#[derive(Debug)]
pub(crate) struct Wire {
    socket: TcpStream,
    remaining: usize,
    deadline: Instant,
    /// When the current command was sent.
    started: Instant,
    /// While waiting for the server to speak first (IDLE), how long a read
    /// may wait instead of the usual limits. Sending anything ends it.
    patience: Option<Duration>,
    /// Whoever reads is to stop (`Interrupter::stop`).
    stopping: Arc<AtomicBool>,
    /// Waits look for it themselves (`LOOK_EVERY`).
    looks: bool,
}

/// Ends a wait on a connection from another thread, leaving the connection
/// fit to say goodbye on.
#[derive(Debug)]
pub(crate) struct Interrupter {
    socket: TcpStream,
    stopping: Arc<AtomicBool>,
    looks: bool,
}
impl Interrupter {
    pub(crate) fn stop(&self) {
        self.stopping.store(true, Ordering::Release);
        if !self.looks {
            let _ = self.socket.shutdown(Shutdown::Read);
        }
    }
}
impl Wire {
    pub(crate) fn new(socket: TcpStream) -> Self {
        Self {
            socket,
            remaining: RESPONSE_LIMIT,
            deadline: Instant::now() + COMMAND_TIMEOUT,
            started: Instant::now(),
            patience: None,
            stopping: Arc::default(),
            looks: cfg!(windows),
        }
    }
    /// Lets the next reads wait up to `wait` for the server, as IDLE does;
    /// `None` restores the usual command limits.
    pub(crate) fn wait_for(&mut self, wait: Option<Duration>) {
        self.patience = wait;
        self.deadline = Instant::now() + wait.unwrap_or(COMMAND_TIMEOUT);
    }
    /// The server reported progress on a long command (INPROGRESS, RFC
    /// 9585): its response gets a fresh time budget, since it is working
    /// rather than gone. Only time: the byte budget stays.
    /// No longer than `MAX_PROGRESS` from the command's start, however
    /// often it says so.
    pub(crate) fn progressed(&mut self) {
        if self.patience.is_none() && self.started.elapsed() < MAX_PROGRESS {
            self.deadline = Instant::now() + COMMAND_TIMEOUT;
        }
    }
    /// The protocol above is taking a long transfer it bounds itself (mail
    /// a relay delivers to Picacho, `smtp::odmr`): the byte and time budgets
    /// start again, as after a command. The idle limit stays.
    pub(crate) fn replenish(&mut self) {
        self.remaining = RESPONSE_LIMIT;
        self.deadline = Instant::now() + self.patience.unwrap_or(COMMAND_TIMEOUT);
    }
    /// A handle that can end a read waiting on the connection from another
    /// thread, leaving it fit to be closed properly.
    pub(crate) fn interruptible(&self) -> io::Result<Interrupter> {
        Ok(Interrupter {
            socket: self.socket.try_clone()?,
            stopping: self.stopping.clone(),
            looks: self.looks,
        })
    }
}
impl Wire {
    /// Whether an `Interrupter` stopped it: nothing more is read, but what
    /// is written still goes out.
    pub(crate) fn stopping(&self) -> bool {
        self.stopping.load(Ordering::Acquire)
    }
    /// Waits up to `wait` for something to read, looking whether it was
    /// stopped meanwhile.
    fn look(&self, wait: Duration) -> io::Result<()> {
        let until = Instant::now() + wait;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            if readable(&self.socket, left.min(LOOK_EVERY))? {
                return Ok(());
            }
            if self.stopping() {
                return Err(io::ErrorKind::WouldBlock.into());
            }
            if left.is_zero() {
                return Err(io::ErrorKind::TimedOut.into());
            }
        }
    }
}
/// Whether `socket` has something to read (or its end) within `wait`.
/// Polled, as a receive that timed out leaves a Windows socket in no known
/// state.
#[cfg(windows)]
fn readable(socket: &TcpStream, wait: Duration) -> io::Result<bool> {
    use std::os::windows::io::AsRawSocket as _;
    use windows_sys::Win32::Networking::WinSock::{POLLRDNORM, WSAPOLLFD, WSAPoll};
    let mut poll = WSAPOLLFD {
        fd: socket.as_raw_socket() as _,
        events: POLLRDNORM,
        revents: 0,
    };
    let millis = i32::try_from(wait.as_millis()).unwrap_or(i32::MAX);
    // SAFETY: one WSAPOLLFD, alive through the call, on an open socket.
    match unsafe { WSAPoll(&mut poll, 1, millis) } {
        n if n < 0 => Err(io::Error::last_os_error()),
        n => Ok(n > 0),
    }
}
#[cfg(not(windows))]
fn readable(socket: &TcpStream, wait: Duration) -> io::Result<bool> {
    socket.set_read_timeout(Some(wait.max(Duration::from_millis(1))))?;
    match socket.peek(&mut [0]) {
        Ok(_) => Ok(true),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ) =>
        {
            Ok(false)
        }
        Err(e) => Err(e),
    }
}
impl Read for Wire {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if self.remaining == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                t!("sync-wire-mail-server-response-exceeds-the-32"),
            ));
        }
        let remaining_time = self
            .deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    t!("sync-wire-mail-server-command-timed-out"),
                )
            })?;
        let idle = self.patience.unwrap_or(IDLE_TIMEOUT);
        let wait = remaining_time.min(idle);
        if self.looks {
            self.look(wait)?;
        }
        self.socket.set_read_timeout(Some(wait))?;
        let capacity = buf.len().min(self.remaining);
        let read = self.socket.read(&mut buf[..capacity])?;
        // Not the end of the stream, which TLS would take for a failure
        // and send nothing after.
        if read == 0 && self.stopping() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        self.remaining -= read;
        Ok(read)
    }
}
impl Write for Wire {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let written = self.socket.write(buf)?;
        if written > 0 {
            self.patience = None;
            self.remaining = RESPONSE_LIMIT;
            self.deadline = Instant::now() + COMMAND_TIMEOUT;
            self.started = Instant::now();
        }
        Ok(written)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.socket.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A stopped wait ends at once, or where waits look for it themselves,
    /// with their next look; what is written after still arrives.
    #[test]
    fn a_stopped_wait_can_still_say_goodbye() -> io::Result<()> {
        for looks in [cfg!(windows), true] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
            let mut client = Wire::new(TcpStream::connect(listener.local_addr()?)?);
            client.looks = looks;
            let (mut server, _) = listener.accept()?;
            server.write_all(b"hi")?;
            client.wait_for(Some(Duration::from_secs(60)));
            let mut buf = [0; 2];
            client.read_exact(&mut buf)?;
            assert_eq!(&buf, b"hi");
            let interrupter = client.interruptible()?;
            let stopper = crate::sys::thread::spawn(move || {
                crate::sys::thread::sleep(Duration::from_millis(200));
                interrupter.stop();
            });
            let began = Instant::now();
            let ended = client.read(&mut buf).unwrap_err();
            assert_eq!(ended.kind(), io::ErrorKind::WouldBlock);
            assert!(began.elapsed() < Duration::from_secs(10));
            stopper.join().unwrap();
            client.write_all(b"DONE")?;
            drop(client);
            let mut heard = Vec::new();
            server.read_to_end(&mut heard)?;
            assert_eq!(heard, b"DONE");
        }
        Ok(())
    }
    #[test]
    fn response_budget_and_command_deadline_are_enforced() -> io::Result<()> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let mut client = Wire::new(TcpStream::connect(listener.local_addr()?)?);
        let (mut server, _) = listener.accept()?;
        server.write_all(b"12345")?;
        client.remaining = 4;
        let mut data = [0; 4];
        client.read_exact(&mut data)?;
        assert_eq!(&data, b"1234");
        assert_eq!(
            client.read(&mut data).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        client.write_all(b"next command\r\n")?;
        assert_eq!(client.read(&mut data)?, 1);
        client.deadline = Instant::now() - Duration::from_millis(1);
        assert_eq!(
            client.read(&mut data).unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
        Ok(())
    }
}
