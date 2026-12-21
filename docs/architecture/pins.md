# Pin to Top and conversations split or merged by hand

Pin to Top and conversations split or merged by hand: `manage/pins.rs` (`Backend::set_pinned`: the folder's limit, `pins::limit`, checked by `Store::pinned_in_folder`;
`Backend::server_pinned_ids` adding the server's own count; `Change::Pin` where the server keeps pins, `pins::server_keeps`, else `Store::set_local_pins`, by Message-ID and folder, shared as `pins::PINS_LIST` through `backend::shared` (`share_pins`, from the background monitor and the window's note sharing);
`LocalPins`, what the window looks up) and `manage/threading.rs` (`ThreadOverrides::thread_of`, the thread grouping goes by: a message's own override, the nearest message it replies to that has one, else the server's thread id;
`plan_split` and `plan_merge` work out what to write, `Plan::save` writes it). Both are the store's own (`store_pins.rs`: the partial index `pinned` over rows the server pins, `shared_pins` and `shared_pins_gone` by Message-ID and folder, `message_pins` for mail without a Message-ID with the triggers that keep a pin to its row and folder, `thread_overrides`), read with the Organizing preference into `Organizing::overlay`, never saved with it.
A pin the server keeps is `Mail::pinned` (`$Pinned` over IMAP and zero-access mail, `$pinned` over JMAP, PR_RENEW_TIME over Graph and EWS);
`conversation::belongs` takes each message's thread as `thread_of` gives it, and a manual conversation (`threading::MANUAL`) holds only what was put in it and the replies to that.
The window's side is `display/organize.rs` (`toggle_pin`, `thread_entries`, `save_thread_plan`, Settings → Rules & Layout's **Pinned messages per folder**).
