//! PDF pages for the attachment preview, drawn with hayro: a PDF renderer
//! in Rust that forbids unsafe code, with its own fonts (it reads nothing
//! but the PDF), patched so what decoding a PDF may allocate is bounded
//! (`hayro_syntax::limits`, see Picacho-Patches).
//!
//! A PDF from mail may still be built to take a renderer's time or memory,
//! so the pages aren't drawn in the window's process:
//!
//! - On a computer they are drawn in a process of Picacho's own (started
//!   with `FLAG`), which ends itself past `WORKER_MEMORY` of allocations
//!   (the PAC worker's allocator, `sync::proxy`) and, on Linux, macOS and
//!   FreeBSD, may open no file or socket (no file descriptors beyond its
//!   pipes), write no file, leave no core dump and use at most
//!   `WORKER_CPU` of processor time, at a lower priority (on Windows, a job
//!   of its own: no processes, its commit and priority limited). A page that
//!   takes longer than `PAGE_TIMEOUT` stops the process; the next page
//!   starts another (at most `MAX_RESTARTS` times).
//! - A phone can't start processes: there they are drawn on a thread of
//!   their own with a large stack, held to the same time (a late page is
//!   given up on and its thread left to finish; at most `MAX_LOCAL`
//!   such threads at once) and to the patched limits.
//!
//! Either way the window speaks to the renderer over a pipe in the same
//! small binary protocol (`serve`), and checks every reply's sizes before
//! allocating for them: what comes back from a renderer that read a
//! hostile file isn't trusted either.

use std::io::{BufReader, BufWriter, Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::time::Duration;

/// The argument that starts Picacho as a PDF renderer's process.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub const FLAG: &str = "--preview-worker";
/// The largest PDF previewed.
pub const MAX_PDF: usize = super::MAX_FILE;
/// The most pages listed; a longer PDF shows its first `MAX_PAGES`.
pub const MAX_PAGES: usize = 10_000;
/// The largest page picture: its longer side, and its pixels.
pub const MAX_SIDE: u32 = 4096;
pub const MAX_PAGE_PIXELS: u64 = 16_000_000;
/// The narrowest page picture asked for.
const MIN_WIDTH: u32 = 16;
/// How long opening a PDF, and drawing one page, may take.
pub const OPEN_TIMEOUT: Duration = Duration::from_secs(30);
pub const PAGE_TIMEOUT: Duration = Duration::from_secs(30);
/// How many times a renderer stopped (late, out of memory, crashed) is
/// started again for the same PDF.
const MAX_RESTARTS: usize = 3;
/// The most a renderer's process may allocate; and the patched hayro's
/// limits there (each stream's decoded size, each image's pixels).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const WORKER_MEMORY: usize = 1 << 30;
/// Windows: what its job lets it commit in all.
#[cfg(windows)]
const WORKER_JOB_MEMORY: usize = 3 << 29;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "freebsd"))]
const WORKER_CPU: u64 = 600;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const PROCESS_STREAM_LIMIT: usize = 128 << 20;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const PROCESS_IMAGE_PIXELS: u64 = 40_000_000;
/// On a phone, in the app's own process: lower.
const LOCAL_STREAM_LIMIT: usize = 64 << 20;
const LOCAL_IMAGE_PIXELS: u64 = 24_000_000;
/// The most renderer threads at once (on a phone, or where no process
/// could be started), counting those given up on that haven't finished.
const MAX_LOCAL: usize = 3;
/// The renderer's stack: hayro recurses into nested objects and forms
/// (to depths it limits).
const STACK: usize = 64 << 20;
/// Replies start with this; anything before the first (a test harness's
/// output) is skipped, up to `MAX_PREAMBLE` bytes.
const MAGIC: &[u8; 4] = b"PCPV";
const MAX_PREAMBLE: usize = 64 * 1024;

/// Renderer threads running now.
static LOCAL: AtomicUsize = AtomicUsize::new(0);

/// A PDF's pages: how many, and the size of the first `MAX_PAGES` (in
/// points, as shown: rotated, cropped).
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub count: usize,
    pub sizes: Vec<(f32, f32)>,
}

/// One page drawn: its pixels, RGB (opaque, on white), row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub index: usize,
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

impl Page {
    /// The pixels as straight BGRA, as GPUI's images hold them.
    pub fn to_bgra(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.rgb.len() / 3 * 4);
        for [r, g, b] in self.rgb.as_chunks::<3>().0 {
            out.extend_from_slice(&[*b, *g, *r, 0xFF]);
        }
        out
    }
}

/// What the renderer found wrong, sent as a code (the window says it in
/// its own language: the renderer's process doesn't know it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// Not a PDF, or too damaged to read.
    Invalid,
    /// Encrypted with a password.
    Encrypted,
    /// No page by that number.
    NoSuchPage,
    /// A page whose size is nonsense.
    PageSize,
    /// The renderer failed on the page (a malformed page it didn't expect).
    Unreadable,
}

impl Problem {
    fn code(self) -> u8 {
        match self {
            Self::Invalid => 1,
            Self::Encrypted => 2,
            Self::NoSuchPage => 3,
            Self::PageSize => 4,
            Self::Unreadable => 5,
        }
    }
    fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            1 => Self::Invalid,
            2 => Self::Encrypted,
            3 => Self::NoSuchPage,
            4 => Self::PageSize,
            5 => Self::Unreadable,
            _ => return None,
        })
    }
}

/// Why a page (or the PDF) couldn't be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The renderer said why.
    Said(Problem),
    /// The PDF is larger than `MAX_PDF`.
    TooLarge,
    /// It took longer than allowed.
    Slow,
    /// It stopped: past its memory limit, crashed, or never started.
    Stopped,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Said(Problem::Invalid) => t!("preview-pdf-invalid"),
            Self::Said(Problem::Encrypted) => t!("preview-pdf-encrypted"),
            Self::Said(Problem::NoSuchPage) => t!("preview-pdf-no-such-page"),
            Self::Said(Problem::PageSize) => t!("preview-pdf-page-size-invalid"),
            Self::Said(Problem::Unreadable) => t!("preview-pdf-page-unreadable"),
            Self::TooLarge => t!("preview-file-too-large"),
            Self::Slow => t!("preview-pdf-too-slow"),
            Self::Stopped => t!("preview-pdf-renderer-stopped"),
        })
    }
}
impl std::error::Error for Failure {}

// ---------------------------------------------------------------------
// The renderer's side.

/// What the renderer may be asked.
enum Request {
    /// Open this PDF (once, first).
    Open(Vec<u8>),
    /// Draw this page this many pixels wide (at most).
    Render { index: u32, width: u32 },
}

fn read_u32(r: &mut impl Read) -> std::io::Result<u32> {
    let mut b = [0; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn read_f32(r: &mut impl Read) -> std::io::Result<f32> {
    Ok(f32::from_bits(read_u32(r)?))
}

fn read_request(r: &mut impl Read) -> std::io::Result<Request> {
    let mut tag = [0; 1];
    r.read_exact(&mut tag)?;
    match tag[0] {
        b'O' => {
            let mut len = [0; 8];
            r.read_exact(&mut len)?;
            let len = u64::from_le_bytes(len);
            if len > MAX_PDF as u64 {
                return Err(std::io::ErrorKind::InvalidData.into());
            }
            let mut bytes = vec![0; len as usize];
            r.read_exact(&mut bytes)?;
            Ok(Request::Open(bytes))
        }
        b'R' => Ok(Request::Render {
            index: read_u32(r)?,
            width: read_u32(r)?,
        }),
        _ => Err(std::io::ErrorKind::InvalidData.into()),
    }
}

fn write_error(w: &mut impl Write, problem: Problem) -> std::io::Result<()> {
    w.write_all(MAGIC)?;
    w.write_all(&[b'E', problem.code()])?;
    w.flush()
}

fn write_info(w: &mut impl Write, info: &Info) -> std::io::Result<()> {
    w.write_all(MAGIC)?;
    w.write_all(b"I")?;
    w.write_all(&(info.count.min(u32::MAX as usize) as u32).to_le_bytes())?;
    w.write_all(&(info.sizes.len() as u32).to_le_bytes())?;
    for (width, height) in &info.sizes {
        w.write_all(&width.to_bits().to_le_bytes())?;
        w.write_all(&height.to_bits().to_le_bytes())?;
    }
    w.flush()
}

fn write_page(w: &mut impl Write, page: &Page) -> std::io::Result<()> {
    w.write_all(MAGIC)?;
    w.write_all(b"P")?;
    w.write_all(&(page.index as u32).to_le_bytes())?;
    w.write_all(&page.width.to_le_bytes())?;
    w.write_all(&page.height.to_le_bytes())?;
    w.write_all(&page.rgb)?;
    w.flush()
}

/// The size a page of `points` (width, height) is drawn at for a picture
/// `width` pixels wide: within `MAX_SIDE` a side and `MAX_PAGE_PIXELS`.
/// (pixels wide, pixels high, scale).
pub fn page_pixels(points: (f32, f32), width: u32) -> Option<(u32, u32, f32)> {
    let (pw, ph) = points;
    if !(pw.is_finite() && ph.is_finite()) || pw < 1.0 || ph < 1.0 {
        return None;
    }
    let side = MAX_SIDE as f32;
    let mut scale = (width.clamp(MIN_WIDTH, MAX_SIDE) as f32 / pw)
        .min(side / pw)
        .min(side / ph);
    let pixels = pw * scale * ph * scale;
    if pixels > MAX_PAGE_PIXELS as f32 {
        scale *= (MAX_PAGE_PIXELS as f32 / pixels).sqrt();
    }
    let w = (pw * scale).floor().clamp(1.0, side) as u32;
    let h = (ph * scale).floor().clamp(1.0, side) as u32;
    Some((w, h, scale))
}

/// Draws page `index` of `pdf` `width` pixels wide.
fn draw<'a>(
    pdf: &'a hayro::hayro_syntax::Pdf,
    cache: &hayro::RenderCache<'a>,
    settings: &hayro::hayro_interpret::InterpreterSettings,
    index: usize,
    width: u32,
) -> Result<Page, Problem> {
    let pages = pdf.pages();
    let page = pages.get(index).ok_or(Problem::NoSuchPage)?;
    let (_, _, scale) = page_pixels(page.render_dimensions(), width).ok_or(Problem::PageSize)?;
    let pixmap = hayro::render(
        page,
        cache,
        settings,
        &hayro::RenderSettings::default(),
        &hayro::PixmapSettings {
            x_scale: scale,
            y_scale: scale,
            bg_color: hayro::vello_cpu::color::palette::css::WHITE,
        },
    );
    let (pw, ph) = (u32::from(pixmap.width()), u32::from(pixmap.height()));
    if pw == 0 || ph == 0 || pw > MAX_SIDE || ph > MAX_SIDE {
        return Err(Problem::PageSize);
    }
    // Drawn on opaque white: premultiplied is straight.
    let mut rgb = Vec::with_capacity(pw as usize * ph as usize * 3);
    for p in pixmap.data() {
        rgb.extend_from_slice(&[p.r, p.g, p.b]);
    }
    Ok(Page {
        index,
        width: pw,
        height: ph,
        rgb,
    })
}

/// Opens `bytes` as a PDF, with the reason it can't be where it can't.
fn open(bytes: Vec<u8>) -> Result<hayro::hayro_syntax::Pdf, Problem> {
    use hayro::hayro_syntax::LoadPdfError;
    hayro::hayro_syntax::Pdf::new(Arc::new(bytes)).map_err(|e| match e {
        LoadPdfError::Decryption(_) => Problem::Encrypted,
        LoadPdfError::Invalid => Problem::Invalid,
    })
}

fn info_of(pdf: &hayro::hayro_syntax::Pdf) -> Info {
    let pages = pdf.pages();
    Info {
        count: pages.len(),
        sizes: pages
            .iter()
            .take(MAX_PAGES)
            .map(|p| p.render_dimensions())
            .collect(),
    }
}

/// The renderer: opens the PDF it's sent first, then draws the pages it's
/// asked for, a reply each, until its input ends. A panic in the renderer
/// (a malformed PDF it didn't expect) is the page's error, its caches
/// started again.
fn serve(mut input: impl Read, mut output: impl Write) {
    let Ok(Request::Open(bytes)) = read_request(&mut input) else {
        return;
    };
    let opened = std::panic::catch_unwind(move || open(bytes).map(|pdf| (info_of(&pdf), pdf)))
        .unwrap_or(Err(Problem::Invalid));
    let pdf = match opened {
        Ok((info, pdf)) => {
            if write_info(&mut output, &info).is_err() {
                return;
            }
            pdf
        }
        Err(e) => {
            let _ = write_error(&mut output, e);
            return;
        }
    };
    let settings = hayro::hayro_interpret::InterpreterSettings::default();
    let mut cache = hayro::RenderCache::new();
    loop {
        let (index, width) = match read_request(&mut input) {
            Ok(Request::Render { index, width }) => (index as usize, width),
            Ok(Request::Open(_)) | Err(_) => return,
        };
        let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            draw(&pdf, &cache, &settings, index, width)
        }));
        let written = match drawn {
            Ok(Ok(page)) => write_page(&mut output, &page),
            Ok(Err(e)) => write_error(&mut output, e),
            Err(_) => {
                cache = hayro::RenderCache::new();
                write_error(&mut output, Problem::Unreadable)
            }
        };
        if written.is_err() {
            return;
        }
    }
}

/// Sets the patched hayro's limits for this process.
fn set_limits(stream: usize, pixels: u64) {
    hayro::hayro_syntax::limits::set_max_decoded_stream(stream);
    hayro::hayro_syntax::limits::set_max_image_pixels(pixels);
}

/// The renderer's process (`FLAG`): limits itself, then serves standard
/// input and output.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn worker_main() {
    crate::sync::proxy::limit_process_memory(WORKER_MEMORY);
    set_limits(PROCESS_STREAM_LIMIT, PROCESS_IMAGE_PIXELS);
    restrict_process();
    let serving = std::thread::Builder::new()
        .name("picacho-pdf".into())
        .stack_size(STACK)
        .spawn(|| {
            serve(
                BufReader::new(std::io::stdin().lock()),
                BufWriter::new(std::io::stdout().lock()),
            )
        });
    if let Ok(serving) = serving {
        let _ = serving.join();
    }
}

/// What the renderer's process may do, beyond its memory limit: no new
/// file descriptors (so no files or sockets: it has its pipes), no files
/// written, no core dumps, `WORKER_CPU` seconds of processor time, at a
/// lower priority; on Linux, no gaining privileges, no debugger attaching
/// from another process of the user's, and it ends with Picacho.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "freebsd"))]
fn restrict_process() {
    let limit = |resource, value: u64| {
        let value = value as libc::rlim_t;
        let rlimit = libc::rlimit {
            rlim_cur: value,
            rlim_max: value,
        };
        // Safety: `setrlimit` reads the struct given; failure leaves the
        // limit as it was.
        unsafe { libc::setrlimit(resource, &rlimit) };
    };
    #[cfg(target_os = "linux")]
    // Safety: plain flags on this process.
    unsafe {
        libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
        libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0);
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0);
    }
    // Safety: lowers this process's own priority.
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10) };
    // Before no new ones may be opened: descriptors the window's process
    // had open without close-on-exec (a library's) aren't kept.
    close_inherited_descriptors();
    limit(libc::RLIMIT_CORE, 0);
    limit(libc::RLIMIT_FSIZE, 0);
    // Soft and hard alike: SIGXCPU ends it at the limit.
    limit(libc::RLIMIT_CPU, WORKER_CPU);
    limit(libc::RLIMIT_NOFILE, 0);
}

/// On Windows, a job of its own: it may start no process, commit at most
/// `WORKER_JOB_MEMORY` (beyond the allocator's limit: stacks, the
/// system's own), runs below normal priority, and ends rather than shows
/// a crash dialog.
#[cfg(windows)]
fn restrict_process() {
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
        JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_PRIORITY_CLASS,
        JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, SetInformationJobObject,
    };
    use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, GetCurrentProcess};
    // Safety: a new, unnamed job, its limits set from a struct that lives
    // through the call, and this process put in it. Its handle stays open
    // for the process's life (it ends with the process).
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_ACTIVE_PROCESS
            | JOB_OBJECT_LIMIT_PROCESS_MEMORY
            | JOB_OBJECT_LIMIT_PRIORITY_CLASS
            | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        info.BasicLimitInformation.ActiveProcessLimit = 1;
        info.BasicLimitInformation.PriorityClass = BELOW_NORMAL_PRIORITY_CLASS;
        info.ProcessMemoryLimit = WORKER_JOB_MEMORY;
        if SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const info).cast(),
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        ) != 0
        {
            AssignProcessToJobObject(job, GetCurrentProcess());
        }
    }
}

#[cfg(all(
    not(any(target_os = "android", target_os = "ios", windows)),
    not(any(target_os = "linux", target_os = "macos", target_os = "freebsd"))
))]
fn restrict_process() {}

/// Closes every file descriptor but standard input, output and error.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "freebsd"))]
fn close_inherited_descriptors() {
    // Linux 5.9 and later in one call (the system call itself: glibc's
    // wrapper needs glibc 2.34).
    #[cfg(target_os = "linux")]
    {
        // Safety: closes descriptors of this process, none of which it
        // uses but 0, 1 and 2.
        if unsafe { libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, 0u32) } == 0 {
            return;
        }
    }
    #[cfg(target_os = "freebsd")]
    {
        // Safety: as above.
        unsafe { libc::closefrom(3) };
        return;
    }
    // Otherwise each, up to the descriptor limit (at most 65,536).
    #[allow(unreachable_code)]
    {
        let mut rlimit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // Safety: fills the struct given.
        let max = if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut rlimit) } == 0 {
            rlimit.rlim_cur.min(65_536 as libc::rlim_t) as libc::c_int
        } else {
            1024
        };
        for fd in 3..max {
            // Safety: as above; closing one not open does nothing.
            unsafe { libc::close(fd) };
        }
    }
}

// ---------------------------------------------------------------------
// The window's side.

/// What came back from the renderer, checked.
#[derive(Debug)]
enum Reply {
    Info(Info),
    Page(Page),
    Error(Problem),
}

/// Reads one reply from `r`, its sizes checked before anything is
/// allocated for them; `None` for anything unexpected (the renderer is
/// then stopped). The first reply may follow up to `MAX_PREAMBLE` bytes
/// of something else (a test harness's output).
fn read_reply(r: &mut impl Read, first: bool) -> Option<Reply> {
    let mut magic = [0u8; 4];
    r.read_exact(&mut magic).ok()?;
    if first {
        let mut skipped = 0;
        while &magic != MAGIC {
            if skipped >= MAX_PREAMBLE {
                return None;
            }
            let mut b = [0u8; 1];
            r.read_exact(&mut b).ok()?;
            magic.rotate_left(1);
            magic[3] = b[0];
            skipped += 1;
        }
    } else if &magic != MAGIC {
        return None;
    }
    let mut tag = [0u8; 1];
    r.read_exact(&mut tag).ok()?;
    match tag[0] {
        b'I' => {
            let count = read_u32(r).ok()? as usize;
            let n = read_u32(r).ok()? as usize;
            if n > MAX_PAGES || n > count {
                return None;
            }
            let mut sizes = Vec::with_capacity(n);
            for _ in 0..n {
                let w = read_f32(r).ok()?;
                let h = read_f32(r).ok()?;
                // As shown: a page whose size is nonsense is a square.
                let sane = |v: f32| {
                    if v.is_finite() && v >= 1.0 {
                        v.min(1.0e6)
                    } else {
                        612.0
                    }
                };
                sizes.push((sane(w), sane(h)));
            }
            Some(Reply::Info(Info { count, sizes }))
        }
        b'P' => {
            let index = read_u32(r).ok()? as usize;
            let width = read_u32(r).ok()?;
            let height = read_u32(r).ok()?;
            if width == 0
                || height == 0
                || width > MAX_SIDE
                || height > MAX_SIDE
                || u64::from(width) * u64::from(height) > MAX_PAGE_PIXELS
            {
                return None;
            }
            let mut rgb = vec![0; width as usize * height as usize * 3];
            r.read_exact(&mut rgb).ok()?;
            Some(Reply::Page(Page {
                index,
                width,
                height,
                rgb,
            }))
        }
        b'E' => {
            let mut code = [0u8; 1];
            r.read_exact(&mut code).ok()?;
            Problem::from_code(code[0]).map(Reply::Error)
        }
        _ => None,
    }
}

/// A request on its way to the renderer.
enum Outgoing {
    /// The PDF to open (shared, not copied: up to `MAX_PDF`).
    Open(Arc<Vec<u8>>),
    Render {
        index: u32,
        width: u32,
    },
}

/// A connection to one renderer (a process, or a thread), which it ends
/// when dropped. Requests are written on a thread of their own, so a
/// renderer that stops reading holds up that thread, never the caller:
/// the caller's wait for the reply (`ask`) still ends on time.
struct Channel {
    requests: SyncSender<Outgoing>,
    replies: Receiver<Reply>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    process: Option<std::process::Child>,
}

impl Channel {
    /// Starts writing requests to `input` on a thread of their own, which
    /// ends when the channel does or the renderer's input closes.
    fn writing(input: impl Write + Send + 'static) -> std::io::Result<SyncSender<Outgoing>> {
        let (tx, rx) = sync_channel::<Outgoing>(1);
        std::thread::Builder::new()
            .name("picacho-pdf-write".into())
            .spawn(move || {
                let mut input = BufWriter::with_capacity(1 << 16, input);
                while let Ok(request) = rx.recv() {
                    let written = match request {
                        Outgoing::Open(bytes) => input
                            .write_all(b"O")
                            .and_then(|()| input.write_all(&(bytes.len() as u64).to_le_bytes()))
                            .and_then(|()| input.write_all(&bytes)),
                        Outgoing::Render { index, width } => input
                            .write_all(b"R")
                            .and_then(|()| input.write_all(&index.to_le_bytes()))
                            .and_then(|()| input.write_all(&width.to_le_bytes())),
                    };
                    if written.and_then(|()| input.flush()).is_err() {
                        return;
                    }
                }
            })?;
        Ok(tx)
    }

    /// Starts reading replies from `output` on a thread of their own.
    fn reading(output: impl Read + Send + 'static) -> std::io::Result<Receiver<Reply>> {
        let (tx, rx) = sync_channel(1);
        std::thread::Builder::new()
            .name("picacho-pdf-read".into())
            .spawn(move || {
                let mut output = BufReader::with_capacity(1 << 16, output);
                let mut first = true;
                while let Some(reply) = read_reply(&mut output, first) {
                    first = false;
                    if tx.send(reply).is_err() {
                        return;
                    }
                }
            })?;
        Ok(rx)
    }

    /// A renderer in a process of its own.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn process() -> std::io::Result<Self> {
        use std::process::Stdio;
        let mut command = std::process::Command::new(std::env::current_exe()?);
        #[cfg(not(test))]
        command.arg(FLAG);
        #[cfg(test)]
        command
            .args([
                "--exact",
                "manage::preview::pdf::tests::preview_child_process",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(tests::TEST_CHILD, "1");
        // No console window (debug builds are console programs).
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt as _;
            command.creation_flags(0x0800_0000);
        }
        let mut process = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let (Some(input), Some(output)) = (process.stdin.take(), process.stdout.take()) else {
            let _ = process.kill();
            let _ = process.wait();
            return Err(std::io::ErrorKind::BrokenPipe.into());
        };
        let pipes = Self::reading(output).and_then(|r| Ok((Self::writing(input)?, r)));
        let (requests, replies) = match pipes {
            Ok(pipes) => pipes,
            Err(e) => {
                let _ = process.kill();
                let _ = process.wait();
                return Err(e);
            }
        };
        Ok(Self {
            requests,
            replies,
            process: Some(process),
        })
    }

    /// A renderer on a thread of its own, at most `MAX_LOCAL` at once.
    fn thread() -> std::io::Result<Self> {
        if LOCAL.fetch_add(1, Ordering::SeqCst) >= MAX_LOCAL {
            LOCAL.fetch_sub(1, Ordering::SeqCst);
            return Err(std::io::ErrorKind::WouldBlock.into());
        }
        let started = (|| {
            let (requests, input) = std::io::pipe()?;
            let (output, replies) = std::io::pipe()?;
            std::thread::Builder::new()
                .name("picacho-pdf".into())
                .stack_size(STACK)
                .spawn(move || {
                    set_limits(LOCAL_STREAM_LIMIT, LOCAL_IMAGE_PIXELS);
                    serve(BufReader::new(requests), BufWriter::new(replies));
                    LOCAL.fetch_sub(1, Ordering::SeqCst);
                })?;
            Ok::<_, std::io::Error>((input, output))
        })();
        let (input, output) = match started {
            Ok(pipes) => pipes,
            Err(e) => {
                LOCAL.fetch_sub(1, Ordering::SeqCst);
                return Err(e);
            }
        };
        Ok(Self {
            replies: Self::reading(output)?,
            requests: Self::writing(input)?,
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            process: None,
        })
    }

    /// A renderer: a process where one can be started, else a thread.
    fn start() -> std::io::Result<Self> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Ok(channel) = Self::process() {
            return Ok(channel);
        }
        Self::thread()
    }

    /// Sends `request` and waits up to `wait` for the reply. (One request
    /// at a time: the writer has written the last one by the time its
    /// reply came, so this doesn't wait to send.)
    fn ask(&mut self, request: Outgoing, wait: Duration) -> Result<Reply, Failure> {
        if self.requests.send(request).is_err() {
            return Err(Failure::Stopped);
        }
        match self.replies.recv_timeout(wait) {
            Ok(reply) => Ok(reply),
            Err(RecvTimeoutError::Timeout) => Err(Failure::Slow),
            Err(RecvTimeoutError::Disconnected) => Err(Failure::Stopped),
        }
    }
}

impl Drop for Channel {
    fn drop(&mut self) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Some(mut process) = self.process.take() {
            let _ = process.kill();
            let _ = process.wait();
        }
        // A thread's renderer ends at its next read, or when its reply
        // can't be written (its reader gone with `replies`).
    }
}

/// A PDF open in a renderer, which is started again when it stops.
pub struct Renderer {
    bytes: Arc<Vec<u8>>,
    channel: Option<Channel>,
    restarts: usize,
}

impl Renderer {
    /// Opens `bytes` (a PDF, at most `MAX_PDF`) in a new renderer.
    pub fn open(bytes: Arc<Vec<u8>>) -> Result<(Self, Info), Failure> {
        if bytes.len() > MAX_PDF {
            return Err(Failure::TooLarge);
        }
        let mut renderer = Self {
            bytes,
            channel: None,
            restarts: 0,
        };
        let info = renderer.connect()?;
        Ok((renderer, info))
    }

    /// Starts a renderer and opens the PDF in it.
    fn connect(&mut self) -> Result<Info, Failure> {
        self.channel = None;
        let mut channel = Channel::start().map_err(|_| Failure::Stopped)?;
        match channel.ask(Outgoing::Open(self.bytes.clone()), OPEN_TIMEOUT)? {
            Reply::Info(info) => {
                self.channel = Some(channel);
                Ok(info)
            }
            Reply::Error(e) => Err(Failure::Said(e)),
            Reply::Page(_) => Err(Failure::Stopped),
        }
    }

    /// Page `index` drawn `width` pixels wide.
    pub fn page(&mut self, index: usize, width: u32) -> Result<Page, Failure> {
        if self.channel.is_none() {
            if self.restarts >= MAX_RESTARTS {
                return Err(Failure::Stopped);
            }
            self.restarts += 1;
            self.connect()?;
        }
        let Some(channel) = self.channel.as_mut() else {
            return Err(Failure::Stopped);
        };
        let request = Outgoing::Render {
            index: index.min(u32::MAX as usize) as u32,
            width,
        };
        match channel.ask(request, PAGE_TIMEOUT) {
            Ok(Reply::Page(page)) if page.index == index => Ok(page),
            Ok(Reply::Error(e)) => Err(Failure::Said(e)),
            Ok(_) => {
                self.channel = None;
                Err(Failure::Stopped)
            }
            Err(e) => {
                // Late or gone: stopped, and started again for the next page.
                self.channel = None;
                Err(e)
            }
        }
    }
}

/// A page asked of a `Service`.
struct Job {
    index: usize,
    width: u32,
    reply: futures::channel::oneshot::Sender<Result<Page, Failure>>,
}

/// A renderer on a thread of its own, drawing the pages asked for, the
/// most recently asked first (those in view), skipping those no longer
/// wanted. It ends, with its renderer, when dropped.
#[derive(Clone)]
pub struct Service {
    jobs: std::sync::mpsc::Sender<Job>,
}

impl Service {
    pub fn start(mut renderer: Renderer) -> std::io::Result<Self> {
        let (jobs, queue) = std::sync::mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("picacho-pdf-pages".into())
            .spawn(move || {
                while let Ok(first) = queue.recv() {
                    let mut pending = vec![first];
                    pending.extend(queue.try_iter());
                    // Newest first; an older request for the same page goes.
                    while let Some(job) = pending.pop() {
                        if job.reply.is_canceled() {
                            continue;
                        }
                        let result = renderer.page(job.index, job.width);
                        let _ = job.reply.send(result);
                        pending.extend(queue.try_iter());
                    }
                }
            })?;
        Ok(Self { jobs })
    }

    /// Page `index`, drawn `width` pixels wide, when it's ready. Dropping
    /// the receiver before then withdraws the request.
    pub fn page(
        &self,
        index: usize,
        width: u32,
    ) -> futures::channel::oneshot::Receiver<Result<Page, Failure>> {
        let (reply, rx) = futures::channel::oneshot::channel();
        // A send fails only once the thread has ended: the receiver then
        // reports the request cancelled.
        let _ = self.jobs.send(Job {
            index,
            width,
            reply,
        });
        rx
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Set when the tests start the renderer's process: the test binary
    /// running only `preview_child_process`.
    pub(crate) const TEST_CHILD: &str = "PICACHO_PREVIEW_CHILD";

    /// The renderer's process, when the tests start it.
    #[test]
    fn preview_child_process() {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if std::env::var_os(TEST_CHILD).is_some() {
            worker_main();
        }
    }

    /// A small PDF of `pages` pages, each `w` × `h` points, with a black
    /// square at its top left.
    pub(crate) fn sample_pdf(pages: usize, w: u32, h: u32) -> Vec<u8> {
        let mut objects: Vec<String> =
            vec!["<< /Type /Catalog /Pages 2 0 R >>".into(), String::new()];
        let content = "0 0 0 rg 0 0 10 10 re f";
        let mut kids = Vec::new();
        for _ in 0..pages {
            let page = objects.len() + 1;
            let stream = page + 1;
            kids.push(format!("{page} 0 R"));
            objects.push(format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] /Contents {stream} 0 R >>"
            ));
            objects.push(format!(
                "<< /Length {} >>\nstream\n{content}\nendstream",
                content.len()
            ));
        }
        objects[1] = format!(
            "<< /Type /Pages /Kids [{}] /Count {pages} >>",
            kids.join(" ")
        );
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = Vec::new();
        for (i, o) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
        }
        let xref = out.len();
        out.extend_from_slice(
            format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
        );
        for o in offsets {
            out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
                objects.len() + 1
            )
            .as_bytes(),
        );
        out
    }

    /// An open request's bytes, as the writer sends them.
    fn open_request(bytes: &[u8]) -> Vec<u8> {
        let mut request = vec![b'O'];
        request.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        request.extend_from_slice(bytes);
        request
    }

    /// The renderer's replies to `requests`, as the window reads them.
    fn served(requests: &[u8]) -> Vec<Reply> {
        let mut out = Vec::new();
        serve(requests, &mut out);
        let mut r = &out[..];
        let mut replies = Vec::new();
        let mut first = true;
        while let Some(reply) = read_reply(&mut r, first) {
            first = false;
            replies.push(reply);
        }
        replies
    }

    fn render_request(index: u32, width: u32) -> Vec<u8> {
        let mut r = vec![b'R'];
        r.extend_from_slice(&index.to_le_bytes());
        r.extend_from_slice(&width.to_le_bytes());
        r
    }

    #[test]
    fn serves_info_then_pages() {
        let mut requests = open_request(&sample_pdf(2, 200, 100));
        requests.extend(render_request(0, 400));
        requests.extend(render_request(5, 400));
        let replies = served(&requests);
        assert_eq!(replies.len(), 3, "{replies:?}");
        let Reply::Info(info) = &replies[0] else {
            panic!("{:?}", replies[0])
        };
        assert_eq!(info.count, 2);
        assert_eq!(info.sizes, [(200.0, 100.0), (200.0, 100.0)]);
        let Reply::Page(page) = &replies[1] else {
            panic!("{:?}", replies[1])
        };
        assert_eq!((page.width, page.height), (400, 200));
        // White, with the black square at the bottom left (PDF's origin).
        assert_eq!(&page.rgb[..3], &[255, 255, 255]);
        let bottom_left = ((page.height - 1) * page.width) as usize * 3;
        assert_eq!(&page.rgb[bottom_left..bottom_left + 3], &[0, 0, 0]);
        assert_eq!(&page.to_bgra()[..4], &[255, 255, 255, 255]);
        assert!(matches!(&replies[2], Reply::Error(Problem::NoSuchPage)));
    }

    #[test]
    fn invalid_pdfs_say_so() {
        let replies = served(&open_request(b"%PDF-1.4 not really"));
        assert!(
            matches!(&replies[..], [Reply::Error(Problem::Invalid)]),
            "{replies:?}"
        );
        // Not a request at all: nothing.
        assert!(served(b"Xjunk").is_empty());
    }

    #[test]
    fn page_sizes_stay_within_limits() {
        assert_eq!(page_pixels((612.0, 792.0), 612), Some((612, 792, 1.0)));
        let (w, h, _) = page_pixels((100.0, 100_000.0), 4000).unwrap();
        assert!(h <= MAX_SIDE && w >= 1);
        let (w, h, _) = page_pixels((10_000.0, 10_000.0), 100_000).unwrap();
        assert!(u64::from(w) * u64::from(h) <= MAX_PAGE_PIXELS);
        assert_eq!(page_pixels((0.0, 10.0), 100), None);
        assert_eq!(page_pixels((f32::NAN, 10.0), 100), None);
        assert_eq!(page_pixels((10.0, f32::INFINITY), 100), None);
    }

    #[test]
    fn replies_are_checked_before_anything_is_allocated() {
        // A page claiming to be larger than any drawn.
        let mut huge = MAGIC.to_vec();
        huge.push(b'P');
        for v in [0u32, 60_000, 60_000] {
            huge.extend_from_slice(&v.to_le_bytes());
        }
        assert!(read_reply(&mut &huge[..], false).is_none());
        // More page sizes than pages, and an overlong error.
        let mut sizes = MAGIC.to_vec();
        sizes.push(b'I');
        sizes.extend_from_slice(&1u32.to_le_bytes());
        sizes.extend_from_slice(&2u32.to_le_bytes());
        assert!(read_reply(&mut &sizes[..], false).is_none());
        let mut error = MAGIC.to_vec();
        error.extend_from_slice(&[b'E', 99]);
        assert!(read_reply(&mut &error[..], false).is_none());
        // Something before the first reply is skipped; before a later one, not.
        let mut noisy = b"running 1 test\n".to_vec();
        noisy.extend_from_slice(MAGIC);
        noisy.extend_from_slice(&[b'E', Problem::Encrypted.code()]);
        assert!(matches!(
            read_reply(&mut &noisy[..], true),
            Some(Reply::Error(Problem::Encrypted))
        ));
        assert!(read_reply(&mut &noisy[..], false).is_none());
        // An open request larger than any PDF previewed is refused unread.
        let mut open = vec![b'O'];
        open.extend_from_slice(&u64::MAX.to_le_bytes());
        assert!(read_request(&mut &open[..]).is_err());
    }

    #[test]
    fn a_renderer_draws_pages_and_refuses_what_isnt_a_pdf() {
        let (mut renderer, info) = Renderer::open(Arc::new(sample_pdf(3, 300, 300))).unwrap();
        assert_eq!(info.count, 3);
        let page = renderer.page(2, 150).unwrap();
        assert_eq!((page.index, page.width, page.height), (2, 150, 150));
        assert!(matches!(
            renderer.page(9, 150),
            Err(Failure::Said(Problem::NoSuchPage))
        ));
        assert!(matches!(
            Renderer::open(Arc::new(b"nope".to_vec())),
            Err(Failure::Said(Problem::Invalid))
        ));
    }

    #[test]
    fn a_renderer_thread_is_used_where_no_process_is() {
        let mut channel = Channel::thread().unwrap();
        let reply = channel
            .ask(
                Outgoing::Open(Arc::new(sample_pdf(1, 100, 100))),
                OPEN_TIMEOUT,
            )
            .unwrap();
        assert!(matches!(reply, Reply::Info(Info { count: 1, .. })));
        let reply = channel
            .ask(
                Outgoing::Render {
                    index: 0,
                    width: 50,
                },
                PAGE_TIMEOUT,
            )
            .unwrap();
        assert!(matches!(reply, Reply::Page(Page { width: 50, .. })));
    }

    /// A renderer that never reads what it's sent (stuck) doesn't hold up
    /// the caller past its wait: the writing waits on a thread of its own.
    #[test]
    fn a_renderer_that_stops_reading_doesnt_hold_up_the_caller() {
        let (unread, input) = std::io::pipe().unwrap();
        let (output, _silent) = std::io::pipe().unwrap();
        let mut channel = Channel {
            requests: Channel::writing(input).unwrap(),
            replies: Channel::reading(output).unwrap(),
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            process: None,
        };
        let started = std::time::Instant::now();
        let big = Arc::new(vec![0u8; 8 << 20]);
        assert_eq!(
            channel
                .ask(Outgoing::Open(big), Duration::from_millis(200))
                .err(),
            Some(Failure::Slow)
        );
        assert!(started.elapsed() < Duration::from_secs(5));
        drop(channel);
        // The writer ends once the pipe closes.
        drop(unread);
    }

    #[test]
    fn the_service_answers_pages_asked_for() {
        let (renderer, _) = Renderer::open(Arc::new(sample_pdf(2, 100, 200))).unwrap();
        let service = Service::start(renderer).unwrap();
        let first = service.page(0, 100);
        let withdrawn = service.page(1, 100);
        drop(withdrawn);
        let page = futures::executor::block_on(first).unwrap().unwrap();
        assert_eq!((page.width, page.height), (100, 200));
    }

    /// The process can't open files: its file descriptor limit is 0.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_process_is_restricted() {
        // Run in a child of its own (the restrictions are for the process).
        if let Some(fd) = std::env::var_os("PICACHO_PREVIEW_RESTRICT") {
            // A descriptor inherited without close-on-exec: closed.
            let fd: libc::c_int = fd.to_string_lossy().parse().unwrap();
            // Safety: asks about a descriptor of this process.
            assert!(unsafe { libc::fcntl(fd, libc::F_GETFD) } >= 0);
            restrict_process();
            assert!(unsafe { libc::fcntl(fd, libc::F_GETFD) } < 0);
            assert!(std::fs::File::open("/etc/hostname").is_err());
            assert!(std::net::TcpListener::bind("127.0.0.1:0").is_err());
            // Threads still start (the renderer runs on one).
            assert!(std::thread::spawn(|| 1).join().is_ok());
            return;
        }
        // A file left open across exec, as a C library might.
        let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
        let fd = std::os::fd::AsRawFd::as_raw_fd(&file);
        // Safety: clears close-on-exec on a descriptor this test owns.
        unsafe { libc::fcntl(fd, libc::F_SETFD, 0) };
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "manage::preview::pdf::tests::the_process_is_restricted",
                "--test-threads=1",
            ])
            .env("PICACHO_PREVIEW_RESTRICT", fd.to_string())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
        drop(file);
    }
}
