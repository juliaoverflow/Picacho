//! Every subresource, including CSS imports/fonts/backgrounds, crosses this boundary.
//! No cookie jar, mailbox credentials, referrer, filesystem access or script runtime.
use crate::manage::model::InlineParts;
use crate::manage::spy_pixels::{Tracker, TrackerPolicy};
use blitz_traits::{
    navigation::{NavigationOptions, NavigationProvider},
    net::{Bytes, NetHandler, NetProvider, Request},
};
use std::{
    io::Read,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        mpsc,
    },
    time::Duration,
};

/// The most one resource may be.
const MAX_BYTES: u64 = 8 * 1024 * 1024;
/// The most an email may fetch: requests (a long newsletter has a hundred
/// images or more), and bytes in all.
const MAX_REQUESTS: usize = 400;
const MAX_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
/// The most redirects one fetch follows.
const MAX_REDIRECTS: usize = 5;
/// Resources fetched at once, as browsers fetch about six from a server:
/// one at a time, a newsletter's images came in one by one, each slow
/// server holding up all the rest.
const FETCHERS: usize = 6;
/// What the fetches say they are and accept. A generic name: the app, not
/// the person reading.
const USER_AGENT: &str = concat!(
    "Mozilla/5.0 (compatible; Picacho/",
    env!("CARGO_PKG_VERSION"),
    ")"
);
const ACCEPT: &str = "image/webp,image/png,image/jpeg,image/gif,image/svg+xml,text/css,font/woff2,font/woff,*/*;q=0.5";
/// The most pixels one image may have once decoded, and all of an email's
/// together. Images are decoded whole (4 bytes a pixel) and kept while the
/// email is open; a small, very compressible file (a PNG of one color) can
/// stand for a gigabyte of them, so a sender, with inline images even while
/// remote content is blocked, could otherwise run the app out of memory.
const MAX_IMAGE_PIXELS: u64 = 40_000_000;
const MAX_TOTAL_PIXELS: u64 = super::svg_guard::MAX_TOTAL_PIXELS;
type Fetch = (Request, Box<dyn NetHandler>);

/// What of `bytes` may be handed over, if anything: CSS and fonts as they
/// are; an SVG as `svg_guard::resource` lets it through (inflated if gzip,
/// refused if it names a file or a remote picture, which Blitz's SVG
/// parser would load past this provider); a raster image within the limits
/// above, its pixels then counted in `used`. Only the image's header is read.
fn admit<'a>(bytes: &'a [u8], used: &AtomicU64) -> Option<std::borrow::Cow<'a, [u8]>> {
    if !font_safe(bytes) {
        return None;
    }
    let bytes = super::svg_guard::resource(bytes, used)?;
    let Some((format, width, height)) = raster_size(&bytes) else {
        return Some(bytes);
    };
    let pixels = u64::from(width) * u64::from(height);
    if pixels > MAX_IMAGE_PIXELS {
        return None;
    }
    // Counted as handed over: a picture scaled down takes only its share.
    let (bytes, pixels) = match scaled_down(&bytes, format, width, height) {
        Some((smaller, w, h)) => (smaller.into(), u64::from(w) * u64::from(h)),
        None => (bytes, pixels),
    };
    let before = used.fetch_add(pixels, Ordering::AcqRel);
    if before + pixels > MAX_TOTAL_PIXELS {
        used.fetch_sub(pixels, Ordering::AcqRel);
        return None;
    }
    Some(bytes)
}

/// A raster image's format and size, from its header alone.
fn raster_size(bytes: &[u8]) -> Option<(image::ImageFormat, u32, u32)> {
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let format = reader.format()?;
    let (width, height) = reader.into_dimensions().ok()?;
    Some((format, width, height))
}

/// The widest a raster image is handed over, in pixels: about twice the
/// widest the reader shows an email on this kind of device, at its scale.
/// Blitz decodes and keeps every image whole (4 bytes a pixel) while the
/// email is open; a newsletter's 6000-pixel-wide photo, shown a few hundred
/// pixels wide, held a hundred megabytes. A wider one is scaled down to
/// this first, its proportions kept: shown at the reader's width as before
/// (`max-width: 100%`), with no detail the screen could show lost.
const MAX_IMAGE_WIDTH: u32 = if cfg!(any(target_os = "android", target_os = "ios")) {
    1600
} else {
    2560
};

/// `bytes`, an image of `format` `width` by `height`, scaled down to
/// `MAX_IMAGE_WIDTH` wide and encoded again (JPEG stays JPEG; anything
/// else becomes PNG, keeping its transparency), with its new size; `None`
/// when it is no wider, can't be decoded, or is a GIF (which may move).
fn scaled_down(
    bytes: &[u8],
    format: image::ImageFormat,
    width: u32,
    height: u32,
) -> Option<(Vec<u8>, u32, u32)> {
    if width <= MAX_IMAGE_WIDTH || format == image::ImageFormat::Gif {
        return None;
    }
    let h =
        ((u64::from(height) * u64::from(MAX_IMAGE_WIDTH)).div_ceil(u64::from(width))).max(1) as u32;
    let decoded = image::load_from_memory_with_format(bytes, format).ok()?;
    let smaller = decoded.resize_exact(MAX_IMAGE_WIDTH, h, image::imageops::FilterType::Triangle);
    drop(decoded);
    let mut out = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut out);
    if format == image::ImageFormat::Jpeg {
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, 90)
            .encode_image(&smaller.into_rgb8())
            .ok()?;
    } else {
        let encoder = image::codecs::png::PngEncoder::new_with_quality(
            &mut cursor,
            image::codecs::png::CompressionType::Fast,
            image::codecs::png::FilterType::Adaptive,
        );
        smaller.write_with_encoder(encoder).ok()?;
    }
    Some((out, MAX_IMAGE_WIDTH, h))
}

/// `bytes` as `admit` hands them over once more, its pixels counted the
/// first time: the same picture scaled down the same way, if it was.
fn readmit(bytes: &[u8]) -> Option<Vec<u8>> {
    let bytes = super::svg_guard::resource(bytes, &AtomicU64::new(0))?;
    Some(
        raster_size(&bytes)
            .and_then(|(format, w, h)| scaled_down(&bytes, format, w, h))
            .map_or_else(|| bytes.into_owned(), |(smaller, _, _)| smaller),
    )
}

/// The most a web font may say it inflates to (all its tables).
const MAX_FONT_BYTES: u64 = 32 * 1024 * 1024;

/// Whether a font Blitz would decode is within bounds: WOFF's decoder
/// allocates each table at the size its header claims (up to 4 GiB) and
/// inflates into it, so a font of a few hundred bytes, inline in an email
/// with remote content blocked, could abort the app out of memory. A WOFF
/// font is let through only if its tables lie inside the file and claim
/// no more than `MAX_FONT_BYTES` in all; a WOFF2 one if its whole font
/// does. Anything else isn't a WOFF font, and is as it was.
fn font_safe(bytes: &[u8]) -> bool {
    let be32 = |at: usize| -> Option<u64> {
        bytes
            .get(at..at + 4)
            .map(|b| u64::from(u32::from_be_bytes([b[0], b[1], b[2], b[3]])))
    };
    let be16 = |at: usize| -> Option<usize> {
        bytes
            .get(at..at + 2)
            .map(|b| usize::from(u16::from_be_bytes([b[0], b[1]])))
    };
    if bytes.starts_with(b"wOF2") {
        return be32(16).is_some_and(|total| total <= MAX_FONT_BYTES);
    }
    if !bytes.starts_with(b"wOFF") {
        return true;
    }
    // WOFF 1.0 §3–§4: a 44-byte header, then 20 bytes a table.
    let check = || -> Option<bool> {
        let tables = be16(12)?;
        let total_sfnt = be32(16)?;
        let meta_orig = be32(32)?;
        if total_sfnt > MAX_FONT_BYTES || meta_orig > MAX_FONT_BYTES {
            return Some(false);
        }
        let len = bytes.len() as u64;
        let mut claimed = 0u64;
        for t in 0..tables {
            let entry = 44 + t * 20;
            let (offset, compressed, original) =
                (be32(entry + 4)?, be32(entry + 8)?, be32(entry + 12)?);
            claimed += original;
            if compressed > original || offset + compressed > len || claimed > MAX_FONT_BYTES {
                return Some(false);
            }
        }
        Some(true)
    };
    check().unwrap_or(false)
}

/// The most distinct tracker addresses told apart in an email's count;
/// past it, each blocked one is counted without being remembered.
const MAX_DISTINCT_TRACKERS: usize = 1024;
/// The most requests held while the email's markup is looked over for
/// tracking pixels (see `Resources::hold`); past it they are refused.
const MAX_HELD: usize = 4096;

/// The trackers an email asked for and didn't get (see `Tally`), for the
/// reader's indicator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockedTrackers {
    /// Distinct tracker addresses not loaded.
    pub count: usize,
    /// The known services among them (`manage::spy_pixels`), by name,
    /// sorted; the rest are pixels made to go unseen, sites the person
    /// blocked (`listed`) or addresses naming them (`identifying`).
    pub providers: Vec<&'static str>,
    /// Whether any was on a site the person blocked.
    pub listed: bool,
    /// Whether any carried one of the person's own addresses.
    pub identifying: bool,
}

/// The trackers not loaded for one email, counted once per address, from
/// its document thread and its fetchers (a redirect to a tracker).
#[derive(Default)]
pub struct Tally {
    /// Bumped with each new one, so the document thread can tell a change
    /// without locking.
    revision: AtomicU64,
    inner: Mutex<TallyInner>,
}
#[derive(Default)]
struct TallyInner {
    seen: std::collections::HashSet<u64>,
    /// Counted past `MAX_DISTINCT_TRACKERS`.
    overflow: usize,
    providers: std::collections::BTreeSet<&'static str>,
    listed: bool,
    identifying: bool,
}
impl Tally {
    /// Counts `url`, a tracker for `why` (`None`: an unseen pixel), unless
    /// it was counted already.
    pub fn add(&self, url: &str, why: Option<Tracker>) {
        use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
        let hash = BuildHasherDefault::<DefaultHasher>::default().hash_one(url);
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.seen.contains(&hash) {
            return;
        }
        if inner.seen.len() < MAX_DISTINCT_TRACKERS {
            inner.seen.insert(hash);
        } else {
            inner.overflow = inner.overflow.saturating_add(1);
        }
        match why {
            Some(Tracker::Known(provider)) => {
                inner.providers.insert(provider);
            }
            Some(Tracker::Listed) => inner.listed = true,
            Some(Tracker::Identifying) => inner.identifying = true,
            None => {}
        }
        drop(inner);
        self.revision.fetch_add(1, Ordering::AcqRel);
    }
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }
    pub fn report(&self) -> BlockedTrackers {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        BlockedTrackers {
            count: inner.seen.len().saturating_add(inner.overflow),
            providers: inner.providers.iter().copied().collect(),
            listed: inner.listed,
            identifying: inner.identifying,
        }
    }
}

pub struct Resources {
    blocked: bool,
    /// What isn't loaded, remote content allowed or not (the known
    /// services, the person's list, addresses naming them).
    policy: Arc<TrackerPolicy>,
    /// Open-tracking pixels asked for and not loaded, whether remote
    /// content is allowed or not.
    trackers: Arc<Tally>,
    /// Remote requests made while the email is parsed, held until its
    /// markup has been looked over for tracking pixels (`hold`, `release`):
    /// Blitz asks for each `<img>` as it parses it, before its size and
    /// visibility can be read.
    held: Mutex<Option<Vec<Fetch>>>,
    /// The addresses of the email's images made to go unseen (1×1, or
    /// hidden for good), set by `release`: never loaded.
    beacons: OnceLock<std::collections::HashSet<String>>,
    /// The message's own parts, for `cid:` addresses. Local, so shown
    /// even while remote content is blocked.
    inline: Arc<InlineParts>,
    changed: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
    count: AtomicUsize,
    /// Remote fetches asked for and not yet handed over. While none are,
    /// nothing changes the document but its own thread, which can then
    /// sleep until told to do something (see `worker::run`).
    pending: Arc<AtomicUsize>,
    /// The fetcher threads' queue, started by the email's first remote
    /// request. Most emails make none (remote content is blocked by
    /// default), and starting them costs threads and an HTTP client (some
    /// 6 ms, and a runtime thread of the client's own) for every email opened.
    fetcher: OnceLock<mpsc::Sender<Fetch>>,
    /// Bytes fetched so far (see `MAX_TOTAL_BYTES`).
    fetched: Arc<AtomicU64>,
    /// Hashes of the local (`data:`, `cid:`) addresses served, so that one
    /// asking for a relayout (see `local_served`) does so once: a broken one,
    /// never cached, is asked for again by every layout. With whether it
    /// was let through (see `admit`), so asking again neither counts its
    /// pixels twice nor lets through one refused.
    served: Mutex<std::collections::HashMap<u64, bool>>,
    /// Decoded image pixels handed over so far (see `admit`), the
    /// pictures inside the email's own `<svg>` elements' too.
    pixels: Arc<AtomicU64>,
    /// Whose network remote content is fetched by (`proxy::Route`): the
    /// account of the message, as its document thread was started with.
    route: crate::sync::proxy::Route,
}
impl Resources {
    /// The count of decoded image pixels handed over so far, shared.
    pub fn pixels(&self) -> Arc<AtomicU64> {
        self.pixels.clone()
    }
    /// The count of trackers not loaded, shared.
    pub fn trackers(&self) -> Arc<Tally> {
        self.trackers.clone()
    }
    /// Holds remote requests from now until `release`.
    pub fn hold(&self) {
        *self.held.lock().unwrap_or_else(|e| e.into_inner()) = Some(Vec::new());
    }
    /// Takes `beacons` (addresses as Blitz resolves them) as the email's
    /// tracking pixels, and lets the requests held go on: theirs refused
    /// and counted, the others fetched or refused as remote content is.
    pub fn release(&self, beacons: std::collections::HashSet<String>) {
        let _ = self.beacons.set(beacons);
        let held = self
            .held
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
            .unwrap_or_default();
        for (request, handler) in held {
            self.remote(request, handler);
        }
    }
    /// Whether `url` is a tracker: for the policy's reason
    /// (`Some(Some(why))`) or one of the email's unseen pixels (`Some(None)`).
    fn tracker(&self, url: &url::Url) -> Option<Option<Tracker>> {
        if let Some(why) = self.policy.classify(url) {
            return Some(Some(why));
        }
        self.beacons
            .get()
            .is_some_and(|beacons| beacons.contains(url.as_str()))
            .then_some(None)
    }
    /// A request for anything but the email's own parts: held while the
    /// markup is looked over, refused (and counted) if a tracker's, fetched
    /// if remote content is allowed and the email's limits leave room.
    fn remote(&self, request: Request, handler: Box<dyn NetHandler>) {
        if self.cancelled.load(Ordering::Relaxed) {
            return;
        }
        let (request, handler) = {
            let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
            match held.as_mut() {
                Some(held) if held.len() < MAX_HELD => {
                    held.push((request, handler));
                    return;
                }
                Some(_) => {
                    drop(held);
                    handler.bytes(request.url.to_string(), Bytes::new());
                    return;
                }
                None => (request, handler),
            }
        };
        let url = request.url.to_string();
        if remote_url(&request.url)
            && let Some(why) = self.tracker(&request.url)
        {
            self.trackers.add(&url, why);
            handler.bytes(url, Bytes::new());
        } else if !self.blocked
            && fetchable(&request.url)
            && request.method == blitz_traits::net::Method::GET
            && self.count.fetch_add(1, Ordering::Relaxed) < MAX_REQUESTS
        {
            self.pending.fetch_add(1, Ordering::AcqRel);
            if self.fetcher().send((request, handler)).is_err() {
                self.pending.fetch_sub(1, Ordering::AcqRel);
            }
        } else {
            // Complete refused resources, so Blitz never waits forever on a stylesheet.
            handler.bytes(url, Bytes::new());
        }
    }
    pub fn new(
        blocked: bool,
        policy: Arc<TrackerPolicy>,
        inline: Arc<InlineParts>,
        changed: Arc<AtomicBool>,
        cancelled: Arc<AtomicBool>,
        pending: Arc<AtomicUsize>,
    ) -> Self {
        Self {
            blocked,
            policy,
            trackers: Arc::default(),
            held: Mutex::new(None),
            beacons: OnceLock::new(),
            inline,
            changed,
            cancelled,
            count: AtomicUsize::new(0),
            pending,
            fetcher: OnceLock::new(),
            fetched: Arc::default(),
            served: Mutex::default(),
            pixels: Arc::default(),
            route: crate::sync::proxy::Route::ambient(),
        }
    }
    /// A local resource's bytes as handed over: as they are, or none when
    /// `admit` refuses them. Requested during layout (a CSS background), it
    /// arrives as a message that only the next layout takes in: ask for
    /// one, the first time.
    fn local_served(&self, url: &str, bytes: &[u8]) -> Vec<u8> {
        use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
        let hash = BuildHasherDefault::<DefaultHasher>::default().hash_one(url);
        let mut served = self.served.lock().unwrap_or_else(|e| e.into_inner());
        match served.get(&hash) {
            // Let through before (its pixels counted then): as handed over then.
            // Its pixels were counted then: not again.
            Some(true) => readmit(bytes).unwrap_or_default(),
            Some(false) => Vec::new(),
            None => {
                // Each local one counts towards `MAX_REQUESTS` as remote
                // ones do (asked for again, it isn't counted again): with
                // remote content blocked, `cid:` and `data:` resources
                // were otherwise unlimited.
                let within = self.count.fetch_add(1, Ordering::Relaxed) < MAX_REQUESTS;
                let admitted = within
                    .then(|| admit(bytes, &self.pixels).map(|b| b.into_owned()))
                    .flatten();
                served.insert(hash, admitted.is_some());
                self.changed.store(true, Ordering::Release);
                admitted.unwrap_or_default()
            }
        }
    }
    /// The fetchers' queue, started now if it isn't yet: `FETCHERS` threads
    /// per document sharing one HTTP client, bounded concurrency, no work on
    /// the UI thread.
    fn fetcher(&self) -> &mpsc::Sender<Fetch> {
        self.fetcher.get_or_init(|| {
            let (tx, rx) = mpsc::channel::<Fetch>();
            let rx = Arc::new(Mutex::new(rx));
            let (proxies, client) = shared_client(&self.route);
            for _ in 0..FETCHERS {
                let (rx, client, proxies) = (rx.clone(), client.clone(), proxies.clone());
                let shared = Shared {
                    stopped: self.cancelled.clone(),
                    changed: self.changed.clone(),
                    fetched: self.fetched.clone(),
                    pending: self.pending.clone(),
                    pixels: self.pixels.clone(),
                    trackers: self.trackers.clone(),
                    policy: self.policy.clone(),
                };
                let _ = std::thread::Builder::new()
                    .name("picacho-fetch".into())
                    .spawn(move || fetch_all(&rx, client.as_ref(), &proxies, &shared));
            }
            tx
        })
    }
}
/// The most routes (accounts' networks) whose fetches' clients are kept.
const MAX_SHARED_CLIENTS: usize = 16;
/// The HTTP client and proxies every email's fetches share, one per route
/// (the account's network: a connection kept by one account's fetches is
/// never another's). Each email made its own before: a blocking client is
/// a runtime thread and connection pool of its own, one more for each
/// email opened with remote content allowed. Each email still keeps to its
/// own limits (`Shared`).
fn shared_client(
    route: &crate::sync::proxy::Route,
) -> (Arc<Proxies>, Option<reqwest::blocking::Client>) {
    type Kept = (
        crate::sync::proxy::Route,
        u64,
        Arc<Proxies>,
        Option<reqwest::blocking::Client>,
    );
    static SHARED: Mutex<Vec<Kept>> = Mutex::new(Vec::new());
    // Made again once the trust settings change: a client trusts the
    // authorities trusted when it was built.
    let generation = crate::sync::trust::generation();
    let mut shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    shared.retain(|(_, built, ..)| *built == generation);
    if let Some((_, _, proxies, client)) = shared.iter().find(|(r, ..)| r == route) {
        return (proxies.clone(), client.clone());
    }
    let proxies = Arc::new(Proxies::live(route.clone()));
    let client = client(&proxies);
    if shared.len() >= MAX_SHARED_CLIENTS {
        shared.remove(0);
    }
    shared.push((route.clone(), generation, proxies.clone(), client.clone()));
    (proxies, client)
}
fn client(proxies: &Arc<Proxies>) -> Option<reqwest::blocking::Client> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::ACCEPT,
        reqwest::header::HeaderValue::from_static(ACCEPT),
    );
    crate::sync::proxy::http_client_for(proxies.route.clone())
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .referer(false)
        .user_agent(USER_AGENT)
        .default_headers(headers)
        .timeout(Duration::from_secs(8))
        // Names that lead to this computer or its network aren't fetched.
        .dns_resolver(Arc::new(PublicOnly(proxies.clone())))
        // Redirects are followed by `fetch`, which checks each against the
        // email's own tracker policy as well as `Proxies::admits`: the
        // client is shared by every email (and their policies).
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .ok()
}
/// What the fetcher threads share with their document.
struct Shared {
    stopped: Arc<AtomicBool>,
    changed: Arc<AtomicBool>,
    fetched: Arc<AtomicU64>,
    pending: Arc<AtomicUsize>,
    pixels: Arc<AtomicU64>,
    trackers: Arc<Tally>,
    policy: Arc<TrackerPolicy>,
}
/// `url`, following up to `MAX_REDIRECTS` redirects: one leading to a
/// tracker (counted) or past `Proxies::admits` ends it with nothing, as
/// does one without a place to go.
fn fetch(
    client: &reqwest::blocking::Client,
    proxies: &Proxies,
    shared: &Shared,
    url: &url::Url,
) -> Option<reqwest::blocking::Response> {
    let mut url = url.clone();
    for _ in 0..=MAX_REDIRECTS {
        let response = client.get(url.clone()).send().ok()?;
        if !response.status().is_redirection() {
            return Some(response);
        }
        // Its body is no image, whatever happens next.
        let target = response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|l| l.to_str().ok())
            .and_then(|l| url.join(l).ok())?;
        if remote_url(&target)
            && let Some(why) = shared.policy.classify(&target)
        {
            shared.trackers.add(target.as_str(), Some(why));
            return None;
        }
        if !proxies.admits(&target) {
            return None;
        }
        url = target;
    }
    None
}
/// Fetches what the document asks for until it is dropped or cancelled.
fn fetch_all(
    rx: &Mutex<mpsc::Receiver<Fetch>>,
    client: Option<&reqwest::blocking::Client>,
    proxies: &Proxies,
    shared: &Shared,
) {
    let Shared {
        stopped,
        changed,
        fetched,
        pending,
        pixels,
        ..
    } = shared;
    loop {
        // One waits on the queue at a time; the others are fetching.
        let next = rx.lock().unwrap_or_else(|e| e.into_inner()).recv();
        let Ok((request, handler)) = next else {
            break;
        };
        if stopped.load(Ordering::Relaxed) {
            break;
        }
        let result = client
            .filter(|_| proxies.admits(&request.url))
            .and_then(|client| {
                // This fetch's share of the email's budget, taken before it
                // starts so fetches at once can't spend the same bytes; what it
                // doesn't use is given back.
                let limit = reserve(fetched)?;
                let mut used = 0;
                let result = (|| {
                    let mut response = fetch(client, proxies, shared, &request.url)?
                        .error_for_status()
                        .ok()?;
                    if response.content_length().is_some_and(|n| n > limit) {
                        return None;
                    }
                    let resolved = response.url().to_string();
                    let mut bytes = Vec::new();
                    response
                        .by_ref()
                        .take(limit + 1)
                        .read_to_end(&mut bytes)
                        .ok()?;
                    used = (bytes.len() as u64).min(limit);
                    if bytes.len() as u64 > limit {
                        return None;
                    }
                    // As fetched, unless `admit` hands over something else (an
                    // SVGZ inflated): no copy of every image.
                    let replaced = match admit(&bytes, pixels)? {
                        std::borrow::Cow::Borrowed(_) => None,
                        std::borrow::Cow::Owned(other) => Some(other),
                    };
                    Some((resolved, replaced.unwrap_or(bytes)))
                })();
                fetched.fetch_sub(limit - used, Ordering::AcqRel);
                result
            });
        if stopped.load(Ordering::Relaxed) {
            break;
        }
        let (url, bytes) = result.unwrap_or_else(|| (request.url.to_string(), Vec::new()));
        handler.bytes(url, Bytes::from(bytes));
        changed.store(true, Ordering::Release);
        // After `changed`: a document thread that sees none pending also
        // sees the change.
        pending.fetch_sub(1, Ordering::AcqRel);
    }
}
/// Takes up to `MAX_BYTES` of what is left of `MAX_TOTAL_BYTES`; `None`
/// when nothing is.
fn reserve(fetched: &AtomicU64) -> Option<u64> {
    let mut limit = 0;
    fetched
        .try_update(Ordering::AcqRel, Ordering::Acquire, |spent| {
            limit = MAX_BYTES.min(MAX_TOTAL_BYTES.saturating_sub(spent));
            (limit > 0).then_some(spent + limit)
        })
        .ok()?;
    Some(limit)
}
pub fn remote_url(url: &url::Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url.username().is_empty()
        && url.password().is_none()
}

/// Whether an email may load `url`: a remote address that isn't an IP
/// address of this computer or its local network. An email's images are
/// requests the reader never chose; pointed at a router's or a local
/// service's address, they could reach it (and change its settings by a
/// GET) from inside the network. Names are checked as they are looked up
/// (`PublicOnly`).
fn fetchable(url: &url::Url) -> bool {
    remote_url(url)
        && match url.host() {
            Some(url::Host::Ipv4(ip)) => allowed_ip(ip.into()),
            Some(url::Host::Ipv6(ip)) => allowed_ip(ip.into()),
            Some(url::Host::Domain(_)) => true,
            None => false,
        }
}

/// See `public_ip`; tests fetch from servers of their own on this computer.
fn allowed_ip(ip: std::net::IpAddr) -> bool {
    cfg!(test) || public_ip(ip)
}

use crate::sync::public_net::public_ip;

/// The proxies the fetches go through: Settings → Network's, as they are
/// when asked (the system's, by default: `HTTP_PROXY` and the like, or
/// macOS's and Windows' settings), or in tests a fixed set.
struct Proxies {
    /// A matcher and its proxies' names (lowercase), instead of the
    /// settings in effect.
    fixed: Option<(
        hyper_util::client::proxy::matcher::Matcher,
        std::collections::HashSet<String>,
    )>,
    /// Whose settings, when live: the message's account's.
    route: crate::sync::proxy::Route,
}
impl Proxies {
    fn live(route: crate::sync::proxy::Route) -> Self {
        Self { fixed: None, route }
    }
    #[cfg(test)]
    fn with(matcher: hyper_util::client::proxy::matcher::Matcher) -> Self {
        let hosts = ["http://example.com/", "https://example.com/"]
            .into_iter()
            .filter_map(|u| matcher.intercept(&http::Uri::from_static(u)))
            .filter_map(|i| {
                i.uri()
                    .host()
                    .map(|h| h.trim_matches(['[', ']']).to_ascii_lowercase())
            })
            .collect();
        Self {
            fixed: Some((matcher, hosts)),
            route: crate::sync::proxy::Route::default(),
        }
    }
    /// Whether `name` is a proxy's own (which may be on the local network).
    fn is_proxy(&self, name: &str) -> bool {
        match &self.fixed {
            Some((_, hosts)) => hosts.contains(&name.to_ascii_lowercase()),
            None => crate::sync::proxy::is_proxy_host(name),
        }
    }
    /// Whether `url` goes through a proxy rather than straight to its server.
    fn routes(&self, url: &url::Url) -> bool {
        match &self.fixed {
            Some((matcher, _)) => url
                .as_str()
                .parse::<http::Uri>()
                .is_ok_and(|uri| matcher.intercept(&uri).is_some()),
            None => crate::sync::proxy::intercepts_for(&self.route, url),
        }
    }
    /// Whether an email may load `url` (see `fetchable`). Straight to its
    /// server, the name is checked as it connects (`PublicOnly`). Through a
    /// proxy, which looks the name up itself, nothing here can say where
    /// the request goes: it is refused, unless the proxy is declared to
    /// refuse this computer and its network itself (in Settings or the
    /// environment, `public_net::proxy_filters_egress`); even then, a name
    /// that leads inside here is refused before the proxy is asked.
    fn admits(&self, url: &url::Url) -> bool {
        self.admits_with(
            url,
            crate::sync::public_net::proxy_filters_egress_for(&self.route),
        )
    }
    fn admits_with(&self, url: &url::Url, filtered: bool) -> bool {
        if !fetchable(url) {
            return false;
        }
        let name = match url.host() {
            Some(url::Host::Domain(name)) => Some(name),
            _ => None,
        };
        // The proxy itself, at any port: `PublicOnly` lets its name reach
        // the local network (to connect through it), and a proxy on this
        // computer or the network is usually left out of the proxying.
        if name.is_some_and(|name| self.is_proxy(name)) {
            return false;
        }
        if !self.routes(url) {
            // Straight there: `PublicOnly` checks the name as it connects.
            return true;
        }
        if !filtered {
            return false;
        }
        let Some(name) = name else {
            // An address, public (`fetchable`): the proxy goes there.
            return true;
        };
        // Names aren't looked up here through Tor, which refuses the local
        // network itself.
        if self.fixed.is_none() && crate::sync::proxy::filters_egress_for(&self.route) {
            return true;
        }
        // Nor for this route while another goes through Tor (work said to
        // be no account's might be that one's): nothing here can tell.
        if self.fixed.is_none() && !crate::sync::proxy::local_dns_allowed_for(&self.route) {
            return false;
        }
        use std::net::ToSocketAddrs as _;
        match (name, 0).to_socket_addrs() {
            // Every address: with a public one and a private one, the
            // proxy may well connect to the private one.
            Ok(mut found) => found.all(|a| allowed_ip(a.ip())),
            // Only the proxy can look it up; it refuses what's inside.
            Err(_) => true,
        }
    }
}

/// Looks names up as the system does, keeping only addresses on the
/// internet (`allowed_ip`): a name of the sender's that leads to this
/// computer or its network fails as if it didn't exist. The proxies' own
/// names (`Proxies::hosts`) are looked up as they are.
struct PublicOnly(Arc<Proxies>);
impl reqwest::dns::Resolve for PublicOnly {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        let proxy = self.0.is_proxy(&host);
        Box::pin(async move {
            use std::net::ToSocketAddrs as _;
            let found = tokio::task::spawn_blocking(move || {
                (host.as_str(), 0)
                    .to_socket_addrs()
                    .map(Iterator::collect::<Vec<_>>)
            })
            .await??;
            let public: Vec<std::net::SocketAddr> = found
                .into_iter()
                .filter(|a| proxy || allowed_ip(a.ip()))
                .collect();
            if public.is_empty() {
                return Err("The address leads to a local network.".into());
            }
            Ok(Box::new(public.into_iter()) as reqwest::dns::Addrs)
        })
    }
}
impl NetProvider for Resources {
    fn fetch(&self, _: usize, request: Request, handler: Box<dyn NetHandler>) {
        if self.cancelled.load(Ordering::Relaxed) {
            return;
        }
        let url = request.url.to_string();
        if url.starts_with("data:") && url.len() as u64 <= MAX_BYTES {
            let bytes = data_url::DataUrl::process(&url)
                .ok()
                .and_then(|data| data.decode_to_vec().ok())
                .map(|(bytes, _)| bytes)
                .unwrap_or_default();
            let bytes = self.local_served(&url, &bytes);
            handler.bytes(url, Bytes::from(bytes));
        } else if let Some(part) = self.inline.at_location(&url) {
            // A part sent with the message at that address (MHTML's
            // Content-Location): its own copy, nothing fetched.
            let bytes = self.local_served(&url, &part);
            handler.bytes(url, Bytes::from(bytes));
        } else if request.url.scheme() == "cid" {
            let part = self.inline.get(&url);
            let bytes = self.local_served(&url, part.as_deref().map_or(&[][..], |b| &b[..]));
            handler.bytes(url, Bytes::from(bytes));
        } else {
            self.remote(request, handler);
        }
    }
}

/// Only a deliberate link activation can leave the reader. Forms cannot submit.
/// Links clicked in the email. Nothing is opened here: the addresses are
/// kept for the view (`Output::Open`), whose owner decides (it may ask
/// first, or open it in the system's browser).
#[derive(Default)]
pub struct Links {
    pub clicked: Arc<std::sync::Mutex<Vec<String>>>,
}
impl NavigationProvider for Links {
    fn navigate_to(&self, options: NavigationOptions) {
        if options.method == blitz_traits::net::Method::GET
            && (remote_url(&options.url) || options.url.scheme() == "mailto")
        {
            self.clicked
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(options.url.into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_traits::net::{NetHandler, Request};
    use std::prelude::v1::test;

    /// A WOFF font whose tables claim gigabytes (its decoder allocates what
    /// they claim) isn't handed over, inline or not; a sound one is.
    #[test]
    fn woff_fonts_claiming_too_much_are_refused() {
        let woff = |tables: &[(u32, u32, u32)], len: usize| -> Vec<u8> {
            let mut out = vec![0u8; len.max(44 + tables.len() * 20)];
            out[..4].copy_from_slice(b"wOFF");
            out[12..14].copy_from_slice(&(tables.len() as u16).to_be_bytes());
            for (i, (offset, compressed, original)) in tables.iter().enumerate() {
                let at = 44 + i * 20;
                out[at + 4..at + 8].copy_from_slice(&offset.to_be_bytes());
                out[at + 8..at + 12].copy_from_slice(&compressed.to_be_bytes());
                out[at + 12..at + 16].copy_from_slice(&original.to_be_bytes());
            }
            out
        };
        assert!(font_safe(&woff(&[(64, 16, 16)], 80)));
        assert!(
            !font_safe(&woff(&[(64, 16, 0xffff_ff00)], 80)),
            "a table of 4 GB"
        );
        assert!(
            !font_safe(&woff(&[(64, 16, 20_000_000), (64, 16, 20_000_000)], 80)),
            "40 MB in all"
        );
        assert!(
            !font_safe(&woff(&[(64, 1000, 2000)], 80)),
            "past the file's end"
        );
        assert!(!font_safe(b"wOFF"), "cut short");
        let used = AtomicU64::new(0);
        assert!(admit(&woff(&[(64, 16, 0xffff_ff00)], 80), &used).is_none());
        assert!(font_safe(b"body { color: red }"));
    }

    /// Fetches at once take their shares of an email's byte budget before
    /// they start, so together they can't spend more than it.
    #[test]
    fn fetches_reserve_the_byte_budget() {
        let fetched = AtomicU64::new(0);
        let mut reserved = 0;
        while let Some(limit) = reserve(&fetched) {
            assert!(limit <= MAX_BYTES);
            reserved += limit;
        }
        assert_eq!(reserved, MAX_TOTAL_BYTES);
        // What a fetch doesn't use is given back.
        fetched.fetch_sub(1000, Ordering::AcqRel);
        assert_eq!(reserve(&fetched), Some(1000));
    }

    struct Ignore;
    impl NetHandler for Ignore {
        fn bytes(self: Box<Self>, _: String, _: Bytes) {}
    }

    /// An image that decodes to too many pixels isn't handed over, nor are
    /// more pixels than an email may have in all; anything else is.
    #[test]
    fn image_pixels_are_limited() {
        let png = |w: u32, h: u32| {
            let mut out = Vec::new();
            image::RgbaImage::new(w, h)
                .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
                .unwrap();
            out
        };
        let used = AtomicU64::new(0);
        assert!(admit(b"body { color: red }", &used).is_some());
        assert!(admit(&png(600, 400), &used).is_some());
        assert_eq!(used.load(Ordering::Relaxed), 240_000);
        // 50 million pixels: 200 MB decoded, from a file of some kilobytes.
        assert!(admit(&png(10_000, 5_000), &used).is_none());
        used.store(MAX_TOTAL_PIXELS - 100, Ordering::Relaxed);
        assert!(admit(&png(20, 20), &used).is_none());
        assert_eq!(used.load(Ordering::Relaxed), MAX_TOTAL_PIXELS - 100);
    }

    /// A picture wider than the reader could show is handed over scaled
    /// down, its proportions kept and only its new pixels counted; a
    /// narrower one as it came. Asked for again, it's the same.
    #[test]
    fn wide_images_are_scaled_down() {
        let wide = MAX_IMAGE_WIDTH * 2;
        let mut photo = Vec::new();
        image::RgbImage::from_pixel(wide, 300, image::Rgb([200, 100, 50]))
            .write_to(
                &mut std::io::Cursor::new(&mut photo),
                image::ImageFormat::Jpeg,
            )
            .unwrap();
        let used = AtomicU64::new(0);
        let handed = admit(&photo, &used).unwrap();
        let (format, w, h) = raster_size(&handed).unwrap();
        assert_eq!(
            (format, w, h),
            (image::ImageFormat::Jpeg, MAX_IMAGE_WIDTH, 150)
        );
        assert_eq!(
            used.load(Ordering::Relaxed),
            u64::from(MAX_IMAGE_WIDTH) * 150
        );
        assert_eq!(readmit(&photo).unwrap(), handed.into_owned());

        let mut logo = Vec::new();
        image::RgbaImage::new(wide, 10)
            .write_to(
                &mut std::io::Cursor::new(&mut logo),
                image::ImageFormat::Png,
            )
            .unwrap();
        let (format, w, _) = raster_size(&admit(&logo, &used).unwrap()).unwrap();
        assert_eq!((format, w), (image::ImageFormat::Png, MAX_IMAGE_WIDTH));

        let mut small = Vec::new();
        image::RgbaImage::new(600, 400)
            .write_to(
                &mut std::io::Cursor::new(&mut small),
                image::ImageFormat::Png,
            )
            .unwrap();
        assert!(matches!(
            admit(&small, &used),
            Some(std::borrow::Cow::Borrowed(_))
        ));
    }

    /// Names are looked up through `PublicOnly`, from the client's runtime.
    #[test]
    fn names_resolve_through_the_filter() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        std::thread::spawn(move || {
            use std::io::Write as _;
            if let Ok((mut s, _)) = server.accept() {
                let mut buf = [0u8; 1024];
                let _ = std::io::Read::read(&mut s, &mut buf);
                let _ = s.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
            }
        });
        let proxies = Arc::new(Proxies::with(
            hyper_util::client::proxy::matcher::Matcher::builder().build(),
        ));
        let response = client(&proxies)
            .unwrap()
            .get(format!("http://localhost:{port}/"))
            .send()
            .unwrap();
        assert_eq!(response.text().unwrap(), "ok");
    }

    /// A corporate proxy on the local network is used; names it is asked
    /// for that lead inside the network are not.
    #[test]
    fn proxies_are_known_and_kept_from_the_inside() {
        use hyper_util::client::proxy::matcher::Matcher;
        let proxies = Proxies::with(
            Matcher::builder()
                .all("http://Proxy.Corp.Example:3128")
                .no("direct.example")
                .build(),
        );
        assert!(proxies.is_proxy("proxy.corp.example"));
        let url = |u: &str| url::Url::parse(u).unwrap();
        assert!(proxies.routes(&url("https://images.example/a.png")));
        assert!(!proxies.routes(&url("https://direct.example/a.png")));
        // The proxy itself isn't a place an email may load from, at any port.
        assert!(!proxies.admits_with(&url("http://proxy.corp.example:8080/admin"), true));
        assert!(!proxies.admits_with(&url("https://PROXY.corp.example/"), true));
        // Through a proxy, which looks names up itself, nothing is loaded
        // unless the proxy refuses the local network itself: not a name
        // that can't be looked up here, nor a public address.
        assert!(!proxies.admits_with(&url("https://does-not-resolve.invalid/a.png"), false));
        assert!(!proxies.admits_with(&url("https://93.184.215.14/a.png"), false));
        // With such a proxy, it is asked (names that lead inside here are
        // refused too, but tests allow this computer's addresses).
        assert!(proxies.admits_with(&url("https://does-not-resolve.invalid/a.png"), true));
        assert!(proxies.admits_with(&url("https://93.184.215.14/a.png"), true));
        // Straight to its server, the name is checked as it connects.
        assert!(proxies.admits_with(&url("https://direct.example/a.png"), false));
        // `localhost` is this computer however it is reached.
        assert!(!public_ip("127.0.0.1".parse().unwrap()));
        assert!(!Proxies::with(Matcher::builder().build()).is_proxy("proxy.corp.example"));
    }

    #[test]
    fn local_network_addresses_are_not_public() {
        for ip in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "0.0.0.0",
            "100.64.0.1",
            "255.255.255.255",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:192.168.1.1",
        ] {
            assert!(!public_ip(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "93.184.215.14",
            "1.1.1.1",
            "2606:4700::1111",
            "::ffff:8.8.8.8",
        ] {
            assert!(public_ip(ip.parse().unwrap()), "{ip}");
        }
    }

    /// An email whose remote content is blocked never starts the fetcher
    /// (its thread and HTTP client); one that isn't, on its first request.
    #[test]
    fn the_fetcher_starts_only_for_remote_content() {
        let make = |blocked| {
            Resources::new(
                blocked,
                crate::manage::spy_pixels::built_in(),
                Default::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
            )
        };
        let get = |url: &str| Request::get(url::Url::parse(url).unwrap());
        let blocked = make(true);
        for url in [
            "https://example.com/a.png",
            "data:image/png;base64,AAAA",
            "cid:part@x",
        ] {
            blocked.fetch(0, get(url), Box::new(Ignore));
        }
        assert!(blocked.fetcher.get().is_none());
        let open = make(false);
        open.fetch(0, get("cid:part@x"), Box::new(Ignore));
        assert!(open.fetcher.get().is_none(), "local parts need no fetcher");
        // Cancelled first, so nothing reaches the network.
        open.cancelled.store(true, Ordering::Relaxed);
        open.fetch(0, get("https://example.com/a.png"), Box::new(Ignore));
        assert!(
            open.fetcher.get().is_none(),
            "nothing is fetched once cancelled"
        );
        // A server of the test's own, so nothing leaves the machine.
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/a.png", server.local_addr().unwrap());
        let open = make(false);
        open.fetch(0, get(&url), Box::new(Ignore));
        assert!(open.fetcher.get().is_some());
        // The request reached it; then it stops.
        let _ = server.accept().unwrap();
        open.cancelled.store(true, Ordering::Relaxed);
    }
}
