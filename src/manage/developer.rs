//! Settings → Developer: what it keeps besides Config (`sync::app_config`).
//!
//! The phone layout preview: a desktop showing the phone presentation in a
//! phone-sized window, with room left where a notched phone's bars would
//! be. Each choice saved here wins over its environment variable
//! (`PICACHO_MOBILE`, `PICACHO_MOBILE_TOP`, `PICACHO_MOBILE_BOTTOM`), which
//! stays the default. Kept in the store (`developer_preview`, this
//! computer's own: never backed up), and read when the window opens.
use super::store::Store;
use serde::{Deserialize, Serialize};
use std::sync::RwLock;

/// The store preference the preview's choices are kept in (JSON, `Preview`).
pub const PREVIEW: &str = "developer_preview";
/// The room left above and below when nothing says otherwise: an iPhone's.
pub const DEFAULT_TOP: f32 = 47.;
pub const DEFAULT_BOTTOM: f32 = 34.;
/// The most room either side may be given, in points.
pub const MAX_INSET: f32 = 200.;

/// The preview's choices made here; `None` is the environment's.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Preview {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom: Option<f32>,
}

impl Preview {
    fn parse(json: &str) -> Self {
        let mut p: Preview = serde_json::from_str(json).unwrap_or_default();
        let sane = |v: Option<f32>| v.filter(|v| v.is_finite() && (0. ..=MAX_INSET).contains(v));
        p.top = sane(p.top);
        p.bottom = sane(p.bottom);
        p
    }
}

static SAVED: RwLock<Option<Preview>> = RwLock::new(None);

/// Loads the preview's choices saved in `store` for this process.
pub fn load(store: &Store) {
    let saved = Preview::parse(&store.preference(PREVIEW).unwrap_or_default());
    *SAVED.write().unwrap_or_else(|e| e.into_inner()) = Some(saved);
}

/// The preview's choices made here.
pub fn saved() -> Preview {
    SAVED
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

/// Saves the preview's choices (none: forgets them), for the next window.
pub fn save(store: &Store, preview: Preview) -> anyhow::Result<()> {
    let preview = Preview::parse(&serde_json::to_string(&preview)?);
    if preview == Preview::default() {
        store.remove_preference(PREVIEW)?;
    } else {
        store.set_preference(PREVIEW, &serde_json::to_string(&preview)?)?;
    }
    *SAVED.write().unwrap_or_else(|e| e.into_inner()) = Some(preview);
    Ok(())
}

/// Whether `PICACHO_MOBILE` turns the preview on.
pub fn env_on() -> bool {
    std::env::var_os("PICACHO_MOBILE").is_some_and(|v| !v.is_empty() && v != "0")
}

fn env_inset(name: &str) -> Option<f32> {
    std::env::var(name)
        .ok()
        .and_then(|v| v.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite() && (0. ..=MAX_INSET).contains(v))
}

/// The room above and below without choices made here.
pub fn env_insets() -> (f32, f32) {
    (
        env_inset("PICACHO_MOBILE_TOP").unwrap_or(DEFAULT_TOP),
        env_inset("PICACHO_MOBILE_BOTTOM").unwrap_or(DEFAULT_BOTTOM),
    )
}

/// Whether the preview is on: as chosen here, else as the environment says.
pub fn preview_on() -> bool {
    saved().on.unwrap_or_else(env_on)
}

/// The room left above and below in the preview.
pub fn preview_insets() -> (f32, f32) {
    let saved = saved();
    let (top, bottom) = env_insets();
    (saved.top.unwrap_or(top), saved.bottom.unwrap_or(bottom))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_insets_are_left_out() {
        let p = Preview::parse(r#"{"on":true,"top":-3,"bottom":20.5}"#);
        assert_eq!(p.on, Some(true));
        assert_eq!(p.top, None);
        assert_eq!(p.bottom, Some(20.5));
        assert_eq!(Preview::parse(r#"{"top":1e9}"#).top, None);
        assert_eq!(Preview::parse("nonsense"), Preview::default());
    }
}
