# Writing a plugin

A Picacho plugin is a WebAssembly module and a manifest. It fills slots Picacho draws itself: a tab of the reader's side panel, badges on messages' rows, buttons in the composer's toolbar, and actions rules can run. What people see of it is in [usage/plugins.md](usage/plugins.md); this page is the interface of manifest version 1 (`"manifest_version": 1`). The code is `src/manage/plugins.rs` (events, grants, packages), `plugins/manifest.rs`, `plugins/ui.rs` (what a panel may hold), `plugins/host.rs` (the runtime) and `src/sync/plugin_http.rs` (web requests).

`plugins/github-issues` is a complete plugin in Rust: badges on GitHub's notifications, the issue or pull request beside the message, filing a message as an issue (from its panel, or by a rule), and a composer button whose permission is optional and asked for when pressed. Build and package it with:

```sh
rustup target add wasm32-unknown-unknown
cd plugins/github-issues
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/picacho_github_issues.wasm plugin.wasm
zip github-issues.zip plugin.json plugin.wasm
```

Any language that compiles to WebAssembly without WASI works (Rust, C, Zig, AssemblyScript, TinyGo with `-target=wasm-unknown`).

## The package

A folder named by the plugin's id (in the data folder's `plugins/`), or a `.zip` holding the two files at its top or in one folder:

- `plugin.json`, at most 64 KB.
- `plugin.wasm`, at most 16 MB.

## `plugin.json`

```json
{
  "manifest_version": 1,
  "id": "github-issues",
  "name": "GitHub Issues",
  "version": "0.2.0",
  "min_picacho_version": "0.2.0",
  "author": "Picacho",
  "description": "Shows the issue a GitHub notification is about.",
  "slots": {
    "panel": { "title": "GitHub" },
    "badges": true,
    "composer": [{ "id": "insert-issue", "label": "Insert the last issue filed", "icon": "github" }],
    "rules": [{ "id": "file", "label": "File as a GitHub issue" }]
  },
  "permissions": ["message.text", "message.label", "message.note"],
  "optional_permissions": ["draft.write"],
  "host_permissions": ["api.github.com"],
  "optional_host_permissions": [],
  "settings": [
    { "key": "repo", "label": "Repository", "placeholder": "owner/name" },
    { "key": "token", "label": "Access token", "secret": true }
  ]
}
```

`manifest_version` comes first: it names the manifest's format and the interface below, and Picacho reads it before anything else, so a plugin made for a newer format is turned away as such ("Made for a newer Picacho") rather than for fields it doesn't know. This Picacho reads version 1. Other unknown fields are refused.

| Field | |
| --- | --- |
| `manifest_version` | `1`. Required. |
| `id` | 1 to 48 lowercase letters, digits, `-` and `_`, starting with a letter or digit. A folder's name must be its id. |
| `name`, `version`, `author`, `description` | Shown in Settings. One line each, cut at 60, 32, 60 and 600 characters. |
| `min_picacho_version` | The oldest Picacho it runs on (`0.2.0`); older ones refuse to install it. |
| `slots.panel` | A tab of the side panel; `title` names the tab (the plugin's name if not given). |
| `slots.badges` | `true`: asked for badges for the rows shown. |
| `slots.composer` | At most 4 buttons: `id` (lowercase letters, digits, `-`, `_`), `label` (its tooltip and spoken name) and `icon`, one of `plug`, `link`, `external-link`, `tag`, `tags`, `ticket`, `bug`, `git-pull-request`, `github`, `check`, `star`, `calendar-plus`, `clock`, `file-text`, `user`, `package`, `receipt`, `sparkles`, `info`, `send`, `notebook-pen`, `sticky-note`, `globe`, `search`, `plus`. |
| `slots.rules` | At most 4 things a rule can have it do with a message (`id`, `label`): the rule form offers each as **Send to plugin**. |
| `permissions` | What it asks for when it's allowed (below). |
| `optional_permissions` | What it can do without: off until the person turns it on in Settings, or grants it when a press asks (`ask`). |
| `host_permissions`, `optional_host_permissions` | Hosts it may reach over HTTPS, at most 16 in all: a name (`api.github.com`) or every name under a domain (`*.atlassian.net`, not `atlassian.net` itself). No addresses, ports or bare names. |
| `settings` | At most 12 things to ask the person for: `key`, `label`, `placeholder`, and `secret` (kept in the keychain, never shown again). Values are at most 4 KB. |

At least one slot is needed. A permission or host is required or optional, not both.

### Permissions

| Name | Lets it |
| --- | --- |
| `message.text` | Read the open message's text (panel events), and a rule's message's (at most 256 KB). |
| `message.mark` | Mark a message read or unread, after a press in its panel or by a rule. |
| `message.star` | Star or unstar it. |
| `message.label` | Add a label or keyword. |
| `message.note` | Add to its note. |
| `draft.read` | Read the draft when one of its composer buttons is pressed (needs `slots.composer`). |
| `draft.write` | Write into the draft after one of its buttons is pressed (needs `slots.composer`). |

Every plugin with a panel, badges or rule actions sees messages' envelopes (who, to whom, subject, date, folder, marks); Settings says so. Settings lists each permission and host with a switch of its own once the plugin is allowed: required ones start on, optional ones off, and the person may turn any of them off. Each request says what's granted now (`granted`), and answers are checked against it, so a plugin should work with less than it asked for. Changing the slots, permissions, hosts or module asks for the plugin to be allowed again; the choices made of what it still asks for are kept.

## The module

It imports only these, from module `picacho` (anything else, WASI included, is refused):

| Import | |
| --- | --- |
| `respond(ptr: i32, len: i32)` | Its answer: `len` bytes of JSON at `ptr`. The last call wins. |
| `call(ptr: i32, len: i32) -> i32` | Asks Picacho for something (below). Returns the answer's length, kept until `result`. |
| `result(ptr: i32)` | Copies the last `call`'s answer to `ptr` (where the module made room for that length). |
| `log(ptr: i32, len: i32)` | A line on Picacho's error output, for the developer (at most 50 an event). |

and exports:

| Export | |
| --- | --- |
| `memory` | Its memory. |
| `picacho_alloc(len: i32) -> i32` | Room for `len` bytes; Picacho writes the request there. |
| `picacho_handle(ptr: i32, len: i32) -> i32` | Handles the request (JSON) at `ptr`; 0 when it answered. Anything else, or a trap, is a failure. |

Each event instantiates the module afresh: nothing in memory carries over. An instance has at most 64 MB of memory and a budget of work (about 2 billion instructions for an event the person waits on, 400 million for a batch of badges); past it, it's stopped. SIMD and other proposals beyond WebAssembly 2.0's are off.

## Requests

```json
{
  "manifest_version": 1,
  "event": "panel",
  "language": "en",
  "now": 1790000000,
  "granted": ["message.text", "message.label", "host:api.github.com"],
  "account": { "id": "…", "email": "me@example.com" },
  "message": { "id": "…", "message_id": "<42@example.net>", "from": "Ann <ann@example.net>", "sender": "Ann",
               "to": "…", "cc": "…", "reply_to": "…", "subject": "Order 42 is late", "date": "2026-09-21T10:00:00+00:00",
               "folder": "inbox", "size": 2048, "unread": true, "starred": false, "answered": false,
               "labels": [], "has_attachments": false, "thread_id": "…" },
  "text": "…"
}
```

`language` is the interface's (BCP 47), so a plugin can answer in it. `granted` is what it may do and reach now: permissions by name, hosts as `host:` and the host.

| `event` | When | Holds |
| --- | --- | --- |
| `panel` | Its tab is shown for a message (once the message stays open a moment), and again once the reader has the message's text if it was drawn without it. | `account`, `message`, `text` (with `message.text`). |
| `action` | A button of its panel was pressed. | As `panel`, and `action` (the button's) and `values` (each input's and select's value, by id). |
| `badges` | Rows are shown. | `messages`: up to 40 `{ "account", "message" }`, envelopes only. |
| `compose` | One of its composer buttons was pressed. | `button` (its id); with `draft.read`, `account` and `draft`: `{ "from", "to", "cc", "subject", "text" }`. |
| `rule` | A rule the person made runs one of its rule actions, once per message. | `account`, `message`, `text` (with `message.text`), `action` (the rule action's id), `direction` (`incoming`, or `sent` for rules applied after sending). |

Only accounts the person lets it see reach it.

## Answers

One JSON object, every field optional; an empty answer does nothing.

```json
{
  "panel": [ … nodes … ],
  "badges": { "<message id>": [{ "text": "PR #12", "tone": "info" }] },
  "actions": [{ "type": "label", "name": "GitHub #7" }, { "type": "note", "text": "Filed as https://…" }],
  "compose": [{ "type": "insert", "text": "https://…" }],
  "notice": "Filed as #7.",
  "open": "https://github.com/acme/widgets/issues/7",
  "ask": { "permissions": ["draft.write"], "hosts": [] }
}
```

| Field | Taken |
| --- | --- |
| `panel` | On `panel` and `action`: replaces what its tab shows. |
| `badges` | On `badges`, for messages it was asked about: at most 3 a message, 24 characters each. `tone`: `neutral`, `info`, `success`, `warning`, `danger`. |
| `actions` | On `action` and `rule`, as granted: `mark_read`, `mark_unread`, `star`, `unstar`, `label` (`name`), `note` (`text`, added to the message's note). At most 32. |
| `compose` | On `compose`, with `draft.write`: `insert` (`text`, at the caret, at most 64 KB), `set_subject` (`subject`), `add_to` and `add_cc` (`address`, one). |
| `notice` | A line shown as a notice (in the composer, under it). |
| `open` | On `action` and `compose`: an `http` or `https` page to open in the browser. |
| `ask` | On `action` and `compose`: optional permissions and hosts of its manifest it doesn't have. Picacho asks the person, naming each; granted, they hold from then on (press again to use them). |

What isn't allowed or understood is left out; the rest is done.

### Panel nodes

Picacho draws each in its own style; all text is plain. At most 200 nodes, nested 4 deep.

| `type` | Fields |
| --- | --- |
| `heading` | `text` |
| `text` | `text` (new lines kept), `style` (`body`, `muted`, `strong`, `mono`), `tone` |
| `field` | `label`, `value`: a label and its value on a row |
| `badge` | `text`, `tone` |
| `link` | `text`, `url` (`http` or `https`; others are left out) |
| `button` | `text`, `action` (sent back as `action`), `primary` |
| `input` | `id`, `label`, `value`, `placeholder`, `multiline` |
| `select` | `id`, `label`, `options` (`[{ "value", "label" }]`, at most 12), `value` |
| `divider` | |
| `row` | `children`: side by side, wrapping |
| `section` | `title`, `children`: a framed group |

Nodes of a type Picacho doesn't know are left out, so a plugin can use newer ones and still show on an older Picacho.

## Calls

`call` takes one JSON object; its answer is `{"ok": …}` or `{"error": "<code>"}`.

| Request | Answer |
| --- | --- |
| `{"op": "get", "key": "k"}` | The value it set, or `null`. |
| `{"op": "set", "key": "k", "value": "v"}` | `null`. A `null` value removes it. Keys up to 128 bytes, values up to 64 KB, 256 entries and 512 KB in all (`storage-full`). |
| `{"op": "setting", "key": "token"}` | The person's value for a setting of its manifest, or `null`. |
| `{"op": "http", "request": {"method": "POST", "url": "https://…", "headers": {…}, "body": "…"}}` | `{"status": 201, "headers": {…}, "body": "…"}` |

Web requests go only to its granted hosts over HTTPS, through the proxy set in Settings → Network, and never to this computer or its network; redirects aren't followed (`location` is in the headers); cookies aren't kept or sent. Methods: `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`. It can't set `Host`, `Cookie`, `Content-Length`, connection headers or `Proxy-*`/`Sec-*` ones. Bodies are text: at most 1 MB sent and 4 MB read. At most 8 requests an event, none after 45 seconds. Errors: `host-not-allowed`, `bad-url`, `local-network`, `bad-method`, `bad-header`, `too-large`, `too-many-requests`, `failed`.
