// Picacho's iOS host app. The app is the Rust library (src/ios.rs, linked
// as libpicacho.a); this file only gives its windows scenes and frames, and
// hands the system's events to the Swift beside it (notifications,
// background refresh, shares).
//
// gpui-mobile runs embedded: it makes each window's view controller, and a
// scene puts it in its UIWindow. A CADisplayLink per scene asks GPUI for
// frames and pauses while GPUI has nothing to draw; GPUI's frame waker
// resumes it.
//
// Scenes (iPad multitasking, Stage Manager). An iPad shows each of
// Picacho's windows in a scene of its own; an iPhone has the one scene.
//
// - The mail window is the main window: it checks, sends and announces
//   mail, and Picacho's other windows draw from it. The first scene shows
//   it. A scene the person adds (App Exposé's +, Picacho dragged from the
//   Dock in Stage Manager) shows it too, moving it there, as an app with a
//   single window moves: Picacho has one mail window.
// - A window GPUI opens later (a message, or a message being written, in a
//   window of its own) gets a new scene, asked for with an activity naming
//   it (kWindowActivity). On an iPhone, which can't show one, it closes.
// - iOS may let a scene go while it is in the background and connect it
//   again later. Its window stays meanwhile (parked), and shows again when
//   the scene comes back; it closes when the person closes the scene
//   (`application:didDiscardSceneSessions:`). The mail window always stays.
// - When Picacho starts again, iOS restores the scenes the person had: the
//   mail window's, and message and draft windows', which Rust opens again
//   from the link this kept (`picacho_ios_window_link`,
//   `picacho_ios_open_scene`). A scene whose message or draft is gone goes,
//   as do those of windows not worth restoring (kTransientActivity).
// - URLs, notifications and Spotlight results go to the mail window's scene
//   (its activation conditions); the window takes what they ask for and
//   comes forward (`activate`), in a scene of its own if it has none.

#import <CoreSpotlight/CoreSpotlight.h>
#import <QuartzCore/QuartzCore.h>
#import <UIKit/UIKit.h>
#import <os/lock.h>

extern bool picacho_ios_start(void);
// gpui-mobile (src/ios/ffi.rs in its crate).
extern void gpui_ios_set_embedded(void);
extern void *gpui_ios_view_controller(void *window);
extern void gpui_ios_layout_view(void *window);
extern bool gpui_ios_request_frame(void *window);
extern void gpui_ios_set_frame_waker(void *window, void (*waker)(void *), void *context);
extern void gpui_ios_set_window_host(void (*opened)(void *, uint64_t, void *),
                                     void (*closed)(void *, uint64_t, void *),
                                     void (*activate)(void *, uint64_t, void *),
                                     void *context);
extern void *gpui_ios_window_for_id(uint64_t window_id);
extern void gpui_ios_window_set_visible(void *window, bool visible);
extern void gpui_ios_window_set_active(void *window, bool active);
extern bool gpui_ios_close_window(void *window, bool force);
extern bool gpui_ios_window_min_size(void *window, double *width, double *height);
extern void gpui_ios_will_terminate(void *app);

// The Swift side (packaging/ios/*.swift).
extern void picacho_ios_app_launched(void);
extern void picacho_ios_scene_started(void);
extern void picacho_ios_scene_backgrounded(void);
extern void picacho_ios_collect_shares(void);
// Push.swift: the device's APNs token (an NSData), or why there is none (an
// NSError); both unretained.
extern void picacho_ios_push_registered(void *token);
extern void picacho_ios_push_failed(void *error);
// Documents.swift: an email file (.eml, .msg) opened in Picacho; the NSURL
// iOS gave, unretained.
extern void picacho_ios_open_document(void *url);
extern bool picacho_ios_privacy_cover(void);
// The Rust library (src/ios.rs): something for the window to open, and a
// URL Picacho was opened with.
extern void picacho_ios_launch(const uint8_t *request, size_t len);
extern void picacho_ios_open_url(const uint8_t *url, size_t len);
// The app came to the front: what the Notification Service Extension wrote
// to the shared store meanwhile is read again (src/ios/push.rs).
extern void picacho_ios_became_active(void);
// Scenes (src/ios/scenes.rs): a restored scene's window, asked for; the
// restored scene a window opened for, and what would show it again; and
// Picacho coming to the front or leaving it.
extern bool picacho_ios_open_scene(uint64_t token, const uint8_t *link, size_t len);
extern uint64_t picacho_ios_window_token(void *window);
extern size_t picacho_ios_window_link(void *window, uint8_t *out, size_t capacity);
extern void picacho_ios_app_active(bool active);
// Defined here, for Rust (src/ios/scenes.rs) and Swift (Bridge.swift).
bool picacho_ios_supports_multiple_windows(void);
void picacho_ios_scene_failed(uint64_t token);
void *picacho_ios_presenting_controller(void);

// The longest link a window is restored from (launch::MAX_REQUEST).
static const size_t kMaxLink = 8 * 1024;
// The most windows kept for scenes iOS let go meanwhile; past this, the
// oldest closes.
static const NSUInteger kMaxParked = 8;
// How long a scene waits for its window (a restored message or draft, read
// and opened by Rust; a scene asked for): then it shows the mail window, or
// goes.
static const NSTimeInterval kWindowWait = 15;

// Opens `url`: a share the Share extension handed over
// (<scheme>://share/<id>) is taken here; an email file (.eml, .msg) is
// copied by Documents.swift; the rest go to Rust (src/ios.rs), which keeps
// `mailto:` links (Picacho as the default mail app) and widgets' links for
// the window, and sign-in redirects for the sign-in waiting on them.
static void openURL(NSURL *url) {
    if (url.isFileURL) {
        picacho_ios_open_document((__bridge void *)url);
        return;
    }
    NSString *scheme = url.scheme.lowercaseString;
    BOOL ours = [scheme isEqualToString:@"picacho"] ||
                [scheme isEqualToString:NSBundle.mainBundle.bundleIdentifier.lowercaseString];
    if (ours && [url.host isEqualToString:@"share"]) {
        picacho_ios_collect_shares();
        return;
    }
    NSData *bytes = [url.absoluteString dataUsingEncoding:NSUTF8StringEncoding];
    if (bytes != nil) {
        picacho_ios_open_url(bytes.bytes, bytes.length);
    }
}

// A Spotlight result chosen (src/manage/system_search/spotlight.rs): its
// identifier is the message's picacho:// link, which the window opens (and
// Rust checks, as any link). Other activities aren't Picacho's.
static void openActivity(NSUserActivity *activity) {
    if (![activity.activityType isEqualToString:CSSearchableItemActionType]) {
        return;
    }
    id link = activity.userInfo[CSSearchableItemActivityIdentifier];
    if (![link isKindOfClass:[NSString class]]) {
        return;
    }
    NSData *bytes = [(NSString *)link dataUsingEncoding:NSUTF8StringEncoding];
    picacho_ios_launch(bytes.bytes, bytes.length);
}

// The activities scenes are asked for and restored with (Info.plist's
// NSUserActivityTypes): a window GPUI opened (its id), the mail window, a
// window shown again from its link (a message, a draft), and a window not
// restored.
static NSString *activityType(NSString *suffix) {
    return [NSBundle.mainBundle.bundleIdentifier stringByAppendingString:suffix];
}
#define kWindowActivity activityType(@".window")
#define kMainActivity activityType(@".main")
#define kRestoreActivity activityType(@".restore")
#define kTransientActivity activityType(@".transient")

@class PicachoScene;

// Forwards the display link's ticks without keeping the scene alive (the
// link retains its target; the scene retains the link).
@interface PicachoTicker : NSObject
@property(nonatomic, weak) PicachoScene *scene;
@end

@interface PicachoScene : UIResponder <UIWindowSceneDelegate>
@property(nonatomic, strong) UIWindow *window;
@property(nonatomic, weak) UIWindowScene *windowScene;
@property(nonatomic, strong) CADisplayLink *link;
@property(nonatomic, weak) UIScreen *linkScreen;
// The token GPUI's frame waker names this scene by (see `wake`); 0 for none.
@property(nonatomic) uintptr_t wakerToken;
// The GPUI window shown, and its id (gpui-mobile's): 0 and NULL for none.
@property(nonatomic) uint64_t windowID;
@property(nonatomic) void *gpuiWindow;
// The scene is connected, on screen (foreground), and active.
@property(nonatomic) BOOL connected;
@property(nonatomic) BOOL inForeground;
@property(nonatomic) BOOL isActive;
// A restored scene waiting for Rust to open its window (0 for none), and
// the link it asked with.
@property(nonatomic) uint64_t awaitingToken;
@property(nonatomic, copy) NSString *awaitingLink;
// A restored window's link, for a scene that showed the mail window instead
// (it connected first): what it shows once the mail window moves.
@property(nonatomic, copy) NSString *wanted;
// Over the window while Picacho is away with the app lock on.
@property(nonatomic, strong) UIView *privacyCover;
- (void)tick:(CADisplayLink *)link;
- (void)wake;
@end

// The scenes connected, the one showing the mail window (nil while none
// does), and the mail window's id (0 before it opened).
static NSHashTable<PicachoScene *> *scenes;
static __weak PicachoScene *mainScene;
static uint64_t mainWindowID;
// Windows GPUI opened that await a scene: to be placed, and asked a scene for.
static NSMutableOrderedSet<NSNumber *> *pendingWindows;
static NSMutableSet<NSNumber *> *requestedWindows;
// Windows whose scenes iOS let go meanwhile, by session, oldest first.
static NSMutableDictionary<NSString *, NSNumber *> *parkedWindows;
static NSMutableArray<NSString *> *parkedOrder;
// Scenes on screen, and active: Picacho is in front while one is.
static NSHashTable<PicachoScene *> *foregroundScenes;
static NSHashTable<PicachoScene *> *activeScenes;
// Names restored scenes for Rust (`picacho_ios_open_scene`).
static uint64_t nextToken = 1;

static void prepareState(void) {
    if (scenes != nil) {
        return;
    }
    scenes = [NSHashTable weakObjectsHashTable];
    foregroundScenes = [NSHashTable weakObjectsHashTable];
    activeScenes = [NSHashTable weakObjectsHashTable];
    pendingWindows = [NSMutableOrderedSet orderedSet];
    requestedWindows = [NSMutableSet set];
    parkedWindows = [NSMutableDictionary dictionary];
    parkedOrder = [NSMutableArray array];
}

static PicachoScene *sceneShowing(uint64_t windowID) {
    if (windowID == 0) {
        return nil;
    }
    for (PicachoScene *scene in scenes) {
        if (scene.windowID == windowID) {
            return scene;
        }
    }
    return nil;
}

static PicachoScene *sceneAwaiting(uint64_t token) {
    if (token == 0) {
        return nil;
    }
    for (PicachoScene *scene in scenes) {
        if (scene.awaitingToken == token) {
            return scene;
        }
    }
    return nil;
}

// The open session iOS knows by `identifier`, connected or not.
static UISceneSession *sessionNamed(NSString *identifier) {
    for (UISceneSession *session in UIApplication.sharedApplication.openSessions) {
        if ([session.persistentIdentifier isEqualToString:identifier]) {
            return session;
        }
    }
    return nil;
}

static void destroySession(UISceneSession *session) {
    if (session == nil) {
        return;
    }
    [UIApplication.sharedApplication requestSceneSessionDestruction:session
                                                            options:nil
                                                       errorHandler:^(NSError *error) {
                                                         NSLog(@"Picacho: a window's scene didn't close: %@",
                                                               error.localizedDescription);
                                                       }];
}

// The scene the person is using (to open a new one beside).
static UIWindowScene *sceneInFront(void) {
    for (PicachoScene *scene in activeScenes) {
        if (scene.window.isKeyWindow) {
            return scene.windowScene;
        }
    }
    return mainScene.windowScene;
}

// Closes a window that has no scene and won't get one (forced: its scene is
// gone; a message being written saves its draft as it closes).
static void closeWindow(uint64_t windowID) {
    void *window = gpui_ios_window_for_id(windowID);
    if (window != NULL) {
        gpui_ios_close_window(window, true);
    }
}

// The window parked for `identifier`'s session, taken out.
static uint64_t takeParked(NSString *identifier) {
    NSNumber *parked = parkedWindows[identifier];
    if (parked == nil) {
        return 0;
    }
    [parkedWindows removeObjectForKey:identifier];
    [parkedOrder removeObject:identifier];
    return parked.unsignedLongLongValue;
}

static void forgetParked(uint64_t windowID) {
    for (NSString *identifier in [parkedWindows allKeysForObject:@(windowID)]) {
        [parkedWindows removeObjectForKey:identifier];
        [parkedOrder removeObject:identifier];
    }
}

// Asks iOS for a scene for a window GPUI opened. An iPhone can't show one:
// the window closes.
static void requestScene(uint64_t windowID) {
    UIApplication *app = UIApplication.sharedApplication;
    if (!app.supportsMultipleScenes) {
        closeWindow(windowID);
        return;
    }
    NSNumber *key = @(windowID);
    [requestedWindows addObject:key];
    NSUserActivity *activity = [[NSUserActivity alloc] initWithActivityType:kWindowActivity];
    activity.userInfo = @{@"window" : key};
    UISceneActivationRequestOptions *options = [UISceneActivationRequestOptions new];
    options.requestingScene = sceneInFront();
    UISceneSessionActivationRequest *request =
        [UISceneSessionActivationRequest requestWithRole:UIWindowSceneSessionRoleApplication];
    request.userActivity = activity;
    request.options = options;
    [app activateSceneSessionForRequest:request
                           errorHandler:^(NSError *error) {
                             NSLog(@"Picacho: no scene for a window: %@", error.localizedDescription);
                             dispatch_async(dispatch_get_main_queue(), ^{
                               if ([requestedWindows containsObject:key]) {
                                   [requestedWindows removeObject:key];
                                   closeWindow(windowID);
                               }
                             });
                           }];
    // A scene that never comes: the window doesn't stay unseen.
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(kWindowWait * NSEC_PER_SEC)),
                   dispatch_get_main_queue(), ^{
                     if ([requestedWindows containsObject:key] && sceneShowing(windowID) == nil) {
                         [requestedWindows removeObject:key];
                         closeWindow(windowID);
                     }
                   });
}

@interface PicachoScene ()
- (BOOL)showWindow:(uint64_t)windowID;
- (void)detachWindow;
- (void)takeMainWindow;
- (void)showMainOrGo;
- (void)awaitLink:(NSString *)link;
- (void)windowClosed;
- (void)updateActivationConditions;
@end

// Places the windows GPUI opened: in the restored scene waiting for one, in
// the mail window's scene when it has none (the recovery window replaced by
// the mail window), or in a scene asked for. Outside GPUI updates only.
static void placePendingWindows(void) {
    NSArray<NSNumber *> *pending = pendingWindows.array;
    [pendingWindows removeAllObjects];
    for (NSNumber *key in pending) {
        uint64_t windowID = key.unsignedLongLongValue;
        void *window = gpui_ios_window_for_id(windowID);
        if (window == NULL || sceneShowing(windowID) != nil) {
            continue;
        }
        PicachoScene *target = sceneAwaiting(picacho_ios_window_token(window));
        if (target == nil && mainScene != nil && mainScene.connected && mainScene.windowID == 0) {
            target = mainScene;
        }
        if (target != nil && [target showWindow:windowID]) {
            continue;
        }
        requestScene(windowID);
    }
}

// gpui-mobile's window host (`gpui_ios_set_window_host`). Opened and
// activate come in the middle of GPUI updates: their work waits for the
// main queue. Closed clears what refers to the window at once.
static void hostWindowOpened(void *window, uint64_t windowID, void *context) {
    (void)window;
    (void)context;
    [pendingWindows addObject:@(windowID)];
    dispatch_async(dispatch_get_main_queue(), ^{ placePendingWindows(); });
}

static void hostWindowClosed(void *window, uint64_t windowID, void *context) {
    (void)window;
    (void)context;
    NSNumber *key = @(windowID);
    [pendingWindows removeObject:key];
    [requestedWindows removeObject:key];
    if (windowID == mainWindowID) {
        mainWindowID = 0;
    }
    PicachoScene *scene = sceneShowing(windowID);
    if (scene != nil) {
        [scene windowClosed];
        return;
    }
    // Parked: its scene, gone meanwhile, goes for good.
    for (NSString *identifier in [parkedWindows allKeysForObject:key]) {
        UISceneSession *session = sessionNamed(identifier);
        dispatch_async(dispatch_get_main_queue(), ^{ destroySession(session); });
    }
    forgetParked(windowID);
}

static void activateWindow(uint64_t windowID) {
    UIApplication *app = UIApplication.sharedApplication;
    PicachoScene *shown = sceneShowing(windowID);
    if (shown != nil) {
        if (shown.isActive && shown.window.isKeyWindow) {
            return;
        }
        UISceneSessionActivationRequest *request =
            [UISceneSessionActivationRequest requestWithSession:shown.windowScene.session];
        [app activateSceneSessionForRequest:request errorHandler:nil];
        return;
    }
    // An iPhone's one scene comes back as the person opens Picacho.
    if (!app.supportsMultipleScenes || gpui_ios_window_for_id(windowID) == NULL) {
        return;
    }
    // The mail window without a scene: a new one, which shows it.
    if (windowID == mainWindowID) {
        UISceneSessionActivationRequest *request =
            [UISceneSessionActivationRequest requestWithRole:UIWindowSceneSessionRoleApplication];
        request.userActivity = [[NSUserActivity alloc] initWithActivityType:kMainActivity];
        [app activateSceneSessionForRequest:request errorHandler:nil];
        return;
    }
    // A parked window: its scene, connected again.
    for (NSString *identifier in [parkedWindows allKeysForObject:@(windowID)]) {
        UISceneSession *session = sessionNamed(identifier);
        if (session != nil) {
            [app activateSceneSessionForRequest:[UISceneSessionActivationRequest
                                                    requestWithSession:session]
                                   errorHandler:nil];
            return;
        }
    }
}

static void hostWindowActivate(void *window, uint64_t windowID, void *context) {
    (void)window;
    (void)context;
    dispatch_async(dispatch_get_main_queue(), ^{ activateWindow(windowID); });
}

// GPUI's frame wakers name their scenes by a token, never by a pointer:
// a pointer handed to Rust could be called with after its object was freed
// (a scene detached, a window closed), from any thread. A token whose scene
// is gone (forgotten, or the scene freed: the table holds it weakly) finds
// nothing.
static os_unfair_lock wakersLock = OS_UNFAIR_LOCK_INIT;
static NSMapTable<NSNumber *, PicachoScene *> *wakers;
static uintptr_t lastWaker;

static uintptr_t rememberWaker(PicachoScene *scene) {
    os_unfair_lock_lock(&wakersLock);
    if (wakers == nil) {
        wakers = [NSMapTable strongToWeakObjectsMapTable];
    }
    uintptr_t token = ++lastWaker;
    if (token == 0) {
        token = ++lastWaker;
    }
    [wakers setObject:scene forKey:@(token)];
    os_unfair_lock_unlock(&wakersLock);
    return token;
}

static void forgetWaker(uintptr_t token) {
    if (token == 0) {
        return;
    }
    os_unfair_lock_lock(&wakersLock);
    [wakers removeObjectForKey:@(token)];
    os_unfair_lock_unlock(&wakersLock);
}

// GPUI wants a frame (a view changed, an animation, typed text): `context`
// is the scene's waker token (see `rememberWaker`).
static void wake(void *context) {
    uintptr_t token = (uintptr_t)context;
    os_unfair_lock_lock(&wakersLock);
    // Retained here, under the lock, if it is still there.
    PicachoScene *scene = [wakers objectForKey:@(token)];
    os_unfair_lock_unlock(&wakersLock);
    if (scene == nil) {
        return;
    }
    if ([NSThread isMainThread]) {
        if (scene.wakerToken == token) {
            [scene wake];
        }
    } else {
        dispatch_async(dispatch_get_main_queue(), ^{
          if (scene.wakerToken == token) {
              [scene wake];
          }
        });
    }
}

// Picacho is in front while any of its scenes is active, and in the
// background once none is on screen.
static void noteActive(PicachoScene *scene, BOOL active) {
    BOOL was = activeScenes.count > 0;
    if (active) {
        [activeScenes addObject:scene];
    } else {
        [activeScenes removeObject:scene];
    }
    BOOL now = activeScenes.count > 0;
    if (was == now) {
        return;
    }
    picacho_ios_app_active(now);
    if (now) {
        // A share the extension couldn't open Picacho for.
        picacho_ios_collect_shares();
        // Mail a push brought while Picacho was away.
        picacho_ios_became_active();
    }
}

static void noteForeground(PicachoScene *scene, BOOL foreground) {
    BOOL was = foregroundScenes.count > 0;
    if (foreground) {
        [foregroundScenes addObject:scene];
    } else {
        [foregroundScenes removeObject:scene];
    }
    if (was && foregroundScenes.count == 0) {
        // Picacho left the screen: asks to be woken to check for mail.
        picacho_ios_scene_backgrounded();
    }
}

// The view controller a sheet is shown over (Bridge.swift): the mail
// window's while its scene is on screen, else none (the key window's).
void *picacho_ios_presenting_controller(void) {
    PicachoScene *scene = mainScene;
    if (scene == nil || !scene.inForeground) {
        return NULL;
    }
    return (__bridge void *)scene.window.rootViewController;
}

// Whether windows open in scenes of their own (src/ios/scenes.rs).
bool picacho_ios_supports_multiple_windows(void) {
    return UIApplication.sharedApplication.supportsMultipleScenes;
}

// The window restored scene `token` asked for won't open: the scene shows
// the mail window if nothing does, or goes. Called during a GPUI update.
void picacho_ios_scene_failed(uint64_t token) {
    dispatch_async(dispatch_get_main_queue(), ^{
      PicachoScene *scene = sceneAwaiting(token);
      if (scene == nil || scene.windowID != 0) {
          return;
      }
      scene.awaitingToken = 0;
      scene.awaitingLink = nil;
      [scene showMainOrGo];
    });
}

@implementation PicachoScene

- (void)scene:(UIScene *)scene
    willConnectToSession:(UISceneSession *)session
                 options:(UISceneConnectionOptions *)options {
    prepareState();
    self.windowScene = (UIWindowScene *)scene;
    self.connected = YES;
    [scenes addObject:self];
    [[NSNotificationCenter defaultCenter] addObserver:self
                                             selector:@selector(keyWindowChanged:)
                                                 name:UIWindowDidBecomeKeyNotification
                                               object:nil];
    [[NSNotificationCenter defaultCenter] addObserver:self
                                             selector:@selector(keyWindowChanged:)
                                                 name:UIWindowDidResignKeyNotification
                                               object:nil];

    // What the scene was opened for: a window GPUI opened (only one this
    // app asked a scene for), or what it showed before, from iOS's own
    // record of it (never from an activity another app or device handed
    // over).
    uint64_t asked = 0;
    for (NSUserActivity *activity in options.userActivities) {
        if ([activity.activityType isEqualToString:kWindowActivity]) {
            id window = activity.userInfo[@"window"];
            if ([window isKindOfClass:[NSNumber class]] &&
                [requestedWindows containsObject:window]) {
                asked = [window unsignedLongLongValue];
            }
        }
    }
    NSUserActivity *restored = session.stateRestorationActivity;
    NSString *restoredLink = nil;
    if ([restored.activityType isEqualToString:kRestoreActivity]) {
        id link = restored.userInfo[@"link"];
        if ([link isKindOfClass:[NSString class]] && [link length] <= kMaxLink) {
            restoredLink = link;
        }
    }
    BOOL transient = [restored.activityType isEqualToString:kTransientActivity];

    static BOOL started = NO;
    if (!started) {
        started = YES;
        // The first scene shows the mail window (or the recovery window),
        // whatever it showed before; a restored message or draft window's
        // scene shows it once the mail window has a scene of its own.
        mainScene = self;
        self.wanted = restoredLink;
        gpui_ios_set_embedded();
        gpui_ios_set_window_host(hostWindowOpened, hostWindowClosed, hostWindowActivate, NULL);
        // The mail cache (mail.sqlite3, readable mail) was placed, and kept
        // out of iCloud and computer backups, as the app launched (Push.swift).
        if (!picacho_ios_start()) {
            NSLog(@"Picacho did not start; see the log above.");
            return;
        }
        placePendingWindows();
        picacho_ios_scene_started();
    } else if (asked != 0) {
        // The window it was asked for (gone meanwhile: as a window not
        // restored).
        [requestedWindows removeObject:@(asked)];
        if (![self showWindow:asked]) {
            [self showMainOrGo];
        }
    } else if ([self showWindow:takeParked(session.persistentIdentifier)]) {
        // A scene iOS let go meanwhile, connected again: its window.
    } else if (restoredLink != nil) {
        [self awaitLink:restoredLink];
    } else if (transient) {
        // A window that isn't restored: its scene goes.
        [self showMainOrGo];
    } else {
        // A scene the person added, or the mail window's own: it shows the
        // mail window.
        [self takeMainWindow];
    }
    [self updateActivationConditions];

    // Connected for a link or an email file opened in Picacho.
    for (UIOpenURLContext *context in options.URLContexts) {
        openURL(context.URL);
    }
    // Started by choosing a Spotlight result.
    for (NSUserActivity *activity in options.userActivities) {
        openActivity(activity);
    }
}

// Shows GPUI's window `windowID` in this scene, with a display link of its
// own. False if there is no such window.
- (BOOL)showWindow:(uint64_t)windowID {
    void *gpuiWindow = gpui_ios_window_for_id(windowID);
    UIViewController *controller =
        gpuiWindow == NULL ? nil : (__bridge UIViewController *)gpui_ios_view_controller(gpuiWindow);
    if (controller == nil || self.windowScene == nil) {
        return NO;
    }
    // A view controller is in one window at a time.
    PicachoScene *other = sceneShowing(windowID);
    if (other != nil && other != self) {
        [other detachWindow];
    }
    if (self.windowID != 0 && self.windowID != windowID) {
        [self detachWindow];
    }
    forgetParked(windowID);
    self.awaitingToken = 0;
    self.awaitingLink = nil;
    self.windowID = windowID;
    self.gpuiWindow = gpuiWindow;
    if (self.window == nil) {
        self.window = [[UIWindow alloc] initWithWindowScene:self.windowScene];
    }
    self.window.rootViewController = controller;
    [self.window makeKeyAndVisible];
    // Stage Manager keeps the window at least as big as GPUI asked.
    double width = 0, height = 0;
    if (gpui_ios_window_min_size(gpuiWindow, &width, &height) && width > 0 && height > 0) {
        self.windowScene.sizeRestrictions.minimumSize =
            CGSizeMake(MIN(width, 4096.0), MIN(height, 4096.0));
    }
    // Lays it out for this scene's size and screen, and gives the scene
    // the window's title.
    gpui_ios_layout_view(gpuiWindow);
    forgetWaker(self.wakerToken);
    self.wakerToken = rememberWaker(self);
    gpui_ios_set_frame_waker(gpuiWindow, wake, (void *)self.wakerToken);
    [self startDisplayLink];
    gpui_ios_window_set_visible(gpuiWindow, self.inForeground);
    gpui_ios_window_set_active(gpuiWindow, self.isActive && self.window.isKeyWindow);
    if (self == mainScene) {
        mainWindowID = windowID;
    }
    return YES;
}

// Stops showing the window (it stays open), as the scene goes or the window
// moves to another.
- (void)detachWindow {
    void *gpuiWindow = self.gpuiWindow;
    [self.link invalidate];
    self.link = nil;
    forgetWaker(self.wakerToken);
    self.wakerToken = 0;
    if (gpuiWindow != NULL) {
        gpui_ios_set_frame_waker(gpuiWindow, NULL, NULL);
        gpui_ios_window_set_active(gpuiWindow, false);
        gpui_ios_window_set_visible(gpuiWindow, false);
    }
    self.gpuiWindow = NULL;
    self.windowID = 0;
    self.window.rootViewController = nil;
    self.window.hidden = YES;
}

// GPUI closed the window this scene showed (its pointer is gone): the
// scene stops drawing it at once, and goes, unless it is the mail window's
// (which waits for the window replacing it). In the middle of a GPUI update.
- (void)windowClosed {
    [self.link invalidate];
    self.link = nil;
    // The window is going (GPUI clears its waker itself): the token finds
    // nothing from now on, whenever it is called with.
    forgetWaker(self.wakerToken);
    self.wakerToken = 0;
    self.gpuiWindow = NULL;
    self.windowID = 0;
    __weak PicachoScene *weakSelf = self;
    dispatch_async(dispatch_get_main_queue(), ^{
      PicachoScene *scene = weakSelf;
      if (scene == nil || scene.windowID != 0) {
          return;
      }
      scene.window.rootViewController = nil;
      if (scene != mainScene) {
          destroySession(scene.windowScene.session);
      }
    });
}

// Shows the mail window here, moving it from the scene that showed it: that
// scene shows the window it was restored for, or goes.
- (void)takeMainWindow {
    PicachoScene *previous = mainScene;
    mainScene = self;
    [self updateActivationConditions];
    if (previous != nil && previous != self) {
        [previous detachWindow];
        [previous updateActivationConditions];
        NSString *wanted = previous.wanted;
        previous.wanted = nil;
        if (previous.connected && wanted != nil) {
            [previous awaitLink:wanted];
        } else if (previous.connected) {
            destroySession(previous.windowScene.session);
        }
    }
    if (mainWindowID != 0) {
        [self showWindow:mainWindowID];
    }
}

// A scene with nothing of its own to show: the mail window, if no scene
// shows it, else the scene goes.
- (void)showMainOrGo {
    if (mainWindowID != 0 && (mainScene == nil || !mainScene.connected)) {
        [self takeMainWindow];
    } else {
        destroySession(self.windowScene.session);
    }
}

// A restored window's scene: Rust reads the message or draft its link names
// and opens its window, which comes back for this scene
// (`picacho_ios_window_token`).
- (void)awaitLink:(NSString *)link {
    NSData *bytes = [link dataUsingEncoding:NSUTF8StringEncoding];
    uint64_t token = nextToken++;
    self.awaitingToken = token;
    self.awaitingLink = link;
    if (bytes == nil || !picacho_ios_open_scene(token, bytes.bytes, bytes.length)) {
        self.awaitingToken = 0;
        self.awaitingLink = nil;
        [self showMainOrGo];
        return;
    }
    __weak PicachoScene *weakSelf = self;
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(kWindowWait * NSEC_PER_SEC)),
                   dispatch_get_main_queue(), ^{
                     PicachoScene *scene = weakSelf;
                     if (scene != nil && scene.awaitingToken == token && scene.windowID == 0) {
                         picacho_ios_scene_failed(token);
                     }
                   });
}

// URLs, notifications and Spotlight results go to the mail window's scene.
- (void)updateActivationConditions {
    UIWindowScene *scene = self.windowScene;
    if (scene == nil) {
        return;
    }
    BOOL main = self == mainScene;
    UISceneActivationConditions *conditions = [UISceneActivationConditions new];
    conditions.canActivateForTargetContentIdentifierPredicate = [NSPredicate predicateWithValue:main];
    conditions.prefersToActivateForTargetContentIdentifierPredicate =
        [NSPredicate predicateWithValue:main];
    scene.activationConditions = conditions;
}

- (void)startDisplayLink {
    [self.link invalidate];
    PicachoTicker *ticker = [PicachoTicker new];
    ticker.scene = self;
    // The scene's screen's: an external display in Stage Manager has its own
    // refresh rate.
    UIScreen *screen = self.windowScene.screen;
    self.link = screen != nil ? [screen displayLinkWithTarget:ticker selector:@selector(tick:)]
                              : [CADisplayLink displayLinkWithTarget:ticker selector:@selector(tick:)];
    self.linkScreen = screen;
    // Up to the screen's rate (120 Hz on ProMotion); iOS lowers it when idle.
    self.link.preferredFrameRateRange = CAFrameRateRangeMake(30, 120, 120);
    self.link.paused = !self.inForeground;
    [self.link addToRunLoop:[NSRunLoop mainRunLoop] forMode:NSRunLoopCommonModes];
}

- (void)tick:(CADisplayLink *)link {
    if (!gpui_ios_request_frame(self.gpuiWindow)) {
        link.paused = YES;
    }
}

- (void)wake {
    if (self.gpuiWindow != NULL && self.inForeground) {
        self.link.paused = NO;
    }
}

// The window became key, or stopped being: GPUI's window in front follows.
- (void)keyWindowChanged:(NSNotification *)note {
    if (note.object != self.window) {
        return;
    }
    __weak PicachoScene *weakSelf = self;
    dispatch_async(dispatch_get_main_queue(), ^{
      PicachoScene *scene = weakSelf;
      if (scene.gpuiWindow != NULL) {
          gpui_ios_window_set_active(scene.gpuiWindow, scene.isActive && scene.window.isKeyWindow);
      }
    });
}

// The scene moved to another screen, or was resized (Stage Manager, Split
// View, rotation): the display link follows its screen.
- (void)windowScene:(UIWindowScene *)windowScene
    didUpdateCoordinateSpace:(id<UICoordinateSpace>)previousCoordinateSpace
        interfaceOrientation:(UIInterfaceOrientation)previousInterfaceOrientation
             traitCollection:(UITraitCollection *)previousTraitCollection {
    if (self.gpuiWindow == NULL) {
        return;
    }
    if (windowScene.screen != self.linkScreen) {
        [self startDisplayLink];
    }
    gpui_ios_layout_view(self.gpuiWindow);
}

// iOS let the scene go (it may connect it again later): its display link
// stops, and nothing calls into it any more. Its window stays, for when it
// comes back; the mail window stays for any scene.
- (void)sceneDidDisconnect:(UIScene *)scene {
    [[NSNotificationCenter defaultCenter] removeObserver:self];
    self.connected = NO;
    noteActive(self, NO);
    noteForeground(self, NO);
    [scenes removeObject:self];
    uint64_t windowID = self.windowID;
    [self detachWindow];
    self.window = nil;
    self.awaitingToken = 0;
    if (mainScene == self) {
        mainScene = nil;
    }
    if (windowID == 0 || windowID == mainWindowID) {
        return;
    }
    NSString *identifier = scene.session.persistentIdentifier;
    parkedWindows[identifier] = @(windowID);
    [parkedOrder removeObject:identifier];
    [parkedOrder addObject:identifier];
    while (parkedOrder.count > kMaxParked) {
        NSString *oldest = parkedOrder.firstObject;
        uint64_t oldestWindow = takeParked(oldest);
        closeWindow(oldestWindow);
        destroySession(sessionNamed(oldest));
    }
}

// What the scene shows, for when iOS restores it after Picacho ended: the
// mail window, a window's link (a message, a draft), or nothing to restore.
- (NSUserActivity *)stateRestorationActivityForScene:(UIScene *)scene {
    if (self == mainScene) {
        return [[NSUserActivity alloc] initWithActivityType:kMainActivity];
    }
    NSString *link = self.awaitingLink;
    if (self.gpuiWindow != NULL) {
        NSMutableData *bytes = [NSMutableData dataWithLength:kMaxLink];
        size_t length = picacho_ios_window_link(self.gpuiWindow, bytes.mutableBytes, bytes.length);
        link = length == 0 ? nil
                           : [[NSString alloc] initWithBytes:bytes.bytes
                                                      length:length
                                                    encoding:NSUTF8StringEncoding];
    }
    if (link == nil) {
        return [[NSUserActivity alloc] initWithActivityType:kTransientActivity];
    }
    NSUserActivity *activity = [[NSUserActivity alloc] initWithActivityType:kRestoreActivity];
    activity.userInfo = @{@"link" : link};
    return activity;
}

- (void)scene:(UIScene *)scene openURLContexts:(NSSet<UIOpenURLContext *> *)contexts {
    for (UIOpenURLContext *context in contexts) {
        openURL(context.URL);
    }
}

// A Spotlight result chosen while Picacho ran.
- (void)scene:(UIScene *)scene continueUserActivity:(NSUserActivity *)userActivity {
    openActivity(userActivity);
}

- (void)sceneWillEnterForeground:(UIScene *)scene {
    self.inForeground = YES;
    noteForeground(self, YES);
    if (self.gpuiWindow != NULL) {
        gpui_ios_window_set_visible(self.gpuiWindow, true);
        self.link.paused = NO;
    }
}

- (void)sceneDidBecomeActive:(UIScene *)scene {
    self.inForeground = YES;
    self.isActive = YES;
    [self.privacyCover removeFromSuperview];
    self.privacyCover = nil;
    if (self.gpuiWindow != NULL) {
        gpui_ios_window_set_visible(self.gpuiWindow, true);
        gpui_ios_window_set_active(self.gpuiWindow, self.window.isKeyWindow);
        self.link.paused = NO;
    }
    noteActive(self, YES);
}

- (void)sceneWillResignActive:(UIScene *)scene {
    self.isActive = NO;
    if (self.gpuiWindow != NULL) {
        gpui_ios_window_set_active(self.gpuiWindow, false);
    }
    noteActive(self, NO);
    // With the app lock on, a cover of UIKit's own over the window before
    // iOS pictures it for the app switcher: GPUI's privacy cover needs a
    // frame drawn, and the display link stops as Picacho goes to the
    // background, so the picture could show the mail.
    if (picacho_ios_privacy_cover() && self.privacyCover == nil && self.window != nil) {
        UIVisualEffectView *cover = [[UIVisualEffectView alloc]
            initWithEffect:[UIBlurEffect effectWithStyle:UIBlurEffectStyleSystemMaterial]];
        cover.frame = self.window.bounds;
        cover.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
        [self.window addSubview:cover];
        self.privacyCover = cover;
    }
}

- (void)sceneDidEnterBackground:(UIScene *)scene {
    self.inForeground = NO;
    self.isActive = NO;
    if (self.gpuiWindow != NULL) {
        gpui_ios_window_set_active(self.gpuiWindow, false);
        gpui_ios_window_set_visible(self.gpuiWindow, false);
    }
    self.link.paused = YES;
    noteForeground(self, NO);
}

@end

@implementation PicachoTicker
- (void)tick:(CADisplayLink *)link {
    PicachoScene *scene = self.scene;
    if (scene == nil) {
        [link invalidate];
        return;
    }
    [scene tick:link];
}
@end

@interface PicachoApp : UIResponder <UIApplicationDelegate>
@end

@implementation PicachoApp

// Before launching ends: where the store is, the notification center's
// delegate (a tap may have launched Picacho), the background refresh's
// handler and the push token asked for. iOS may launch Picacho in the
// background for any of them, without a scene.
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary<UIApplicationLaunchOptionsKey, id> *)options {
    prepareState();
    picacho_ios_app_launched();
    return YES;
}

- (UISceneConfiguration *)application:(UIApplication *)application
    configurationForConnectingSceneSession:(UISceneSession *)session
                                   options:(UISceneConnectionOptions *)options {
    UISceneConfiguration *config = [[UISceneConfiguration alloc] initWithName:@"Picacho"
                                                                  sessionRole:session.role];
    config.delegateClass = [PicachoScene class];
    return config;
}

// The person closed scenes (App Exposé, Stage Manager, a window's close
// button): the windows parked for them close too. (The mail window stays,
// for the next scene.)
- (void)application:(UIApplication *)application
    didDiscardSceneSessions:(NSSet<UISceneSession *> *)sceneSessions {
    prepareState();
    for (UISceneSession *session in sceneSessions) {
        uint64_t windowID = takeParked(session.persistentIdentifier);
        if (windowID != 0 && windowID != mainWindowID) {
            closeWindow(windowID);
        }
    }
}

// The device's APNs token, for instant notifications (Push.swift).
- (void)application:(UIApplication *)application
    didRegisterForRemoteNotificationsWithDeviceToken:(NSData *)deviceToken {
    picacho_ios_push_registered((__bridge void *)deviceToken);
}

- (void)application:(UIApplication *)application
    didFailToRegisterForRemoteNotificationsWithError:(NSError *)error {
    picacho_ios_push_failed((__bridge void *)error);
}

- (void)applicationWillTerminate:(UIApplication *)application {
    gpui_ios_will_terminate(NULL);
}

@end

int main(int argc, char *argv[]) {
    @autoreleasepool {
        return UIApplicationMain(argc, argv, nil, NSStringFromClass([PicachoApp class]));
    }
}
