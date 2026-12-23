# Accessibility

Accessibility: shared controls (`MailApp::button`, `link`, `switch`, `segmented`, `settings_nav`, the composer's `icon_button`, window controls) set GPUI's AccessKit role, label, state and tab stop;
give new clickable `div`s a `role` and `aria_label` the same way (`spoken` turns a tooltip into a label).
Custom text elements expose their text as synthetic `TextRun` children with a text selection on their node, as `RichEditor` does (`display/rich_editor/a11y.rs`), and take AccessKit's text actions on that node.
Announce what appears on its own (notices, progress, errors) with `announce::announce(cx, text, Politeness)`: a live region (`aria_live`, gpui's patch 0004) drawn by every window root's `announce::live_regions` in the window in front for ten seconds, or the phone's own announcement.
Progress goes through `announce::progress`, which keeps quiet for short work and speaks at most every half minute.
An error shown where focus already is (a composer's, the lock screen's) can instead be a live region itself: `role(Role::Label)`, `aria_value(text)`, `aria_live(Live::Assertive)`.
On Android, GPUI's nodes are placed from the window's corner and AccessKit's from its host view's, which sits below the status bar where the window isn't edge to edge (Android 14 and older):
`GpuiInputActivity.trackA11yHostOffset` tells gpui-mobile how far apart they are, after each layout that moves the view.
