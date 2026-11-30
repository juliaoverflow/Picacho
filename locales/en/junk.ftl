# src/manage/junk.rs, its server spam headers (src/manage/junk/headers.rs) and Settings → Rules & Layout's Junk Mail cards (src/display/junk.rs).

junk-section = Junk Mail

junk-filter-on-this-computer = Filter junk on this computer

junk-filter-on-this-computer-caption = Learns from the mail you move into and out of Spam, and moves new mail it’s sure is junk to Spam. It learns even while off.

junk-sensitivity = Sensitivity

junk-sensitivity-caption = How sure it must be before it calls mail junk.

junk-sensitivity-cautious = Cautious

junk-sensitivity-balanced = Balanced

junk-sensitivity-aggressive = Aggressive

junk-spare-known = Never junk mail from people you know

junk-spare-known-caption = People in your address book and people you’ve written to.

junk-mark-read = Mark junk as read

junk-reading-what-it-learned = Reading what it learned…

junk-taught = Taught { $spam } junk and { $ham } good so far.

junk-needs-more = It starts judging once it has { $spam } more junk and { $ham } more good to learn from.

junk-learning = Learning from the mail here…

junk-checking = Looking for junk in your inboxes…

junk-forgetting = Forgetting what it learned…

junk-learn-from-mail-here = Learn from Mail Here

junk-check-inboxes-now = Check Inboxes Now

junk-forget-what-it-learned = Forget What It Learned…

junk-forget-for-good = Forget for Good

junk-keep-it = Keep It

junk-learn-caption = Learn from Mail Here takes each account’s Spam as junk and the read mail in its inbox as good. What it learns stays on this computer, kept as scrambled fingerprints rather than words.

junk-trained = { $total ->
    [0] Nothing new to learn: the mail here was learned from already.
   *[other] Learned from { $spam } junk and { $ham } good messages.
}

junk-couldnt-learn = The junk filter couldn’t learn: { $e }

junk-swept = { $count ->
    [0] No junk found in your inboxes.
    [one] Moved 1 message to Spam.
   *[other] Moved { $shown } messages to Spam.
}

junk-couldnt-check = Junk couldn’t be moved everywhere: { $e }

junk-forgotten = The junk filter forgot everything it learned.

junk-couldnt-forget = The junk filter couldn’t forget: { $e }

junk-accounts = Accounts the Junk Filter Judges

junk-server-headers = Servers’ Spam Headers

junk-server-headers-caption = Mail servers that run a spam filter (SpamAssassin, Rspamd, Microsoft 365) write their verdict into each message. Believe it only for servers you know run one: anyone can write such headers. A server saying mail isn’t spam never keeps it out of Spam.

junk-trust-server = Move mail its spam filter calls spam to Spam

junk-score = Junk from score

junk-score-caption = Your own threshold for SpamAssassin’s, Rspamd’s and other scores. Microsoft’s spam confidence level follows its own.

junk-score-servers-own = Server’s verdict

junk-score-at-least = { $score } and up

junk-engine-spamassassin = SpamAssassin

junk-engine-rspamd = Rspamd

junk-engine-microsoft = Microsoft 365 and Exchange

junk-engine-other = Other spam flags

junk-server-says-spam = { $engine } on the server marked this message as spam.

junk-server-says-spam-score = { $engine } on the server marked this message as spam (score { $score }).
