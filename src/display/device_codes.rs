//! The warning above mail that carries someone else's sign-in code
//! (`manage::device_codes`), in the reader and in a message's own window.
//! Each message is looked through once, in the background, when its text is
//! there.
use super::*;

/// Messages remembered; all are forgotten past it.
const MAX_CHECKED: usize = 2_000;

/// The lengths of the message's body, HTML and shown pictures, which change
/// as it downloads or is decrypted.
type Read = (usize, usize, usize);

#[derive(Default)]
pub(super) struct DeviceCodes {
    /// By message id: what was read, and the page it asks for a code at.
    checked: HashMap<String, (Read, Option<String>)>,
}

fn read_of(m: &Mail) -> Option<Read> {
    if matches!(m.folder, Folder::Sent | Folder::Drafts) || m.pending {
        return None;
    }
    let (body, html) = (m.body.as_deref(), m.html.as_deref());
    (body.is_some() || html.is_some()).then(|| {
        (
            body.map_or(0, str::len),
            html.map_or(0, str::len),
            m.inline.bytes(),
        )
    })
}

impl MailApp {
    /// What the warning about `m` says, if it asks for a sign-in code to be
    /// entered.
    pub(in crate::display) fn device_code_warning(&self, m: &Mail) -> Option<String> {
        let read = read_of(m)?;
        let (_, site) = self
            .sender_checks
            .device_codes
            .checked
            .get(&m.id)
            .filter(|(r, _)| *r == read)?;
        site.clone()
            .map(|site| t!("links-asks-for-a-sign-in-code", site = site))
    }

    pub(in crate::display) fn device_code_unchecked(&self, m: &Mail) -> bool {
        read_of(m).is_some_and(|read| {
            self.sender_checks
                .device_codes
                .checked
                .get(&m.id)
                .is_none_or(|(r, _)| *r != read)
        })
    }

    pub(in crate::display) fn check_device_code(&mut self, m: &Mail, cx: &mut Context<Self>) {
        let Some(read) = read_of(m).filter(|_| self.device_code_unchecked(m)) else {
            return;
        };
        let checked = &mut self.sender_checks.device_codes.checked;
        if checked.len() >= MAX_CHECKED {
            *checked = HashMap::new();
        }
        // Noted before it's known, so it isn't asked for again each frame.
        // Its pictures come after its text: a warning stays while they're read.
        let known = checked
            .remove(&m.id)
            .filter(|((body, html, _), _)| (*body, *html) == (read.0, read.1))
            .and_then(|(_, site)| site);
        checked.insert(m.id.clone(), (read, known));
        let (id, m, backend) = (m.id.clone(), m.clone(), self.backend.clone());
        cx.spawn(async move |this, cx| {
            let site = cx
                .background_executor()
                .spawn(async move {
                    crate::manage::device_codes::asked_for(
                        &m.subject,
                        m.body.as_deref().unwrap_or_default(),
                        m.html.as_deref(),
                        &m.inline,
                        || backend.attached_pictures(&m),
                    )
                })
                .await;
            if site.is_none() {
                return;
            }
            let _ = this.update(cx, |this, cx| {
                let checked = &mut this.sender_checks.device_codes.checked;
                if let Some((r, found)) = checked.get_mut(&id)
                    && *r == read
                {
                    *found = site;
                    // A message's own window doesn't follow the app's view.
                    cx.refresh_windows();
                }
            });
        })
        .detach();
    }

    pub(in crate::display) fn device_code_banner(
        &self,
        m: &Mail,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let text = self.device_code_warning(m)?;
        let spam = (m.folder != Folder::Junk).then(|| {
            self.button(
                "device-code-spam",
                t!("reader-move-to-spam"),
                "spam",
                Action::Apply(vec![m.id.clone()], Change::Move(Folder::Junk)),
                false,
                cx,
            )
            .into_any_element()
        });
        Some(
            self.banner(
                "device-code-banner",
                "warning",
                BannerStyle::Hued(Hue::Amber),
                text,
                spam,
            )
            .into_any_element(),
        )
    }

    /// The dev driver's `codemail`: the open message warned about, in memory
    /// only.
    #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
    pub(in crate::display) fn stage_device_code_mail(&mut self) {
        if let Some((id, read)) = self
            .selected_ref()
            .and_then(|m| Some((m.id.clone(), read_of(m)?)))
        {
            let site = Some("microsoft.com/devicelogin".to_owned());
            let checked = &mut self.sender_checks.device_codes.checked;
            checked.insert(id, (read, site));
        }
    }
}
