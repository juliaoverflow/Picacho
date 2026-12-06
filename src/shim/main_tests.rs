use super::*;
use std::fs;

/// A new, empty folder of this test's own under the system's temporary
/// folder, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!(
            "picacho-shim-{name}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        Scratch(fs::canonicalize(&dir).unwrap())
    }

    fn file(&self, rel: &str) -> PathBuf {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"").unwrap();
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn looks_beside_then_a_folder_up() {
    let shim = Path::new("/opt/Picacho/bin").join("picacho-cli");
    assert_eq!(
        candidates(&shim),
        [
            Path::new("/opt/Picacho/bin").join(APP),
            Path::new("/opt/Picacho").join(APP),
        ]
    );
    assert!(candidates(Path::new("")).is_empty());
}

#[test]
fn finds_the_app_beside_a_build() {
    let scratch = Scratch::new("beside");
    let shim = scratch.file("release/picacho-cli");
    let app = scratch.file(&format!("release/{APP}"));
    assert_eq!(find_app(&shim), Some(app));
}

#[test]
fn skips_itself_when_installed_under_the_apps_name() {
    // The installer's layout: `bin\picacho.exe` is the shim, the app is a
    // folder up.
    let scratch = Scratch::new("installed");
    let shim = scratch.file(&format!("Picacho/bin/{APP}"));
    let app = scratch.file(&format!("Picacho/{APP}"));
    assert_eq!(find_app(&shim), Some(app));
}

#[test]
fn finds_nothing_rather_than_itself() {
    let scratch = Scratch::new("alone");
    let shim = scratch.file(&format!("bin/{APP}"));
    assert_eq!(find_app(&shim), None);
    // A folder named as the app isn't it.
    fs::create_dir_all(scratch.0.join(APP)).unwrap();
    assert_eq!(find_app(&shim), None);
}

#[cfg(unix)]
#[test]
fn follows_a_link_on_path_to_the_shim() {
    let scratch = Scratch::new("linked");
    let shim = scratch.file("Picacho/picacho-cli");
    let app = scratch.file(&format!("Picacho/{APP}"));
    let link = scratch.0.join("bin/picacho");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&shim, &link).unwrap();
    assert_eq!(find_app(&link), Some(app));
}

/// The packaged launchers that run Picacho's command line (macOS's app
/// bundle, the Flatpak, the AppImage), run with stand-ins for the app.
#[cfg(unix)]
#[path = "launchers_tests.rs"]
mod launchers;
