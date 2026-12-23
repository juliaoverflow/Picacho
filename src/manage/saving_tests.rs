use super::*;
use std::io::Write as _;

struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let dir = crate::sys::temp_dir().join(format!("picacho-saving-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn files(&self) -> Vec<(String, String)> {
        let mut out: Vec<_> = crate::sys::fs::read_dir(&self.0)
            .unwrap()
            .map(|f| f.unwrap())
            .map(|f| {
                let text = crate::sys::fs::read_to_string(f.path()).unwrap_or_default();
                (f.file_name().into_string().unwrap(), text)
            })
            .collect();
        out.sort();
        out
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.0);
    }
}
fn text(text: &'static str) -> impl FnMut(&mut File) -> Result<()> {
    move |file: &mut File| Ok(file.write_all(text.as_bytes())?)
}

/// A file is replaced only where it was there to be agreed to, and is
/// still as it was.
#[test]
fn only_the_file_agreed_to_is_replaced() -> Result<()> {
    let dir = Dir::new();
    let path = dir.0.join("a.pdf");
    // Not there when chosen, and there since.
    let new = ChosenFile::now(path.clone());
    let other = ChosenFile::now(path.clone());
    save_as(&new, &mut text("first"))?;
    assert!(save_as(&other, &mut text("second")).is_err());
    assert_eq!(dir.files(), [("a.pdf".into(), "first".into())]);
    // Two agreed to replace it: the first does.
    let (one, two) = (ChosenFile::now(path.clone()), ChosenFile::now(path));
    save_as(&one, &mut text("third"))?;
    assert!(save_as(&two, &mut text("fourth")).is_err());
    assert_eq!(dir.files(), [("a.pdf".into(), "third".into())]);
    Ok(())
}

/// One that fails leaves what was there, and nothing beside it.
#[test]
fn a_save_that_fails_leaves_nothing() -> Result<()> {
    let dir = Dir::new();
    let path = dir.0.join("a.pdf");
    let mut fails = |file: &mut File| -> Result<()> {
        file.write_all(b"half")?;
        bail!("the connection broke")
    };
    assert!(save_as(&ChosenFile::now(path.clone()), &mut fails).is_err());
    assert!(save_in(&dir.0, "a.pdf", &mut fails).is_err());
    assert_eq!(dir.files(), []);
    crate::sys::fs::write(&path, "there")?;
    assert!(save_as(&ChosenFile::now(path), &mut fails).is_err());
    assert_eq!(dir.files(), [("a.pdf".into(), "there".into())]);
    Ok(())
}

/// A name taken, by a file or by a link leading nowhere, is numbered.
#[test]
fn names_taken_are_numbered() -> Result<()> {
    let dir = Dir::new();
    crate::sys::fs::write(dir.0.join("a.pdf"), "there")?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(dir.0.join("nowhere"), dir.0.join("a (2).pdf"))?;
    #[cfg(not(unix))]
    crate::sys::fs::write(dir.0.join("a (2).pdf"), "")?;
    let (path, ()) = save_in(&dir.0, "a.pdf", &mut text("new"))?;
    assert_eq!(path, dir.0.join("a (3).pdf"));
    assert!(!dir.0.join("nowhere").exists());
    Ok(())
}
