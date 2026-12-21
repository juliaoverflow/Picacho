# Secondary colors

Secondary colors: `display/hues.rs`'s `Hue` (ten hues, each an `ink` for text and icons, a `solid` for marks and a `tint` mixed from the palette's `raised`;
`Colors::hues` holds the `Palette`, `Colors::dark` picks the built-in light or dark set;
`hues::tests` holds them to WCAG contrast on the built-in palettes). Themes give a hue's solid as `theme::Token::Hue*` (`hue_blue` …, the editor's "Other colors", `Token::HUES`);
`theme::resolve` then works every ink out again (`Palette::settle`: the solid where it reads at 4.5:1 on the surfaces and its tint, else moved toward the text color), and `contrast_issues` asks 3:1 of each solid on the surface.
They tell things apart so the accent is left for what's chosen, current or acted on: inbox categories (`categories::hue_of`: tabs, phone chips through `hued_chip`, rows' tags), people's initials (`Hue::person` by `person_index` of their name or address, the same everywhere), the sidebar's views (`AppView::hue`), the Summary's widgets, reader banners (`BannerStyle::Hued`), snoozed (violet) and waited-on (blue) marks, tasks under way and low priority (blue), and a calendar without a color of its own (`first_calendar_color`).
