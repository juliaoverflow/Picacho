# Organization policies (managed deployment)

Organization policies (managed deployment): `manage/policy.rs` (tests in `policy_tests.rs`) reads the computer's read-only policy once per process (`current`, an `Arc<Policy>`;
tests set their own per thread with `policy::testing::set`, never the computer's): `/etc/picacho/policy.json` (and Flatpak's `/run/host/etc`), root-owned and not group/world-writable (`read_checked`, checked on the open file, bounded by `MAX_POLICY_BYTES`);
macOS's managed preferences through `/usr/bin/plutil -convert json`; Windows' `SOFTWARE\Policies\PinalTech\Picacho` under HKLM then HKCU (`registry`, turned into the same JSON by `registry_json`: DWORDs, strings, subkeys, ADMX lists as values named 1, 2, 3…;
template in `packaging/windows/policy`). Sources merge first-wins per top-level key (`merge`), and `parse` reads each key alone, case-insensitively, noting `Problem`s (bounded) instead of failing.
What it sets is enforced where each setting lives: `install` (from `Store::open`, once) gives the proxy to `proxy::set_managed` (`effective_profile`/`effective_accounts`: a default, or locked over the profile's and accounts' own;
`save` refuses while locked) and the authorities to `trust::set_managed_authorities` (beside the profile's in `Active`, `managed_from` checks them as Settings does);
`LockSettings::save` refuses turning the lock off and `effective_after` caps the time away;
`translate::keys::deepl`/`libretranslate` return nothing under `disable_external_ai`;
`CloudKind::available_here` and `Backend`'s sharer follow `cloud_allowed`; `automation::Gate` follows `disable_cli_automation`, `disable_mcp` and `automation_scope` (`AllowedAutomationScopes`, which a wrong name turns into `off` alone rather than nothing), and `display/applock_programs.rs` offers only `automation_scope_allowed` tiers;
`display/applock.rs` shows the passcode screen (`lock_setup_screen`, as locked) until a required lock has one, encrypts the database as the window opens (`enforce_database_encryption`) and refuses decrypting, and Settings → Privacy's `policy_group` lists it all;
the account setup's `apply_settings` takes `sso_for(email)`;
the composer offers `security_labels` (each written as an SIO-Label header, so an ADMX list or one text value can hold them: `parse_security_labels`).
