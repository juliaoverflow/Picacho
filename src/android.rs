//! Picacho on Android: the activity loads this library and calls
//! `android_main` on a thread of its own.
//!
//! Checking mail in the background. The app's Java side
//! (android/app/src/main/java) has a foreground service, `MailService`, that
//! keeps the app's process alive and unfrozen while checking in the
//! background is on (Settings → General, on by default):
//!
//! - While the activity exists (on screen or not), its window checks mail
//!   and announces new mail whenever it isn't in front, as on a desktop.
//! - Once the activity is gone (swiped away from Recents), `android_main`
//!   returns and the background monitor (`manage::background`) checks
//!   instead, in the same process, with the same backend.
//! - If Android restarts the service in a new process (after reclaiming
//!   memory, or at boot), the service starts the monitor itself.
//!
//! GPUI's Android platform starts once per process, so an activity created
//! again in a process whose first activity is gone can't show a window: the
//! Java activity then restarts the process (`PicachoActivity`).
//!
//! The Java side calls in through `tech.pinal.picacho.Native`; this side
//! calls out to `Notifier` (notifications) and `MailService`.

use crate::{
    display,
    manage::{
        backend::Backend,
        background::{self, Monitor},
        store::Store,
    },
};
use gpui_mobile::android::jni as platform;
use jni::{
    Env, EnvUnowned, JValue, JavaVM, jni_sig, jni_str,
    objects::{JByteArray, JClass, JObject, JString},
    refs::Global,
};
use std::{
    path::Path,
    sync::{
        Arc, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

/// The activity's entry point (android-activity's NativeActivity glue).
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    init_logging();
    // Panics reach logcat rather than ending the activity silently.
    platform::install_panic_hook();

    // GPUI's platform can't start twice in a process; the Java activity
    // restarts the process instead (see `PicachoActivity`).
    if UI_STARTED.swap(true, Ordering::SeqCst) {
        log::warn!("the activity was created again in a running process; it restarts the process");
        return;
    }

    // Accounts and mail live in the app's private storage.
    let Some(path) = app.internal_data_path().map(|dir| dir.join("picacho")) else {
        log::error!("no internal data directory");
        return;
    };
    {
        let mut process = process();
        process.ui = true;
        // The window checks mail from here on; the monitor's watches end
        // before the window's begin.
        process.monitor = None;
    }
    let opened = open_backend(&path);
    // Starts (or stops) the service that keeps checking once the activity
    // is gone.
    let started = |backend: &Arc<Backend>| {
        set_background(background::enabled(&backend.store));
        crate::manage::widgets::publish_soon(backend.store.clone());
    };
    if let Ok(backend) = &opened {
        started(backend);
    }

    platform::init_platform(&app);
    let Some(gpui_platform) = platform::shared_platform() else {
        log::error!("the GPUI platform did not start");
        process().ui = false;
        return;
    };
    let gpui_app =
        gpui::Application::with_platform(display::emoji::platform(gpui_platform.into_rc()));
    // Blocks on the activity's event loop; the app's window opens once the
    // system has given the activity its surface. Returns once the activity
    // is destroyed.
    match opened {
        Ok(backend) => display::run_on(gpui_app, backend),
        // A window says why (an encrypted database whose key is gone, say)
        // and offers to try again or start over.
        Err(e) => {
            log::error!("could not open the mail store at {}: {e:#}", path.display());
            let dir = path.clone();
            display::run_recovery_on(gpui_app, path, e, move || {
                let backend = open_backend(&dir)?;
                started(&backend);
                Ok(backend)
            });
        }
    }

    let mut process = process();
    process.ui = false;
    process.reconcile();
    if let Some(backend) = &process.backend {
        if process.monitor.is_none() {
            // Nothing checks now: the window's watches would keep their
            // connections open for nobody.
            backend.stop_all_watching();
        }
        backend.store.flush();
    }
}

fn init_logging() {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("picacho"),
    );
}

/// The activity's window has run in this process (it can't again).
static UI_STARTED: AtomicBool = AtomicBool::new(false);
/// Serializes `Native.attach` (the activity's main thread and a widget's or
/// the service's thread may each be first) and its use of ndk-context.
static ATTACH: Mutex<()> = Mutex::new(());
/// Serializes opening the store, without holding `PROCESS` (which the UI
/// thread takes in `beforeActivity`) while it opens.
static OPENING: Mutex<()> = Mutex::new(());
/// Moves on with each `serviceStarted` and `serviceStopped`: a service start
/// whose thread runs after the service stopped finds it moved on, and
/// starts no monitor for a service that's gone.
static SERVICE_RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// What the activity and the service share in the process.
struct Process {
    /// The mail backend, opened by whichever comes first and kept for the
    /// process's life: one store and one set of connections and sessions.
    backend: Option<Arc<Backend>>,
    /// Checks mail while the service runs and the activity's window doesn't.
    monitor: Option<Monitor>,
    /// The activity's window is running.
    ui: bool,
    /// `MailService` is running.
    service: bool,
}

static PROCESS: Mutex<Process> = Mutex::new(Process {
    backend: None,
    monitor: None,
    ui: false,
    service: false,
});

fn process() -> MutexGuard<'static, Process> {
    PROCESS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The process's backend, opened now if no one has yet. The store opens
/// (which may take a while: an encrypted one's key from the keychain, a
/// migration) without `PROCESS` held, so the activity's `beforeActivity`,
/// on the UI thread, never waits for it.
fn open_backend(path: &Path) -> anyhow::Result<Arc<Backend>> {
    let _opening = OPENING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(backend) = process().backend.clone() {
        return Ok(backend);
    }
    let store = Arc::new(Store::open(path)?);
    // Mail in the phone's search, when turned on (Settings → Privacy):
    // kept up to date by whichever of the window and the service opened
    // the store. A result chosen comes back as an intent
    // (`AppSearch.resultOf`, `Native.launch`).
    crate::manage::system_search::start(store.clone(), |_| {});
    let backend = display::new_backend(store);
    process().install(backend.clone());
    Ok(backend)
}

impl Process {
    fn install(&mut self, backend: Arc<Backend>) {
        self.backend = Some(backend.clone());
        // The phone's own apps (Settings → Connected Apps): told when the
        // bridge's settings or Picacho's items change.
        crate::manage::backend::android_bridge::set_platform(bridge_changed);
        crate::manage::backend::android_bridge::watch(backend.clone());
        // The CalDAV/CardDAV server for apps on this phone (DAVx⁵, jtx
        // Board), while turned on: served by whichever of the window and
        // the service holds the backend.
        crate::manage::backend::dav_server::start(backend.clone());
        // JMAP accounts subscribe to pushes through a UnifiedPush
        // distributor, where one is installed (`manage::jmap_push`).
        crate::manage::backend::jmap_push::set_distributor(Box::new(UnifiedPushDistributor));
        // Registered at start and every few hours after: subscriptions
        // are extended before they expire (the server keeps them days),
        // made again where they expired or were never verified, and the
        // distributor stays in step (UnifiedPush asks apps to register
        // again from time to time).
        // Microsoft 365, Outlook and Gmail accounts' pushes come through a
        // self-hosted push relay where one is set (`relay_push`): to the
        // distributor, or without one, to Picacho's own FCM connection.
        crate::manage::backend::relay_push::start(&backend);
        let pushing = backend.clone();
        let _ = crate::sys::thread::Builder::new()
            .name("picacho-push-register".into())
            .spawn(move || {
                loop {
                    pushing.jmap_push_register();
                    pushing.dav_push_register();
                    crate::sys::thread::sleep(std::time::Duration::from_secs(6 * 3600));
                }
            });
        // Notifications and widgets in the language Picacho shows.
        set_language("", false);
        // Notification buttons pressed while the activity's window isn't up
        // act here; taps and Reply open the activity themselves (Notifier).
        display::notify::set_background(display::notify::Background {
            backend,
            open: None,
        });
    }

    /// Starts the monitor when the service runs without a window and
    /// checking in the background is on; stops it otherwise.
    fn reconcile(&mut self) {
        let Some(backend) = &self.backend else {
            self.monitor = None;
            return;
        };
        let wanted = self.service && !self.ui && background::enabled(&backend.store);
        if !wanted {
            self.monitor = None;
            return;
        }
        if self.monitor.is_some() {
            return;
        }
        let announce: background::Announce = Box::new(display::notify::announce);
        match Monitor::start(backend.clone(), announce) {
            Ok(monitor) => self.monitor = Some(monitor),
            Err(e) => log::error!("could not check mail in the background: {e}"),
        }
    }
}

/// Turns checking in the background on or off (Settings): starts or stops
/// the service, which remembers the choice for starting at boot.
pub fn set_background(on: bool) {
    with_java("MailService.setEnabled", |env, java| {
        env.call_static_method(
            &java.service,
            jni_str!("setEnabled"),
            jni_sig!("(Landroid/content/Context;Z)V"),
            &[JValue::Object(java.context.as_obj()), JValue::Bool(on)],
        )
        .map(drop)
    });
}

/// Tells `Bridge.java` the bridge's settings or Picacho's items changed:
/// it makes or removes the accounts and asks for a sync.
fn bridge_changed() {
    with_java("Bridge.changed", |env, java| {
        env.call_static_method(
            &java.bridge,
            jni_str!("changed"),
            jni_sig!("(Landroid/content/Context;)V"),
            &[JValue::Object(java.context.as_obj())],
        )
        .map(drop)
    });
}

/// The task and note apps installed (`Bridge.installed`): Rust's target
/// names (`open_tasks`, `tasks_org`, `jtx`).
pub fn bridge_installed() -> Vec<String> {
    call_java("Bridge.installed", |env, java| {
        let found = env
            .call_static_method(
                &java.bridge,
                jni_str!("installed"),
                jni_sig!("(Landroid/content/Context;)Ljava/lang/String;"),
                &[JValue::Object(java.context.as_obj())],
            )?
            .l()?;
        Ok(rust_string(env, found).unwrap_or_default())
    })
    .map(|s| {
        s.split(',')
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .collect()
    })
    .unwrap_or_default()
}

/// Whether DAVx⁵ is installed, to be set up for the CalDAV/CardDAV server.
pub fn davx5_installed() -> bool {
    call_java("DavSetup.hasDavx5", |env, java| {
        env.call_static_method(
            &java.dav_setup,
            jni_str!("hasDavx5"),
            jni_sig!("(Landroid/content/Context;)Z"),
            &[JValue::Object(java.context.as_obj())],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Opens DAVx⁵'s login filled in for app user `user` (password `password`)
/// of the server on `port`. Whether it opened.
pub fn open_davx5(port: u16, user: &str, password: &str) -> bool {
    call_java("DavSetup.openDavx5", |env, java| {
        let user = env.new_string(user)?;
        let password = env.new_string(password)?;
        env.call_static_method(
            &java.dav_setup,
            jni_str!("openDavx5"),
            jni_sig!("(Landroid/content/Context;ILjava/lang/String;Ljava/lang/String;)Z"),
            &[
                JValue::Object(java.context.as_obj()),
                JValue::Int(i32::from(port)),
                JValue::Object(&user),
                JValue::Object(&password),
            ],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// `Native.bridgeCall(String dataDir, String request)`: a request of the
/// phone's apps' bridge (JSON), answered (JSON). Blocks, on a sync
/// adapter's thread.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_bridgeCall<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    data_dir: JString<'caller>,
    request: JString<'caller>,
) -> jni::sys::jstring {
    let mut out: jni::sys::jstring = std::ptr::null_mut();
    native(env, |env| {
        let path = std::path::PathBuf::from(data_dir.to_string());
        let request = request.to_string();
        let answer = match open_backend(&path) {
            Ok(backend) => backend.bridge_call(&request),
            Err(e) => serde_json::json!({ "error": format!("{e:#}") }).to_string(),
        };
        out = env.new_string(&answer)?.into_raw();
        Ok(())
    });
    out
}

/// UnifiedPush (`UnifiedPush.java`) as `jmap_push`'s distributor.
struct UnifiedPushDistributor;
impl crate::manage::backend::jmap_push::Distributor for UnifiedPushDistributor {
    fn register(&self, instance: &str, vapid: Option<&str>) {
        with_java("UnifiedPush.register", |env, java| {
            let token = env.new_string(instance)?;
            let vapid = match vapid {
                Some(v) => JObject::from(env.new_string(v)?),
                None => JObject::null(),
            };
            env.call_static_method(
                &java.unified_push,
                jni_str!("register"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)V"),
                &[
                    JValue::Object(java.context.as_obj()),
                    JValue::Object(&token),
                    JValue::Object(&vapid),
                ],
            )
            .map(drop)
        });
    }
    fn available(&self) -> bool {
        call_java("UnifiedPush.hasDistributor", |env, java| {
            env.call_static_method(
                &java.unified_push,
                jni_str!("hasDistributor"),
                jni_sig!("(Landroid/content/Context;)Z"),
                &[JValue::Object(java.context.as_obj())],
            )?
            .z()
        })
        .unwrap_or(false)
    }
    fn unregister(&self, instance: &str) {
        with_java("UnifiedPush.unregister", |env, java| {
            let token = env.new_string(instance)?;
            env.call_static_method(
                &java.unified_push,
                jni_str!("unregister"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;)V"),
                &[
                    JValue::Object(java.context.as_obj()),
                    JValue::Object(&token),
                ],
            )
            .map(drop)
        });
    }
}

/// `Native.pushEndpoint(String dataDir, String token, String endpoint)`: a
/// UnifiedPush distributor's endpoint for an account: a JMAP account's
/// server is subscribed to it; another account is registered with the push
/// relay for it (`relay_push`). On the receiver's thread.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_pushEndpoint<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    data_dir: JString<'caller>,
    token: JString<'caller>,
    endpoint: JString<'caller>,
) {
    native(env, |_| {
        let path = std::path::PathBuf::from(data_dir.to_string());
        let (token, endpoint) = (token.to_string(), endpoint.to_string());
        match open_backend(&path) {
            Ok(backend) => {
                if let Err(e) = backend.push_endpoint(&token, &endpoint) {
                    log::warn!("push: could not subscribe: {e:#}");
                }
            }
            Err(e) => log::error!("JMAP push: could not open the mail store: {e:#}"),
        }
        Ok(())
    });
}

/// `Native.pushMessage(String dataDir, String token, byte[] body)`: a push
/// for a JMAP account. A change has the accounts checked and new mail
/// announced, as the background monitor would (within the receiver's
/// time).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_pushMessage<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    data_dir: JString<'caller>,
    token: JString<'caller>,
    body: JByteArray<'caller>,
) {
    native(env, |env| {
        let bytes = env.convert_byte_array(&body)?;
        let path = std::path::PathBuf::from(data_dir.to_string());
        let token = token.to_string();
        let backend = match open_backend(&path) {
            Ok(b) => b,
            Err(e) => {
                log::error!("JMAP push: could not open the mail store: {e:#}");
                return Ok(());
            }
        };
        match crate::manage::backend::jmap_push::on_push(&backend, &token, &bytes) {
            Ok(true) => check_after_push(backend),
            Ok(false) => {}
            Err(e) => log::warn!("push: {e:#}"),
        }
        Ok(())
    });
}

/// A push said an account changed: unless the monitor (or the window)
/// heard it already, the accounts are checked and new mail announced, as
/// the background monitor would, within a receiver's time.
pub(crate) fn check_after_push(backend: Arc<Backend>) {
    let monitoring = process().monitor.is_some() || process().ui;
    if monitoring {
        return;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    // A receiver has about half a minute; the deadline's thread goes once
    // the check is done.
    let _deadline = crate::manage::deadline::Deadline::start(
        "picacho-push-deadline",
        std::time::Duration::from_secs(25),
        cancel.clone(),
    );
    let announce: background::Announce = Box::new(display::notify::announce);
    background::check_once(backend, &announce, cancel);
}

/// `Native.pushRegistrationFailed(String dataDir, String token)`: the
/// distributor couldn't register a JMAP account; a new token is used next.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_pushRegistrationFailed<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    data_dir: JString<'caller>,
    token: JString<'caller>,
) {
    native(env, |_| {
        let path = std::path::PathBuf::from(data_dir.to_string());
        if let Ok(backend) = open_backend(&path)
            && let Err(e) = backend.push_registration_failed(&token.to_string())
        {
            log::warn!("JMAP push: {e:#}");
        }
        Ok(())
    });
}

/// `Native.pushRegister(String dataDir)`: registers the JMAP accounts with
/// the distributor again (another distributor was chosen).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_pushRegister<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    data_dir: JString<'caller>,
) {
    native(env, |_| {
        let path = std::path::PathBuf::from(data_dir.to_string());
        match open_backend(&path) {
            Ok(backend) => backend.push_register(),
            Err(e) => log::error!("JMAP push: could not open the mail store: {e:#}"),
        }
        Ok(())
    });
}

/// `Native.pushUnregistered(String dataDir, String token)`: the distributor
/// dropped a JMAP account's endpoint. Whether `token` was a JMAP account's
/// (only then may the broadcast move the app to another distributor: the
/// receiver is exported, and the token is what vouches for its sender).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_pushUnregistered<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    data_dir: JString<'caller>,
    token: JString<'caller>,
) -> jni::sys::jboolean {
    let mut known = false;
    native(env, |_| {
        let path = std::path::PathBuf::from(data_dir.to_string());
        let token = token.to_string();
        if let Ok(backend) = open_backend(&path)
            && backend.push_known(&token)
        {
            known = true;
            if let Err(e) = backend.push_unregistered(&token) {
                log::warn!("JMAP push: {e:#}");
            }
        }
        Ok(())
    });
    known
}

/// Tells Android's home-screen widgets (`WidgetStore.refreshAll`) that
/// `widget-snapshot.json` was updated.
pub fn publish_widgets(_json: &str) {
    with_java("WidgetStore.refreshAll", |env, java| {
        env.call_static_method(
            &java.widgets,
            jni_str!("refreshAll"),
            jni_sig!("(Landroid/content/Context;)V"),
            &[JValue::Object(java.context.as_obj())],
        )
        .map(drop)
    });
}

/// `Native.refreshWidgets(String dataDir)`: rebuilds `widget-snapshot.json`
/// from the local store and refreshes all home-screen widgets. Called on a
/// background thread when a widget's Refresh button is tapped or when no
/// snapshot exists yet.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_refreshWidgets<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    data_dir: JString<'caller>,
) {
    native(env, |_| {
        if data_dir.is_null() {
            return Ok(());
        }
        let path = std::path::PathBuf::from(data_dir.to_string());
        let existing = process().backend.as_ref().map(|b| b.store.clone());
        match existing {
            Some(store) => {
                crate::manage::widgets::publish_force(&store);
            }
            None => match Store::open(&path) {
                Ok(store) => {
                    crate::manage::widgets::publish_force(&store);
                }
                Err(e) => {
                    log::warn!(
                        "refreshWidgets: could not open store at {}: {e:#}",
                        path.display()
                    );
                }
            },
        }
        Ok(())
    });
}

/// Shows a notification (`Notifier.show`). `key` picks the notification:
/// one with the same key replaces it. Tapping it opens Picacho and hands
/// `target` (`notify::Target`'s JSON; empty for none) back through
/// `Native.open`. `actions` are its buttons, a line each: the action's
/// key, its label and its own target, tab-separated. Reply opens Picacho
/// with its target; the others reach `Native.quick` through the service.
pub fn notify(key: &str, title: &str, text: &str, sub_text: &str, target: &str, actions: &str) {
    with_java("Notifier.show", |env, java| {
        let title = env.new_string(title)?;
        let text = env.new_string(text)?;
        let sub_text = env.new_string(sub_text)?;
        let target = env.new_string(target)?;
        let actions = env.new_string(actions)?;
        env.call_static_method(
            &java.notifier,
            jni_str!("show"),
            jni_sig!(
                "(Landroid/content/Context;ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
            ),
            &[
                JValue::Object(java.context.as_obj()),
                JValue::Int(notification_id(key)),
                JValue::Object(&title),
                JValue::Object(&text),
                JValue::Object(&sub_text),
                JValue::Object(&target),
                JValue::Object(&actions),
            ],
        )
        .map(drop)
    });
}

/// Opens a web or email link in the app that handles it (`Browser.open`):
/// GPUI's own `open_url` does nothing on Android. False when nothing could.
pub fn open_url(url: &str) -> bool {
    call_java("Browser.open", |env, java| {
        let url = env.new_string(url)?;
        env.call_static_method(
            &java.browser,
            jni_str!("open"),
            jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Z"),
            &[JValue::Object(java.context.as_obj()), JValue::Object(&url)],
        )?
        .z()
    }) == Some(true)
}

/// The text last copied between Android's clipboard and GPUI's (which, on
/// Android, is only the app's own). Only a change on one side is copied to the
/// other, so neither overwrites newer text with what the other had before.
static CLIPBOARD_SYNCED: Mutex<Option<String>> = Mutex::new(None);

/// Before a paste: text copied in another app since the last sync becomes
/// what GPUI pastes.
pub fn clipboard_from_system(cx: &mut gpui::App) {
    let mut text = None;
    with_java("Clipboard.read", |env, java| {
        let read = env
            .call_static_method(
                &java.clipboard,
                jni_str!("read"),
                jni_sig!("(Landroid/content/Context;)Ljava/lang/String;"),
                &[JValue::Object(java.context.as_obj())],
            )?
            .l()?;
        if !read.is_null() {
            // Safety: `Clipboard.read` returns a String.
            let read = unsafe { JString::from_raw(env, read.into_raw()) };
            text = Some(read.to_string());
        }
        Ok(())
    });
    let Some(text) = text.filter(|t| !t.is_empty()) else {
        return;
    };
    let mut synced = CLIPBOARD_SYNCED.lock().unwrap_or_else(|e| e.into_inner());
    if synced.as_deref() != Some(text.as_str()) {
        *synced = Some(text.clone());
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
    }
}

/// Whether ML Kit translates here: the Play build, with Google Play
/// services installed (`Translation.available`).
pub fn translation_available() -> bool {
    call_java("Translation.available", |env, java| {
        env.call_static_method(
            &java.translation,
            jni_str!("available"),
            jni_sig!("(Landroid/content/Context;)Z"),
            &[JValue::Object(java.context.as_obj())],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// ML Kit's answer to a translation request (JSON, see
/// `manage::translate::system`), or `None` where it failed. Blocks until
/// ML Kit answers (or downloads a language's model); never call it on the
/// main thread.
pub fn translation_request(request: &str) -> Option<String> {
    call_java("Translation.request", |env, java| {
        let request = env.new_string(request)?;
        let answer = env
            .call_static_method(
                &java.translation,
                jni_str!("request"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;"),
                &[
                    JValue::Object(java.context.as_obj()),
                    JValue::Object(&request),
                ],
            )?
            .l()?;
        Ok(rust_string(env, answer))
    })
    .flatten()
}

/// Whether Gemini Nano can be asked about summaries here: the Play build,
/// on a phone with Google Play services and AICore (`Summarize.available`;
/// the F-Droid build's says no). Which languages it writes is asked per
/// language (`summarize_request`).
pub fn summarize_available() -> bool {
    call_java("Summarize.available", |env, java| {
        env.call_static_method(
            &java.summarize,
            jni_str!("available"),
            jni_sig!("(Landroid/content/Context;)Z"),
            &[JValue::Object(java.context.as_obj())],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// ML Kit's answer to a summaries request (JSON, see
/// `manage::summarize::system`), or `None` where it failed. Blocks until
/// ML Kit answers (or fetches its summarization feature; Summarize.java
/// bounds every wait); never call it on the main thread.
pub fn summarize_request(request: &str) -> Option<String> {
    call_java("Summarize.request", |env, java| {
        let request = env.new_string(request)?;
        let answer = env
            .call_static_method(
                &java.summarize,
                jni_str!("request"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;"),
                &[
                    JValue::Object(java.context.as_obj()),
                    JValue::Object(&request),
                ],
            )?
            .l()?;
        Ok(rust_string(env, answer))
    })
    .flatten()
}

/// Whether this phone has AppSearch for the system's search to show mail
/// from (`AppSearch.available`: Android 12 and later). `None` while the Java
/// side isn't attached, so a caller can ask again.
pub fn app_search_available() -> Option<bool> {
    call_java("AppSearch.available", |env, java| {
        env.call_static_method(
            &java.app_search,
            jni_str!("available"),
            jni_sig!("(Landroid/content/Context;)Z"),
            &[JValue::Object(java.context.as_obj())],
        )?
        .z()
    })
}

/// AppSearch's answer to a request (JSON, see
/// `manage::system_search::app_search`), or `None` where the call itself
/// failed. Blocks until AppSearch answers (`AppSearch.java` bounds each
/// wait); never call it on the main thread.
pub fn app_search_request(request: &str) -> Option<String> {
    call_java("AppSearch.request", |env, java| {
        let request = env.new_string(request)?;
        let answer = env
            .call_static_method(
                &java.app_search,
                jni_str!("request"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;"),
                &[
                    JValue::Object(java.context.as_obj()),
                    JValue::Object(&request),
                ],
            )?
            .l()?;
        Ok(rust_string(env, answer))
    })
    .flatten()
}

/// Starts reading `text` aloud (`Speech.speak`), in place of anything being
/// read: utterance `id`, in `language` (a BCP 47 tag, or "" for the phone's
/// own), at `rate` (1 is normal). What happens to it comes back through
/// `Native.speechEvent`. False where it couldn't be asked.
pub fn speech_speak(id: i64, text: &str, language: &str, rate: f32) -> bool {
    call_java("Speech.speak", |env, java| {
        let text = env.new_string(text)?;
        let language = env.new_string(language)?;
        env.call_static_method(
            &java.speech,
            jni_str!("speak"),
            jni_sig!("(Landroid/content/Context;JLjava/lang/String;Ljava/lang/String;F)Z"),
            &[
                JValue::Object(java.context.as_obj()),
                JValue::Long(id),
                JValue::Object(&text),
                JValue::Object(&language),
                JValue::Float(rate),
            ],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Stops reading aloud (`Speech.stop`).
pub fn speech_stop() {
    with_java("Speech.stop", |env, java| {
        env.call_static_method(&java.speech, jni_str!("stop"), jni_sig!("()V"), &[])?;
        Ok(())
    });
}

/// Pauses what is read aloud where it is (`Speech.pause`); false when
/// nothing is being played.
pub fn speech_pause() -> bool {
    call_java("Speech.pause", |env, java| {
        env.call_static_method(&java.speech, jni_str!("pause"), jni_sig!("()Z"), &[])?
            .z()
    })
    .unwrap_or(false)
}

/// Goes on reading from where it paused (`Speech.resume`); false when
/// nothing is paused.
pub fn speech_resume() -> bool {
    call_java("Speech.resume", |env, java| {
        env.call_static_method(&java.speech, jni_str!("resume"), jni_sig!("()Z"), &[])?
            .z()
    })
    .unwrap_or(false)
}

/// Nothing more to read for now: the sound is given back (`Speech.idle`).
pub fn speech_idle() {
    with_java("Speech.idle", |env, java| {
        env.call_static_method(&java.speech, jni_str!("idle"), jni_sig!("()V"), &[])?;
        Ok(())
    });
}

/// Shuts the speech engine down until reading starts again (`Speech.release`).
pub fn speech_release() {
    with_java("Speech.release", |env, java| {
        env.call_static_method(&java.speech, jni_str!("release"), jni_sig!("()V"), &[])?;
        Ok(())
    });
}

/// Whether the phone can recognize speech, for dictating
/// (`Dictation.available`).
pub fn dictation_available() -> bool {
    call_java("Dictation.available", |env, java| {
        env.call_static_method(
            &java.dictation,
            jni_str!("available"),
            jni_sig!("(Landroid/content/Context;)Z"),
            &[JValue::Object(java.context.as_obj())],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Starts dictation session `id` in `language` (a BCP 47 tag, or "" for
/// the phone's), in place of any (`Dictation.start`); what it hears comes
/// back through `Native.dictationEvent`. False where it couldn't be asked.
pub fn dictation_start(id: u64, language: &str) -> bool {
    let Ok(id) = i64::try_from(id) else {
        return false;
    };
    call_java("Dictation.start", |env, java| {
        let language = env.new_string(language)?;
        env.call_static_method(
            &java.dictation,
            jni_str!("start"),
            jni_sig!("(Landroid/content/Context;JLjava/lang/String;)Z"),
            &[
                JValue::Object(java.context.as_obj()),
                JValue::Long(id),
                JValue::Object(&language),
            ],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Stops dictation session `id` (`Dictation.stop`).
pub fn dictation_stop(id: u64) {
    let Ok(id) = i64::try_from(id) else {
        return;
    };
    with_java("Dictation.stop", |env, java| {
        env.call_static_method(
            &java.dictation,
            jni_str!("stop"),
            jni_sig!("(J)V"),
            &[JValue::Long(id)],
        )?;
        Ok(())
    });
}

/// Starts recording voice note session `id`, in place of any
/// (`VoiceRecorder.start`); what it hears comes back through
/// `Native.voiceNoteSamples` and `Native.voiceNoteEvent`. False where it
/// couldn't be asked.
pub fn voice_note_start(id: u64) -> bool {
    let Ok(id) = i64::try_from(id) else {
        return false;
    };
    call_java("VoiceRecorder.start", |env, java| {
        env.call_static_method(
            &java.voice_recorder,
            jni_str!("start"),
            jni_sig!("(Landroid/content/Context;J)Z"),
            &[JValue::Object(java.context.as_obj()), JValue::Long(id)],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Stops voice note session `id` (`VoiceRecorder.stop`).
pub fn voice_note_stop(id: u64) {
    let Ok(id) = i64::try_from(id) else {
        return;
    };
    with_java("VoiceRecorder.stop", |env, java| {
        env.call_static_method(
            &java.voice_recorder,
            jni_str!("stop"),
            jni_sig!("(J)V"),
            &[JValue::Long(id)],
        )?;
        Ok(())
    });
}

/// `Native.voiceNoteSamples(id, pcm, length, rate)`: 16-bit mono PCM a
/// voice note's recording heard (`manage::voice_note`).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_voiceNoteSamples<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    id: jni::sys::jlong,
    pcm: JByteArray<'caller>,
    length: jni::sys::jint,
    rate: jni::sys::jint,
) {
    native(env, |env| {
        let (Ok(id), Ok(rate), Ok(length)) = (
            u64::try_from(id),
            u32::try_from(rate),
            usize::try_from(length),
        ) else {
            return Ok(());
        };
        let bytes = env.convert_byte_array(&pcm)?;
        let samples: Vec<f32> = bytes[..length.min(bytes.len())]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| f32::from(i16::from_le_bytes(*b)) / 32768.)
            .collect();
        crate::manage::voice_note::heard(id, rate, &samples);
        Ok(())
    });
}

/// `Native.voiceNoteEvent(id, kind)`: a voice note's recording let go of
/// the microphone (`manage::voice_note::ended`).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_voiceNoteEvent<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    id: jni::sys::jlong,
    kind: jni::sys::jint,
) {
    native(env, |_| {
        if let Ok(id) = u64::try_from(id) {
            crate::manage::voice_note::ended(id, kind);
        }
        Ok(())
    });
}

/// `Native.dictationEvent(id, kind, text)`: what a dictation session heard
/// (`manage::speech::dictation`).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_dictationEvent<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    id: jni::sys::jlong,
    kind: jni::sys::jint,
    text: JString<'caller>,
) {
    native(env, |_| {
        let text = if text.is_null() {
            String::new()
        } else {
            text.to_string()
        };
        if let Ok(id) = u64::try_from(id) {
            crate::manage::speech::dictation::report(id, kind, &text);
        }
        Ok(())
    });
}

/// `Native.speechEvent(id, kind, start, end)`: what happened to an
/// utterance read aloud (`manage::speech`).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_speechEvent<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    id: jni::sys::jlong,
    kind: jni::sys::jint,
    start: jni::sys::jint,
    end: jni::sys::jint,
) {
    native(env, |_| {
        crate::manage::speech::android_event(id, kind, start, end);
        Ok(())
    });
}

/// Says `text` to TalkBack (`Accessibility.announce`): while a screen
/// reader is on and Picacho is in front (`display::announce`).
pub fn announce(text: &str) {
    with_java("Accessibility.announce", |env, java| {
        let text = env.new_string(text)?;
        env.call_static_method(
            &java.accessibility,
            jni_str!("announce"),
            jni_sig!("(Landroid/content/Context;Ljava/lang/String;)V"),
            &[JValue::Object(java.context.as_obj()), JValue::Object(&text)],
        )?;
        Ok(())
    });
}

/// Whether the system asks apps to reduce motion (Remove animations).
pub fn reduce_motion() -> bool {
    call_java("Clipboard.reduceMotion", |env, java| {
        env.call_static_method(
            &java.clipboard,
            jni_str!("reduceMotion"),
            jni_sig!("(Landroid/content/Context;)Z"),
            &[JValue::Object(java.context.as_obj())],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Whether the system asks for more contrast (`Accessibility.moreContrast`:
/// a contrast level above standard, or High contrast text).
pub fn more_contrast() -> bool {
    call_java("Accessibility.moreContrast", |env, java| {
        env.call_static_method(
            &java.accessibility,
            jni_str!("moreContrast"),
            jni_sig!("(Landroid/content/Context;)Z"),
            &[JValue::Object(java.context.as_obj())],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// The system clipboard's HTML, for pasting with formatting.
pub fn clipboard_html() -> Option<String> {
    let mut html = None;
    with_java("Clipboard.readHtml", |env, java| {
        let read = env
            .call_static_method(
                &java.clipboard,
                jni_str!("readHtml"),
                jni_sig!("(Landroid/content/Context;)Ljava/lang/String;"),
                &[JValue::Object(java.context.as_obj())],
            )?
            .l()?;
        if !read.is_null() {
            // Safety: `Clipboard.readHtml` returns a String.
            let read = unsafe { JString::from_raw(env, read.into_raw()) };
            html = Some(read.to_string());
        }
        Ok(())
    });
    html.filter(|h| !h.trim().is_empty())
}

/// After a copy, and as the app goes to the background: text copied in
/// Picacho since the last sync goes to Android's clipboard, for other apps.
pub fn clipboard_to_system(cx: &mut gpui::App) {
    let Some(text) = cx
        .read_from_clipboard()
        .and_then(|item| item.text())
        .filter(|t| !t.is_empty())
    else {
        return;
    };
    let mut synced = CLIPBOARD_SYNCED.lock().unwrap_or_else(|e| e.into_inner());
    if synced.as_deref() == Some(text.as_str()) {
        return;
    }
    *synced = Some(text.clone());
    drop(synced);
    write_system_clipboard(&text);
}

/// Copies `text` to Android's clipboard now, for a Copy button: GPUI's
/// clipboard is only the app's own, and otherwise reaches Android only as
/// Picacho goes to the background. False when Android refused it (too
/// large to hand between apps).
pub fn copy_to_system(text: &str) -> bool {
    let copied = write_system_clipboard(text);
    if copied {
        *CLIPBOARD_SYNCED.lock().unwrap_or_else(|e| e.into_inner()) = Some(text.to_owned());
    }
    copied
}

/// Copies formatted text to Android's clipboard now: `html`, with `text`
/// for apps that paste only text (`ClipData.newHtmlText`). False when
/// Android refused it (too large to hand between apps), copying nothing.
pub fn copy_html_to_system(html: &str, text: &str) -> bool {
    let copied = call_java("Clipboard.writeHtml", |env, java| {
        let text = env.new_string(text)?;
        let html = env.new_string(html)?;
        env.call_static_method(
            &java.clipboard,
            jni_str!("writeHtml"),
            jni_sig!("(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)Z"),
            &[
                JValue::Object(java.context.as_obj()),
                JValue::Object(&text),
                JValue::Object(&html),
            ],
        )?
        .z()
    }) == Some(true);
    if copied {
        // Not copied again, without its formatting, when the app's
        // clipboard is synced.
        *CLIPBOARD_SYNCED.lock().unwrap_or_else(|e| e.into_inner()) = Some(text.to_owned());
    }
    copied
}

/// Copies a secret (a sign-in code) to Android's clipboard, marked
/// sensitive so the system's preview and keyboards' histories leave it out.
pub fn copy_sensitive_to_system(text: &str) -> bool {
    let copied = call_java("Clipboard.writeSensitive", |env, java| {
        let text = env.new_string(text)?;
        env.call_static_method(
            &java.clipboard,
            jni_str!("writeSensitive"),
            jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Z"),
            &[JValue::Object(java.context.as_obj()), JValue::Object(&text)],
        )?
        .z()
    }) == Some(true);
    if copied {
        // Not copied again, unmarked, when the app's clipboard is synced.
        *CLIPBOARD_SYNCED.lock().unwrap_or_else(|e| e.into_inner()) = Some(text.to_owned());
    }
    copied
}

fn write_system_clipboard(text: &str) -> bool {
    call_java("Clipboard.write", |env, java| {
        let text = env.new_string(text)?;
        env.call_static_method(
            &java.clipboard,
            jni_str!("write"),
            jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Z"),
            &[JValue::Object(java.context.as_obj()), JValue::Object(&text)],
        )?
        .z()
    }) == Some(true)
}

/// The app's own cache directory (`Context.getCacheDir`): private to it,
/// and where files are staged for the document picker. Not `temp_dir()`:
/// with no TMPDIR on Android that is /data/local/tmp, outside the app's
/// private storage (and not writable under SELinux on most phones).
pub fn cache_dir() -> anyhow::Result<std::path::PathBuf> {
    if JAVA.get().is_none() {
        anyhow::bail!(t!("android-saving-isnt-available-yet"));
    }
    call_java("Context.getCacheDir", |env, java| {
        let dir = env
            .call_method(
                java.context.as_obj(),
                jni_str!("getCacheDir"),
                jni_sig!("()Ljava/io/File;"),
                &[],
            )?
            .l()?;
        if dir.is_null() {
            return Ok(None);
        }
        let path = env
            .call_method(
                &dir,
                jni_str!("getAbsolutePath"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        Ok(rust_string(env, path))
    })
    .flatten()
    .map(std::path::PathBuf::from)
    .ok_or_else(|| anyhow::anyhow!(t!("android-couldnt-save-the-file")))
}

/// A document the person chose to save to with the system's picker
/// (`SaveFile.pick`), made there empty: filled with `write_from`, or
/// removed with `discard` should the save fail.
#[derive(Debug)]
pub struct SaveDocument {
    uri: String,
}

/// A folder the person chose to save into (`SaveFile.pickFolder`), or one
/// found or made in it.
#[derive(Debug)]
pub struct SaveFolder {
    uri: String,
}

/// What a picker answered: a URI, cancelled, or failed.
fn picked(answer: Option<String>) -> anyhow::Result<Option<String>> {
    match answer {
        Some(uri) if uri.is_empty() => Ok(None),
        Some(uri) => Ok(Some(uri)),
        None => anyhow::bail!(t!("android-couldnt-save-the-file")),
    }
}

/// Asks where to save a new document named `name` with the system's
/// document picker: GPUI has no save dialog on Android. `Ok(None)` when the
/// person cancelled. Blocks until they answer: call it off the UI thread.
pub fn pick_save_document(name: &str) -> anyhow::Result<Option<SaveDocument>> {
    if JAVA.get().is_none() {
        anyhow::bail!(t!("android-saving-isnt-available-yet"));
    }
    let answer = call_java("SaveFile.pick", |env, java| {
        let name = env.new_string(name)?;
        let uri = env
            .call_static_method(
                &java.save_file,
                jni_str!("pick"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;"),
                &[JValue::Object(java.context.as_obj()), JValue::Object(&name)],
            )?
            .l()?;
        Ok(rust_string(env, uri))
    })
    .flatten();
    Ok(picked(answer)?.map(|uri| SaveDocument { uri }))
}

/// Asks for a folder to save into with the system's document picker.
/// `Ok(None)` when the person cancelled. Blocks until they answer: call it
/// off the UI thread.
pub fn pick_save_folder() -> anyhow::Result<Option<SaveFolder>> {
    if JAVA.get().is_none() {
        anyhow::bail!(t!("android-saving-isnt-available-yet"));
    }
    let answer = call_java("SaveFile.pickFolder", |env, java| {
        let uri = env
            .call_static_method(
                &java.save_file,
                jni_str!("pickFolder"),
                jni_sig!("(Landroid/content/Context;)Ljava/lang/String;"),
                &[JValue::Object(java.context.as_obj())],
            )?
            .l()?;
        Ok(rust_string(env, uri))
    })
    .flatten();
    Ok(picked(answer)?.map(|uri| SaveFolder { uri }))
}

/// The name document `uri` is shown by (`SaveFile.displayName`).
fn display_name(uri: &str) -> Option<String> {
    call_java("SaveFile.displayName", |env, java| {
        let uri = env.new_string(uri)?;
        let name = env
            .call_static_method(
                &java.save_file,
                jni_str!("displayName"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;"),
                &[JValue::Object(java.context.as_obj()), JValue::Object(&uri)],
            )?
            .l()?;
        Ok(rust_string(env, name))
    })
    .flatten()
    .filter(|n| !n.trim().is_empty())
}

impl SaveDocument {
    /// Copies the file at `source` into the document, replacing what it
    /// held, and checks all of it arrived. Blocks: off the UI thread.
    pub fn write_from(&self, source: &Path) -> anyhow::Result<()> {
        let size = crate::sys::fs::metadata(source)?.len();
        let source = source.to_string_lossy().into_owned();
        let copied = call_java("SaveFile.copy", |env, java| {
            let source = env.new_string(&source)?;
            let uri = env.new_string(&self.uri)?;
            env.call_static_method(
                &java.save_file,
                jni_str!("copy"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)J"),
                &[
                    JValue::Object(java.context.as_obj()),
                    JValue::Object(&source),
                    JValue::Object(&uri),
                ],
            )?
            .j()
        });
        match copied {
            Some(n) if u64::try_from(n).is_ok_and(|n| n == size) => Ok(()),
            _ => anyhow::bail!(t!("android-couldnt-save-the-file")),
        }
    }

    /// Whether it holds what `source` does, read again from where it was
    /// put; an error where it doesn't, or can't be read. Blocks: off the UI
    /// thread.
    pub fn holds(&self, source: &Path) -> anyhow::Result<()> {
        use sha2::Digest as _;
        let mut hasher = sha2::Sha256::new();
        let mut file = crate::sys::fs::File::open(source)?;
        let mut buffer = vec![0; 256 * 1024];
        loop {
            match std::io::Read::read(&mut file, &mut buffer)? {
                0 => break,
                n => hasher.update(&buffer[..n]),
            }
        }
        let wanted: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let there = call_java("SaveFile.digest", |env, java| {
            let uri = env.new_string(&self.uri)?;
            let digest = env
                .call_static_method(
                    &java.save_file,
                    jni_str!("digest"),
                    jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;"),
                    &[JValue::Object(java.context.as_obj()), JValue::Object(&uri)],
                )?
                .l()?;
            Ok(rust_string(env, digest))
        })
        .flatten();
        anyhow::ensure!(
            there.as_deref() == Some(wanted.as_str()),
            t!("android-saved-file-couldnt-be-checked")
        );
        Ok(())
    }

    /// The name it is shown by (the picker's provider may have changed
    /// the one suggested).
    pub fn name(&self) -> Option<String> {
        display_name(&self.uri)
    }

    /// Removes the document: the save it was made for failed, and an
    /// empty or partial file isn't left where the person looks.
    pub fn discard(&self) {
        let _ = call_java("SaveFile.delete", |env, java| {
            let uri = env.new_string(&self.uri)?;
            env.call_static_method(
                &java.save_file,
                jni_str!("delete"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Z"),
                &[JValue::Object(java.context.as_obj()), JValue::Object(&uri)],
            )?
            .z()
        });
    }
}

/// Asks for a folder backups go in from now on, with the system's document
/// picker, and keeps access to it past restarts (a persistable grant):
/// its URI (`SaveFolder::from_uri` again later), `Ok(None)` when the
/// person cancelled. Blocks until they answer: call it off the UI thread.
pub fn pick_lasting_folder() -> anyhow::Result<Option<String>> {
    if JAVA.get().is_none() {
        anyhow::bail!(t!("android-saving-isnt-available-yet"));
    }
    let answer = call_java("SaveFile.pickLastingFolder", |env, java| {
        let uri = env
            .call_static_method(
                &java.save_file,
                jni_str!("pickLastingFolder"),
                jni_sig!("(Landroid/content/Context;)Ljava/lang/String;"),
                &[JValue::Object(java.context.as_obj())],
            )?
            .l()?;
        Ok(rust_string(env, uri))
    })
    .flatten();
    picked(answer)
}

impl SaveFolder {
    /// The folder a picker gave earlier (`pick_lasting_folder`).
    pub fn from_uri(uri: &str) -> Self {
        Self {
            uri: uri.to_owned(),
        }
    }

    /// The names of the files (not folders) in it (`SaveFile.list`).
    pub fn file_names(&self) -> Vec<String> {
        call_java("SaveFile.list", |env, java| {
            let parent = env.new_string(&self.uri)?;
            let names = env
                .call_static_method(
                    &java.save_file,
                    jni_str!("list"),
                    jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;"),
                    &[
                        JValue::Object(java.context.as_obj()),
                        JValue::Object(&parent),
                    ],
                )?
                .l()?;
            Ok(rust_string(env, names))
        })
        .flatten()
        .map(|names| {
            names
                .split('\n')
                .filter(|n| !n.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
    }

    /// The name it is shown by.
    pub fn name(&self) -> Option<String> {
        display_name(&self.uri)
    }

    /// The child named `name`, a folder if `directory` (`SaveFile.find`).
    fn find(&self, name: &str, directory: bool) -> Option<String> {
        call_java("SaveFile.find", |env, java| {
            let parent = env.new_string(&self.uri)?;
            let name = env.new_string(name)?;
            let uri = env
                .call_static_method(
                    &java.save_file,
                    jni_str!("find"),
                    jni_sig!(
                        "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Z)Ljava/lang/String;"
                    ),
                    &[
                        JValue::Object(java.context.as_obj()),
                        JValue::Object(&parent),
                        JValue::Object(&name),
                        JValue::Bool(directory),
                    ],
                )?
                .l()?;
            Ok(rust_string(env, uri))
        })
        .flatten()
    }

    /// A new child named `name` (`SaveFile.create`): the provider names it
    /// apart from one already there.
    fn create(&self, name: &str, directory: bool) -> anyhow::Result<String> {
        call_java("SaveFile.create", |env, java| {
            let parent = env.new_string(&self.uri)?;
            let name = env.new_string(name)?;
            let uri = env
                .call_static_method(
                    &java.save_file,
                    jni_str!("create"),
                    jni_sig!(
                        "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Z)Ljava/lang/String;"
                    ),
                    &[
                        JValue::Object(java.context.as_obj()),
                        JValue::Object(&parent),
                        JValue::Object(&name),
                        JValue::Bool(directory),
                    ],
                )?
                .l()?;
            Ok(rust_string(env, uri))
        })
        .flatten()
        .ok_or_else(|| anyhow::anyhow!(t!("android-couldnt-save-the-file")))
    }

    /// The folder named `name` in this one, made if it isn't there.
    pub fn subfolder(&self, name: &str) -> anyhow::Result<SaveFolder> {
        let uri = match self.find(name, true) {
            Some(uri) => uri,
            None => self.create(name, true)?,
        };
        Ok(SaveFolder { uri })
    }

    /// A new document named `name` in this folder (named apart from one
    /// already there).
    pub fn new_file(&self, name: &str) -> anyhow::Result<SaveDocument> {
        Ok(SaveDocument {
            uri: self.create(name, false)?,
        })
    }

    /// The document named `name` already in this folder, if any.
    pub fn existing_file(&self, name: &str) -> Option<SaveDocument> {
        self.find(name, false).map(|uri| SaveDocument { uri })
    }
}

/// Whether this device prints, as `PrintFile.available` last said: Android's
/// print framework is an optional feature, and doesn't come or go.
static PRINT_AVAILABLE: OnceLock<bool> = OnceLock::new();

/// `PrintFile.print`'s answers.
mod print_answer {
    pub const SHOWN: i32 = 0;
    pub const NO_ACTIVITY: i32 = 1;
    pub const UNAVAILABLE: i32 = 2;
}

/// PDFs being handed to the print dialog, under the app's cache: each only
/// for the moment `PrintFile` takes to open it.
const PRINT_DIR: &str = "print";

/// Leftovers in `PRINT_DIR` older than this (the app stopped while one was
/// handed over) are removed with the next print.
const PRINT_LEFTOVERS: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// Whether this device has Android's print framework, so Print is offered.
/// Asked of Java once; cheap after (the interface asks as it draws).
pub fn print_available() -> bool {
    if let Some(available) = PRINT_AVAILABLE.get() {
        return *available;
    }
    if JAVA.get().is_none() {
        return false;
    }
    let available = call_java("PrintFile.available", |env, java| {
        env.call_static_method(
            &java.print_file,
            jni_str!("available"),
            jni_sig!("(Landroid/content/Context;)Z"),
            &[JValue::Object(java.context.as_obj())],
        )?
        .z()
    })
    .unwrap_or(false);
    *PRINT_AVAILABLE.get_or_init(|| available)
}

/// Shows Android's print dialog (`PrintFile.print`, through `PrintManager`)
/// for `pdf`, as print job `job`, saved as PDF under `file_name`, starting
/// on paper of `page_mils` (thousandths of an inch) where the printer has
/// it. Returns once the dialog is showing: the print framework reports on
/// the job itself. Blocks for a moment (writing the PDF, the UI thread
/// getting to it): call it off the UI thread.
pub fn print_pdf(
    pdf: &[u8],
    job: &str,
    file_name: &str,
    page_mils: (i32, i32),
) -> anyhow::Result<()> {
    if JAVA.get().is_none() {
        anyhow::bail!(t!("html-print-open-picacho-to-print"));
    }
    if !print_available() {
        anyhow::bail!(t!("html-print-printing-isnt-available-on-this-device"));
    }
    let path = print_file(pdf)?;
    let source = path.to_string_lossy().into_owned();
    let answer = call_java("PrintFile.print", |env, java| {
        let source = env.new_string(&source)?;
        let name = env.new_string(file_name)?;
        let title = env.new_string(job)?;
        env.call_static_method(
            &java.print_file,
            jni_str!("print"),
            jni_sig!(
                "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;II)I"
            ),
            &[
                JValue::Object(java.context.as_obj()),
                JValue::Object(&source),
                JValue::Object(&name),
                JValue::Object(&title),
                JValue::Int(page_mils.0),
                JValue::Int(page_mils.1),
            ],
        )?
        .i()
    });
    // `PrintFile` has opened it by now (or never will): its open descriptor
    // keeps the bytes for the dialog, and no copy of the message stays.
    let _ = crate::sys::fs::remove_file(&path);
    match answer {
        Some(print_answer::SHOWN) => Ok(()),
        Some(print_answer::NO_ACTIVITY) => anyhow::bail!(t!("html-print-open-picacho-to-print")),
        Some(print_answer::UNAVAILABLE) => {
            anyhow::bail!(t!("html-print-printing-isnt-available-on-this-device"))
        }
        _ => anyhow::bail!(t!("html-print-couldnt-show-the-print-dialog")),
    }
}

/// Writes `pdf` to a new file of the app's own (its cache's `PRINT_DIR`,
/// readable by the app alone), first removing leftovers.
fn print_file(pdf: &[u8]) -> anyhow::Result<std::path::PathBuf> {
    use std::io::Write as _;
    use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
    let dir = cache_dir()?.join(PRINT_DIR);
    crate::sys::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)?;
    if let Ok(entries) = crate::sys::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let stale = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > PRINT_LEFTOVERS);
            if stale {
                let _ = crate::sys::fs::remove_file(entry.path());
            }
        }
    }
    let path = dir.join(format!("{}.pdf", uuid::Uuid::new_v4().simple()));
    let written = crate::sys::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .and_then(|mut file| {
            file.write_all(pdf)?;
            file.flush()
        });
    if let Err(e) = written {
        let _ = crate::sys::fs::remove_file(&path);
        return Err(anyhow::Error::new(e).context(t!("html-print-couldnt-show-the-print-dialog")));
    }
    Ok(path)
}

/// A step of Android's Back (`PicachoActivity`'s back callback).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Back {
    /// A back swipe started, or moved: how far toward going back, 0 to 1.
    Swiping { started: bool, progress: f32 },
    /// Go back (a swipe let go of past the point, the button, a key).
    Go,
    /// A back swipe let go of without going back.
    Cancelled,
}

/// Where Back goes: the window's (see `back_events`).
static BACK: Mutex<Option<futures::channel::mpsc::UnboundedSender<Back>>> = Mutex::new(None);
/// Whether the back callback is registered, as last told: 0 off, 1 on, 2
/// not told yet.
static BACK_ENABLED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);

/// Android's Back from now on, for the window. A window opened later takes
/// it over; the earlier one's stream then ends.
pub fn back_events() -> futures::channel::mpsc::UnboundedReceiver<Back> {
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    *BACK.lock().unwrap_or_else(|e| e.into_inner()) = Some(sender);
    BACK_ENABLED.store(2, Ordering::SeqCst);
    receiver
}

/// Tells Android whether Picacho has somewhere to go back to. Off at its
/// first screen, where Back is Android's own (home). Cheap when unchanged:
/// called on every frame.
pub fn set_back_enabled(on: bool) {
    if BACK_ENABLED.swap(u8::from(on), Ordering::SeqCst) == u8::from(on) {
        return;
    }
    with_java("PicachoActivity.setBackEnabled", |env, java| {
        env.call_static_method(
            &java.activity,
            jni_str!("setBackEnabled"),
            jni_sig!("(Z)V"),
            &[JValue::Bool(on)],
        )
        .map(drop)
    });
}

/// Colors the status and navigation bars `rgb` (0xRRGGBB), their icons
/// dark on a light background. Java applies it on the UI thread: the
/// window's views can't be touched from the render thread.
pub fn set_system_bars(rgb: u32, dark_icons: bool) {
    with_java("PicachoActivity.setSystemBars", |env, java| {
        env.call_static_method(
            &java.activity,
            jni_str!("setSystemBars"),
            jni_sig!("(IZ)V"),
            &[
                JValue::Int((rgb & 0x00ff_ffff) as i32),
                JValue::Bool(dark_icons),
            ],
        )
        .map(drop)
    });
}

/// When `drawing` last told Java, in milliseconds since `DRAWING_EPOCH`.
static DRAWING_TOLD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static DRAWING_EPOCH: OnceLock<web_time::Instant> = OnceLock::new();

/// Picacho is drawing a frame: while frames keep coming, the window
/// prefers the display's fastest mode (`PicachoActivity.drawing`), and a
/// second after the last one it stops. Called on every frame; Java is told
/// at most every 250 ms, well inside that second.
pub fn drawing() {
    let epoch = *DRAWING_EPOCH.get_or_init(web_time::Instant::now);
    // Starts at 1 so the first frame is told.
    let now = epoch.elapsed().as_millis() as u64 + 1;
    let told = DRAWING_TOLD.load(Ordering::Relaxed);
    if told != 0 && now.saturating_sub(told) < 250 {
        return;
    }
    if DRAWING_TOLD
        .compare_exchange(told, now, Ordering::Relaxed, Ordering::Relaxed)
        .is_err()
    {
        return;
    }
    // Java only posts to its UI thread: the frame doesn't wait on it.
    with_java("PicachoActivity.drawing", |env, java| {
        env.call_static_method(&java.activity, jni_str!("drawing"), jni_sig!("()V"), &[])
            .map(drop)
    });
}

/// Back reached Picacho's first screen as a key (before Android 13, where
/// there is no back callback): Picacho goes to the background.
pub fn leave() {
    with_java("PicachoActivity.leave", |env, java| {
        env.call_static_method(&java.activity, jni_str!("leave"), jni_sig!("()V"), &[])
            .map(drop)
    });
}

/// `Native.back(int phase, float progress)`: from the back callback, on
/// Android's UI thread; the window handles it on its own.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_back<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    phase: jni::sys::jint,
    progress: jni::sys::jfloat,
) {
    native(env, |_| {
        let back = match phase {
            0 | 1 => Back::Swiping {
                started: phase == 0,
                progress: progress.clamp(0., 1.),
            },
            2 => Back::Go,
            _ => Back::Cancelled,
        };
        if let Some(sender) = BACK.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            let _ = sender.unbounded_send(back);
        }
        Ok(())
    });
}

/// `Native.open(String target)`: a notification was tapped, opening the
/// activity (`PicachoActivity`); `target` is what it showed. The window
/// opens it, now or once it is up (`notify::clicked`).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_open<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    target: JString<'caller>,
) {
    native(env, |_| {
        if !target.is_null() {
            display::notify::clicked(&target.to_string());
        }
        Ok(())
    });
}

/// Takes back the notification of key `key` (`Notifier.cancel`), where
/// it's still shown.
pub fn withdraw(key: &str) {
    with_java("Notifier.cancel", |env, java| {
        env.call_static_method(
            &java.notifier,
            jni_str!("cancel"),
            jni_sig!("(Landroid/content/Context;I)V"),
            &[
                JValue::Object(java.context.as_obj()),
                JValue::Int(notification_id(key)),
            ],
        )
        .map(drop)
    });
}

/// `Native.quick(String target)`: a button on a new-mail notification was
/// pressed (Mark as Read, Archive, Delete; `target` carries which, as its
/// `action`), reaching `MailService`. The window acts on it when it's up,
/// otherwise the service's backend does (`notify::quick`).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_quick<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    target: JString<'caller>,
) {
    native(env, |_| {
        if !target.is_null() {
            let target = target.to_string();
            if let Ok(t) = serde_json::from_str::<display::notify::Target>(&target)
                && let Some(action) = t.action.clone()
            {
                let plain = display::notify::Target { action: None, ..t };
                if let Ok(json) = serde_json::to_string(&plain) {
                    display::notify::quick(&json, &action);
                }
            }
        }
        Ok(())
    });
}

/// `Native.launch(String request)`: another app handed Picacho a `mailto:`
/// link, an email file or a share (`Shared.java`); the window takes it
/// (`display::launch`).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_launch<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    request: JString<'caller>,
) {
    native(env, |_| {
        if !request.is_null()
            && let Some(request) = display::launch::request(&request.to_string())
        {
            display::launch::push(request);
        }
        Ok(())
    });
}

/// The system bars', display cutout's and keyboard's insets, in points, as
/// Android last reported them (`PicachoActivity.onInsets`). Edge to edge
/// (Android 15 and later), gpui-mobile's safe area covers the whole screen and
/// its keyboard height stays 0; the phone UI takes the larger of each.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SystemInsets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
    pub keyboard: f32,
}

static SYSTEM_INSETS: Mutex<SystemInsets> = Mutex::new(SystemInsets {
    top: 0.,
    bottom: 0.,
    left: 0.,
    right: 0.,
    keyboard: 0.,
});
/// Where a change of insets is told: the window's, which redraws (the
/// keyboard opening resizes nothing, so nothing else would).
static INSETS_CHANGED: Mutex<Option<futures::channel::mpsc::UnboundedSender<()>>> =
    Mutex::new(None);

pub fn system_insets() -> SystemInsets {
    *SYSTEM_INSETS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Changes of the system insets from now on, for the window to redraw. A
/// window opened later takes them over; the earlier one's stream then ends.
pub fn insets_events() -> futures::channel::mpsc::UnboundedReceiver<()> {
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    *INSETS_CHANGED.lock().unwrap_or_else(|e| e.into_inner()) = Some(sender);
    receiver
}

/// The system's dark mode as the activity's configuration has it: 0 not yet
/// told, 1 light, 2 dark. gpui-mobile reads it from the native asset
/// manager's configuration, which isn't up to date yet when a dark mode
/// change alone arrives (it only caught up at the next change, such as the
/// screen turning), so the activity tells it here instead.
static SYSTEM_DARK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
/// Where a change of the system's dark mode is told: the window's.
static DARK_CHANGED: Mutex<Option<futures::channel::mpsc::UnboundedSender<()>>> = Mutex::new(None);

/// Whether the system is in dark mode, once the activity has told.
pub fn system_dark() -> Option<bool> {
    match SYSTEM_DARK.load(Ordering::Relaxed) {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    }
}

/// Changes of the system's dark mode from now on. A window opened later
/// takes them over; the earlier one's stream then ends.
pub fn dark_events() -> futures::channel::mpsc::UnboundedReceiver<()> {
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    *DARK_CHANGED.lock().unwrap_or_else(|e| e.into_inner()) = Some(sender);
    receiver
}

/// `Native.nightMode(dark)`: from the activity's configuration, on Android's
/// UI thread, at its start and at each configuration change.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_nightMode<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    dark: jni::sys::jboolean,
) {
    native(env, |_| {
        let now = if dark { 2 } else { 1 };
        if SYSTEM_DARK.swap(now, Ordering::Relaxed) != now
            && let Some(sender) = DARK_CHANGED
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
        {
            let _ = sender.unbounded_send(());
        }
        Ok(())
    });
}

/// `Native.hardwareKeyboard(connected)`: from the activity's configuration,
/// on Android's UI thread, at its start and at each configuration change
/// (a keyboard plugged in, paired, or folded away: the manifest's
/// `keyboard|keyboardHidden` configChanges).
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_hardwareKeyboard<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    connected: jni::sys::jboolean,
) {
    native(env, |_| {
        crate::display::hardware_keyboard::set_connected(connected);
        Ok(())
    });
}

/// `Native.insets(top, bottom, left, right, keyboard)`: from the activity's
/// window insets listener, on Android's UI thread.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_insets<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    top: jni::sys::jfloat,
    bottom: jni::sys::jfloat,
    left: jni::sys::jfloat,
    right: jni::sys::jfloat,
    keyboard: jni::sys::jfloat,
) {
    native(env, |_| {
        let clean = |v: f32| if v.is_finite() { v.max(0.) } else { 0. };
        *SYSTEM_INSETS.lock().unwrap_or_else(|e| e.into_inner()) = SystemInsets {
            top: clean(top),
            bottom: clean(bottom),
            left: clean(left),
            right: clean(right),
            keyboard: clean(keyboard),
        };
        if let Some(sender) = INSETS_CHANGED
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
        {
            let _ = sender.unbounded_send(());
        }
        Ok(())
    });
}

/// A notification id for `key`, the same in every process. The ongoing
/// service notification has its own id, below these.
fn notification_id(key: &str) -> i32 {
    // FNV-1a: stable across runs, unlike the standard library's hasher.
    let hash = key.bytes().fold(0x811c_9dc5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    // Positive, and clear of the service's ids (1..1000). At most
    // 500,000,000: `Notifier.show` numbers each one's buttons from
    // `id * 4 + 1`, which must stay within a Java int.
    (1000 + hash % (500_000_000 - 1000 + 1)) as i32
}

/// What calls into Java need, from `Native.attach`.
struct Java {
    vm: JavaVM,
    /// The application's context.
    context: Global<JObject<'static>>,
    notifier: Global<JClass<'static>>,
    service: Global<JClass<'static>>,
    clipboard: Global<JClass<'static>>,
    activity: Global<JClass<'static>>,
    /// Browser sign-ins (Gmail, Outlook, Pinal).
    sign_in: Global<JClass<'static>>,
    /// Proton's human verification page.
    verify: Global<JClass<'static>>,
    /// Security keys over USB and NFC.
    keys: Global<JClass<'static>>,
    /// Passkeys, through Android's Credential Manager.
    passkeys: Global<JClass<'static>>,
    /// OpenPGP cards and PIV keys over USB and NFC (`SmartCards`).
    cards: Global<JClass<'static>>,
    /// Opens links in the browser (or mail app).
    browser: Global<JClass<'static>>,
    /// "Save as", with the system's document picker.
    save_file: Global<JClass<'static>>,
    /// Printing, through Android's print framework (`PrintFile`).
    print_file: Global<JClass<'static>>,
    /// Home-screen widgets (`WidgetStore`).
    widgets: Global<JClass<'static>>,
    /// The app lock's fingerprint or face prompt (`AppLock`).
    app_lock: Global<JClass<'static>>,
    /// Picacho's language, for the text Android shows (`Lang`).
    lang: Global<JClass<'static>>,
    /// A UnifiedPush distributor, for JMAP push (`UnifiedPush`).
    unified_push: Global<JClass<'static>>,
    /// ML Kit's translation (`Translation`; the F-Droid build has none).
    translation: Global<JClass<'static>>,
    /// Gemini Nano's summaries (`Summarize`; the F-Droid build has none).
    summarize: Global<JClass<'static>>,
    /// Mail in the phone's search (`AppSearch`, Android 12 and later).
    app_search: Global<JClass<'static>>,
    /// Announcements for screen readers (`Accessibility`).
    accessibility: Global<JClass<'static>>,
    /// Reading mail aloud (`Speech`).
    speech: Global<JClass<'static>>,
    /// Dictating a message (`Dictation`).
    dictation: Global<JClass<'static>>,
    /// Recording voice notes (`VoiceRecorder`).
    voice_recorder: Global<JClass<'static>>,
    /// The phone's own apps, both ways (`Bridge`).
    bridge: Global<JClass<'static>>,
    /// Apps set up for the CalDAV/CardDAV server (`DavSetup`).
    dav_setup: Global<JClass<'static>>,
    /// The app's package name (`tech.pinal.picacho`, or the beta's).
    package: String,
}

static JAVA: OnceLock<Java> = OnceLock::new();

/// Runs `call` with the Java side, on this thread (attached for the call),
/// logging what went wrong. Java exceptions are cleared.
fn with_java(what: &str, call: impl FnOnce(&mut Env, &Java) -> jni::errors::Result<()>) {
    call_java(what, call);
}

/// `with_java`, keeping what `call` returns: `None` when the Java side
/// isn't attached, or the call failed or threw.
fn call_java<T>(
    what: &str,
    call: impl FnOnce(&mut Env, &Java) -> jni::errors::Result<T>,
) -> Option<T> {
    let Some(java) = JAVA.get() else {
        log::warn!("{what}: the Java side isn't attached");
        return None;
    };
    let result = java
        .vm
        .attach_current_thread(|env| -> jni::errors::Result<T> {
            let result = call(env, java);
            if env.exception_check() {
                env.exception_describe();
                env.exception_clear();
                // A call that threw has no result, whatever it returned.
                return Err(jni::errors::Error::JavaException);
            }
            result
        });
    match result {
        Ok(value) => Some(value),
        Err(e) => {
            log::warn!("{what}: {e}");
            None
        }
    }
}

/// A Java string (or null) as a Rust one.
fn rust_string(env: &mut Env, object: JObject) -> Option<String> {
    if object.is_null() {
        return None;
    }
    // Safety: the callers pass objects their Java signatures make Strings.
    let string = unsafe { JString::from_raw(env, object.into_raw()) };
    Some(string.to_string())
}

/// Runs a native method's body, turning an error or panic into a log line
/// (never an exception the Java side would have to handle).
fn native(mut env: EnvUnowned<'_>, body: impl FnOnce(&mut Env) -> jni::errors::Result<()>) {
    let outcome = env.with_env(|env| -> jni::errors::Result<()> {
        let result = body(env);
        if env.exception_check() {
            env.exception_describe();
            env.exception_clear();
        }
        result
    });
    outcome.resolve::<jni::errors::LogErrorAndDefault>()
}

/// `Native.attach(Context)`: the activity and the service hand over the
/// application's context first thing. Kept for the process's life.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_attach<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    context: JObject<'caller>,
) {
    init_logging();
    native(env, |env| {
        let _attaching = ATTACH.lock().unwrap_or_else(|e| e.into_inner());
        if JAVA.get().is_some() {
            return Ok(());
        }
        // Inside a native method, find_class uses the app's class loader.
        let notifier = env.find_class(jni_str!("tech/pinal/picacho/Notifier"))?;
        let service = env.find_class(jni_str!("tech/pinal/picacho/MailService"))?;
        let clipboard = env.find_class(jni_str!("tech/pinal/picacho/Clipboard"))?;
        let activity = env.find_class(jni_str!("tech/pinal/picacho/PicachoActivity"))?;
        let sign_in = env.find_class(jni_str!("tech/pinal/picacho/SignIn"))?;
        let verify = env.find_class(jni_str!("tech/pinal/picacho/VerifyActivity"))?;
        let keys = env.find_class(jni_str!("tech/pinal/picacho/SecurityKeys"))?;
        let passkeys = env.find_class(jni_str!("tech/pinal/picacho/Passkeys"))?;
        let cards = env.find_class(jni_str!("tech/pinal/picacho/SmartCards"))?;
        let browser = env.find_class(jni_str!("tech/pinal/picacho/Browser"))?;
        let save_file = env.find_class(jni_str!("tech/pinal/picacho/SaveFile"))?;
        let print_file = env.find_class(jni_str!("tech/pinal/picacho/PrintFile"))?;
        let widgets = env.find_class(jni_str!("tech/pinal/picacho/WidgetStore"))?;
        let app_lock = env.find_class(jni_str!("tech/pinal/picacho/AppLock"))?;
        let lang = env.find_class(jni_str!("tech/pinal/picacho/Lang"))?;
        let unified_push = env.find_class(jni_str!("tech/pinal/picacho/UnifiedPush"))?;
        let translation = env.find_class(jni_str!("tech/pinal/picacho/Translation"))?;
        let summarize = env.find_class(jni_str!("tech/pinal/picacho/Summarize"))?;
        let app_search = env.find_class(jni_str!("tech/pinal/picacho/AppSearch"))?;
        let accessibility = env.find_class(jni_str!("tech/pinal/picacho/Accessibility"))?;
        let speech = env.find_class(jni_str!("tech/pinal/picacho/Speech"))?;
        let dictation = env.find_class(jni_str!("tech/pinal/picacho/Dictation"))?;
        let voice_recorder = env.find_class(jni_str!("tech/pinal/picacho/VoiceRecorder"))?;
        let bridge = env.find_class(jni_str!("tech/pinal/picacho/Bridge"))?;
        let dav_setup = env.find_class(jni_str!("tech/pinal/picacho/DavSetup"))?;
        let package = env
            .call_method(
                &context,
                jni_str!("getPackageName"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        let package = rust_string(env, package).unwrap_or_default();
        // The organization's policy on Android (its managed configuration),
        // before anything reads the policy (the store's opening does).
        let managed = env.find_class(jni_str!("tech/pinal/picacho/ManagedConfig"))?;
        let config = env
            .call_static_method(
                &managed,
                jni_str!("read"),
                jni_sig!("(Landroid/content/Context;)Ljava/lang/String;"),
                &[JValue::Object(&context)],
            )?
            .l()?;
        crate::manage::policy::set_android_managed(rust_string(env, config).unwrap_or_default());
        let java = Java {
            vm: env.get_java_vm()?,
            context: env.new_global_ref(&context)?,
            notifier: env.new_global_ref(&notifier)?,
            service: env.new_global_ref(&service)?,
            clipboard: env.new_global_ref(&clipboard)?,
            activity: env.new_global_ref(&activity)?,
            sign_in: env.new_global_ref(&sign_in)?,
            verify: env.new_global_ref(&verify)?,
            keys: env.new_global_ref(&keys)?,
            passkeys: env.new_global_ref(&passkeys)?,
            cards: env.new_global_ref(&cards)?,
            browser: env.new_global_ref(&browser)?,
            save_file: env.new_global_ref(&save_file)?,
            print_file: env.new_global_ref(&print_file)?,
            widgets: env.new_global_ref(&widgets)?,
            app_lock: env.new_global_ref(&app_lock)?,
            lang: env.new_global_ref(&lang)?,
            unified_push: env.new_global_ref(&unified_push)?,
            translation: env.new_global_ref(&translation)?,
            summarize: env.new_global_ref(&summarize)?,
            app_search: env.new_global_ref(&app_search)?,
            accessibility: env.new_global_ref(&accessibility)?,
            speech: env.new_global_ref(&speech)?,
            dictation: env.new_global_ref(&dictation)?,
            voice_recorder: env.new_global_ref(&voice_recorder)?,
            bridge: env.new_global_ref(&bridge)?,
            dav_setup: env.new_global_ref(&dav_setup)?,
            package,
        };
        let _ = JAVA.set(java);
        if let Some(java) = JAVA.get() {
            prime_context_users(java);
        }
        Ok(())
    });
}

/// Opens what needs the app's context through ndk-context (the keychain's
/// store, which keeps its own reference to the context once made, and the
/// system's DNS settings, read once), with the context set for just that,
/// then released: before anything else of Picacho's runs in the process
/// (the first `Native.attach`, under `ATTACH`), and before an activity,
/// whose android-activity sets ndk-context up itself and must find it
/// unset. Nothing reads ndk-context afterwards (but the activity's own
/// code, from its context), so no thread races with its setting or
/// release, and a refresh started without the activity (a widget's, in a
/// process started cold) can't find it unset and panic in the keychain,
/// poisoning its locks for the process's life.
fn prime_context_users(java: &Java) {
    if UI_STARTED.load(Ordering::SeqCst) {
        // android-activity's context is set: nothing of ours to set.
        let _ = crate::manage::store::secret_entry("picacho-prime");
        let _ = crate::sync::auth::system_conf();
        return;
    }
    // Safety: the first attach of the process, under `ATTACH`; no activity
    // has started (android-activity hasn't set it), and no other thread
    // of Picacho's runs yet to read it. The context is a global reference
    // kept for the process's life (`JAVA`). Released below, before any
    // activity's onCreate goes on (it waits for `ATTACH`).
    unsafe {
        ndk_context::initialize_android_context(
            java.vm.get_raw().cast(),
            java.context.as_obj().as_raw().cast(),
        );
    }
    let primed = std::panic::catch_unwind(|| {
        if let Err(e) = crate::manage::store::secret_entry("picacho-prime") {
            log::warn!("the keychain couldn't be opened: {e:#}");
        }
        let _ = crate::sync::auth::system_conf();
    });
    if primed.is_err() {
        log::error!("opening the keychain panicked");
    }
    // Safety: set just above by this thread, under `ATTACH`; nothing else
    // read it meanwhile.
    unsafe { ndk_context::release_android_context() };
}

/// `Native.beforeActivity()`: the first activity of this process is about to
/// start. The window takes over from the monitor, and ndk-context is left for
/// android-activity to set up.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_beforeActivity<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
) {
    native(env, |_| {
        // Briefly: the store opens without `PROCESS` (`open_backend`).
        let monitor = {
            let mut process = process();
            process.ui = true;
            process.monitor.take()
        };
        // Stopped off the UI thread: waiting for a scheduled message being
        // sent (up to minutes) here would freeze the activity's start. The
        // window shares this process's backend, which sends each scheduled
        // message once (`Backend::scheduled_sending`), so it needn't wait.
        // ndk-context isn't the monitor's (`prime_context_users`).
        if let Some(monitor) = monitor {
            let stopped = crate::sys::thread::Builder::new()
                .name("picacho-monitor-stop".into())
                .spawn(move || monitor.stop_and_wait(std::time::Duration::from_secs(1)));
            if let Err(e) = stopped {
                log::warn!("the background check couldn't be stopped apart: {e}");
            }
        }
        Ok(())
    });
}

/// `Native.serviceStarted(String dataDir)`: `MailService` started. Without
/// the activity's window (a process Android started for the service), the
/// monitor starts. The store opens off the service's main thread.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_serviceStarted<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    data_dir: JString<'caller>,
) {
    native(env, |_| {
        let path = std::path::PathBuf::from(data_dir.to_string());
        let run = SERVICE_RUNS.fetch_add(1, Ordering::SeqCst) + 1;
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-service".into())
            .spawn(move || start_service_monitor(&path, run));
        if let Err(e) = spawned {
            log::error!("could not start checking mail in the background: {e}");
        }
        Ok(())
    });
}

fn start_service_monitor(path: &Path, run: u64) {
    {
        let mut process = process();
        if SERVICE_RUNS.load(Ordering::SeqCst) != run {
            // Stopped (or started again) since: that one decides.
            return;
        }
        process.service = true;
        if process.ui {
            // The window checks while it runs; the monitor starts once it's gone.
            return;
        }
    }
    // Opened without `PROCESS` held (`open_backend`); the keychain it may
    // need was opened at attach (`prime_context_users`).
    if let Err(e) = open_backend(path) {
        log::error!("could not open the mail store at {}: {e:#}", path.display());
        // Its key waits for a security key, which only the window asks for.
        if crate::manage::vault::security_key_needed(&e) {
            display::notify::waiting_for_security_key();
        }
        return;
    }
    let mut process = process();
    if SERVICE_RUNS.load(Ordering::SeqCst) == run && !process.ui {
        process.reconcile();
    }
}

/// `Native.serviceStopped()`: `MailService` ended (turned off, or stopped
/// from its notification); the monitor stops with it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_serviceStopped<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
) {
    native(env, |_| {
        SERVICE_RUNS.fetch_add(1, Ordering::SeqCst);
        let mut process = process();
        process.service = false;
        process.reconcile();
        if process.monitor.is_none()
            && !process.ui
            && let Some(backend) = &process.backend
        {
            backend.stop_all_watching();
        }
        Ok(())
    });
}

/// `Native.shutdown()`: the process is about to end (it restarts for a new
/// activity). The monitor stops and preferences being written are.
#[unsafe(no_mangle)]
pub extern "system" fn Java_tech_pinal_picacho_Native_shutdown<'caller>(
    env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
) {
    native(env, |_| {
        let mut process = process();
        process.monitor = None;
        if let Some(backend) = &process.backend {
            backend.stop_all_watching();
            backend.store.flush();
        }
        Ok(())
    });
}

pub(crate) mod cards;
mod keys;
mod requests;

pub use keys::{KeySearch, Nfc, passkey};

/// Opens a browser sign-in's page (Gmail, Outlook, Pinal) in a Custom Tab,
/// or the browser. Until `sign_in_ended`, a foreground service keeps the
/// process from being frozen while the browser is in front: the sign-in's
/// loopback listener answers the browser's last request.
pub fn open_sign_in(url: &str) -> anyhow::Result<()> {
    let opened = call_java("SignIn.open", |env, java| {
        let url = env.new_string(url)?;
        env.call_static_method(
            &java.sign_in,
            jni_str!("open"),
            jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Z"),
            &[JValue::Object(java.context.as_obj()), JValue::Object(&url)],
        )?
        .z()
    });
    anyhow::ensure!(
        opened == Some(true),
        t!("android-could-not-open-the-browser")
    );
    Ok(())
}

/// The browser sign-in is over, however it ended.
pub fn sign_in_ended() {
    with_java("SignIn.ended", |env, java| {
        env.call_static_method(
            &java.sign_in,
            jni_str!("ended"),
            jni_sig!("(Landroid/content/Context;)V"),
            &[JValue::Object(java.context.as_obj())],
        )
        .map(drop)
    });
}

/// Where the browser's last page sends people back to Picacho: an
/// `intent:` address for the app's own scheme (its package name).
pub fn return_url() -> Option<String> {
    let package = &JAVA.get()?.package;
    let safe = !package.is_empty()
        && package
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_');
    safe.then(|| format!("intent://signed-in#Intent;scheme={package};package={package};end"))
}

/// Shows Proton's human verification page at `url` (`VerifyActivity`) and
/// waits until it passes, `Some((token, type))`, or is closed, `None`.
pub fn verify(url: &str, cancel: &AtomicBool) -> anyhow::Result<Option<(String, String)>> {
    use requests::{Request, Waited};
    let request = Request::new();
    let id = request.id();
    let started = call_java("VerifyActivity.start", |env, java| {
        let url = env.new_string(url)?;
        env.call_static_method(
            &java.verify,
            jni_str!("start"),
            jni_sig!("(Landroid/content/Context;ILjava/lang/String;)Z"),
            &[
                JValue::Object(java.context.as_obj()),
                JValue::Int(id),
                JValue::Object(&url),
            ],
        )?
        .z()
    });
    anyhow::ensure!(
        started == Some(true),
        t!("android-proton-wants-to-check-that-its")
    );
    let deadline = web_time::Instant::now() + std::time::Duration::from_secs(30 * 60);
    let outcome = loop {
        match request.next(cancel, deadline) {
            Waited::Answer(Some(message)) => {
                match crate::sync::proton::verification_result(&message) {
                    Ok(Some(found)) => break Ok(Some(found)),
                    Ok(None) => {}
                    Err(()) => break Ok(None),
                }
            }
            Waited::Answer(None) | Waited::TimedOut => break Ok(None),
            Waited::Cancelled => break Err(anyhow::anyhow!(t!("android-sign-in-cancelled"))),
        }
    };
    with_java("VerifyActivity.close", |env, java| {
        env.call_static_method(
            &java.verify,
            jni_str!("close"),
            jni_sig!("(I)V"),
            &[JValue::Int(id)],
        )
        .map(drop)
    });
    outcome
}

/// Whether the phone can unlock the app lock with a fingerprint or the face
/// (`AppLock.available`): Android 10 or later, with one enrolled.
pub fn biometrics_available() -> bool {
    call_java("AppLock.available", |env, java| {
        env.call_static_method(
            &java.app_lock,
            jni_str!("available"),
            jni_sig!("(Landroid/content/Context;)Z"),
            &[JValue::Object(java.context.as_obj())],
        )?
        .z()
    }) == Some(true)
}

/// Shows Android's fingerprint or face prompt for the app lock
/// (`AppLock.authenticate`) and waits for how it ended.
pub fn authenticate_biometrics(reason: &str) -> crate::display::biometric::Answer {
    use crate::display::biometric::Failure;
    use requests::{Request, Waited};
    let request = Request::new();
    let id = request.id();
    let asked = call_java("AppLock.authenticate", |env, java| {
        let title = env.new_string(t!("android-unlock-picacho"))?;
        let reason = env.new_string(reason)?;
        let cancel = env.new_string(t!("android-use-passcode"))?;
        env.call_static_method(
            &java.app_lock,
            jni_str!("authenticate"),
            jni_sig!("(ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),
            &[
                JValue::Int(id),
                JValue::Object(&title),
                JValue::Object(&reason),
                JValue::Object(&cancel),
            ],
        )
        .map(drop)
    });
    if asked.is_none() {
        return Err(Failure::Failed(
            t!("android-the-fingerprint-or-face-prompt-couldnt").into(),
        ));
    }
    let never = AtomicBool::new(false);
    let deadline = web_time::Instant::now() + std::time::Duration::from_secs(10 * 60);
    match request.next(&never, deadline) {
        Waited::Answer(Some(answer)) if answer == "ok" => Ok(()),
        Waited::Answer(Some(answer)) if answer == "unsupported" => Err(Failure::Failed(
            t!("android-this-phones-android-is-too-old").into(),
        )),
        Waited::Answer(Some(answer)) => match answer.strip_prefix("error:") {
            Some(why) => Err(Failure::Failed(why.to_owned())),
            None => Err(Failure::Cancelled),
        },
        Waited::Answer(None) | Waited::TimedOut | Waited::Cancelled => Err(Failure::Cancelled),
    }
}

/// Tells the Java side the language Picacho shows (`Lang.set`), for the
/// text Android shows for it: notifications, widgets, the widget settings.
/// With `apply`, `chosen` (empty: the phone's) was just chosen in Settings,
/// and Android 13 and later learn it too (its app info, the widget picker).
pub fn set_language(chosen: &str, apply: bool) {
    let code = crate::i18n::language();
    with_java("Lang.set", |env, java| {
        let code = env.new_string(code)?;
        let chosen = env.new_string(chosen)?;
        env.call_static_method(
            &java.lang,
            jni_str!("set"),
            jni_sig!("(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Z)V"),
            &[
                JValue::Object(java.context.as_obj()),
                JValue::Object(&code),
                JValue::Object(&chosen),
                JValue::Bool(apply),
            ],
        )
        .map(drop)
    });
}

/// Keeps Picacho's picture out of Recents (Android 13 and later), while
/// the app lock is on (`AppLock.setRecentsPrivate`). Screenshots still work.
pub fn set_recents_private(on: bool) {
    with_java("AppLock.setRecentsPrivate", |env, java| {
        env.call_static_method(
            &java.app_lock,
            jni_str!("setRecentsPrivate"),
            jni_sig!("(Z)V"),
            &[JValue::Bool(on)],
        )
        .map(drop)
    });
}
