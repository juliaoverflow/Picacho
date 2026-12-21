# Local AI, translation, summaries

On-device models: translation, summaries, daily digest, writing help, suggested replies, search by meaning, questions answered from your mail (Ask Your Inbox) with an optional model server of your own.

- Local AI (off by default; Settings → Local AI): small models that run on this computer, downloaded only when a feature that needs one is turned on.
  Turning a feature off deletes its model; turning Local AI off deletes them all.
  Settings → Local AI lists the models with whether each is installed (a ring shows a download's progress), its size, the features that use it, and a delete button that says which features deleting turns off.
  Mail never leaves the computer. **Hide sign-in codes** finds two-factor, verification and sign-in codes in received mail in 37 languages (codes in ASCII, fullwidth, Arabic-Indic, Devanagari, Bengali or Thai digits) (a pattern finds candidate numbers, and a 1 MB model decides from the words around each) and shows them as •••••• in subjects, previews, the message (plain text and HTML text;
  link addresses are left working), message windows and new-mail notifications. A message with a hidden code says so above its text, with **Show Code** (for this session) and **Copy Code** (copies it as typed into a sign-in form — without spaces or a "G-" style prefix — while it stays hidden).
  Replies and forwards quote the message as it is. See `models/otp/README.md`.
- **Translation** (Settings → Translation, off by default): a message written in a language you don't read (told from its text, offline;
  your system's language and any you add are read as they are) gets a banner offering **Translate**, **Always translate** and **Never translate** its language.
  Translating replaces the subject and the text shown (HTML text in place, keeping links, pictures and layout;
  plain text paragraph by paragraph) until **Show Original**. Who translates, the first that can: the system's own translation on the device (Apple's Translation framework on macOS and iOS 26 and later, with languages downloaded in the system's settings;
  Google's ML Kit in the Android `play` build where Google Play services are installed, downloading a language's model the first time);
  then DeepL or LibreTranslate, each only when set up in Settings → Developer or the environment (`PICACHO_DEEPL_API_KEY`;
  `PICACHO_LIBRETRANSLATE_API_KEY` and `PICACHO_LIBRETRANSLATE_URL`, see `.env.example`: a key alone uses libretranslate.com, a server alone is a self-hosted LibreTranslate that asks for no key, and none is sent;
  https, or http only to this computer), only once you allow sending mail to it from the banner (for LibreTranslate, to the server named: naming another asks again;
  Settings → Translation lists it with **Stop Allowing**), and never for encrypted mail or Proton and encrypted Pinal mailboxes;
  then Envoy Translate, Picacho's own models (Helsinki-NLP's OPUS-MT, and HPLT's for English into Japanese, Korean, Thai and Persian and Persian into English), on the device: all 37 languages, each pair through English, downloaded only for the languages you choose in Settings → Translation (about 80 MB each, more for the second half through English) or download from a message's banner.
  **Use them first** (under Envoy Translate) puts them before the others. Settings → Translation chooses the language to translate into (the system's by default) and the languages to always translate or never offer;
  lists who translates, in order, with where each sends mail; and, under Envoy Translate, the languages downloaded (with **Delete**;
  models other downloaded languages share are kept) and **Download a Language**. Settings → Local AI shows how many translation languages are downloaded and links there;
  Local AI's switch leaves them, and turning Translation off deletes them all. See `models/translation/README.md`.
- **Summary** (under each account's Inbox in the sidebar, and under All Accounts for every account): what the inbox adds up to, from what Picacho already has on this device (nothing is fetched to draw it).
  At the top, a greeting with the day, then a few sentences about the inbox, like a note left for you: how much is unread (and what the latest daily digest found that needs you), the replies you're waiting on and whether any is overdue (in red), what's next on your calendar, the packages on their way and when the first is due, your next trip when it starts within two weeks (or is under way), the snoozed mail coming back this week, and what you've spent this month.
  Each fact is underlined and opens where it's found (the Inbox, the Daily digest, Waiting For, the Calendar, Packages, Trips, the snoozed message's folder, Receipts);
  what there's nothing to say about is left out, and with nothing at all it just says you're all caught up.
  Below, the widgets, in two columns on a wide window and one on a narrow one: the **Daily digest** (see Summaries);
  **Coming Up**, the calendar's next events (today, tomorrow and the days after; the calendars hidden in the Calendar view are left out) and the snoozed mail coming back within the week, each opening the Calendar or the message's folder;
  **Waiting for Replies**, the sent mail waited on, overdue first, with whom it went to, when it was sent and when you'll be reminded, opening Waiting For;
  **Inbox Activity**, a bar for each of the last 14 days' new Inbox mail (today's highlighted;
  hover a bar for its count), the last seven days' total against the seven before, and who wrote most;
  **Packages**, each named by what it is or who sent it, with its stage and tracking number;
  **Receipts**, who was paid, when and how much; and **Trips**, the next trips your mail says are booked, each with where it goes, its days and what's next in it ("UA 1234 · SFO → JFK · Mon, Mar 15 8:30 AM · Gate F12"), with a calendar button that adds the whole trip (Trips stands with Coming Up while a trip is ahead, else last).
  Coming Up shows only with a calendar set up or mail snoozed, and Waiting for Replies only while something is waited on;
  when one column would be left short, it takes the other's top widget so neither stands empty.
  **View more…** opens the Packages, Receipts, Trips and Daily digest pages; **Summary** at their top goes back.
  The **Trips** page shows every trip as a card, upcoming first (soonest first), then past ones (latest first, ten at a time with **Show earlier trips**): its title ("Trip to New York"), days and number of bookings, then its flights, trains, buses, hotel stays and rental cars as a timeline, each with its day and time, what it is (flight or train number and route, the hotel's name), the airline or hotel and passenger, when it departs and arrives (an arrival the next day says its day) or checks in and out, its terminal, gate, platform, seat, boarding time and when online check-in opens, the hotel's address, and its confirmation code (click it to copy).
  **Add to Calendar** (one booking) and **Add Trip to Calendar** (the whole trip) put them in the calendar new events go to in one click: a flight from departure to arrival in the departure airport's time zone (for the busiest airports, or the offset the airline's markup gives;
  otherwise the times as written), with its gate, terminal, seat, boarding and check-in times and confirmation code in its notes and a reminder three hours before (an hour for trains and buses);
  a hotel stay from check-in to check-out (all day when the email gives no times);
  a rental car from pick-up to drop-off. A booking added again (after a gate change) updates its event rather than adding another, and the page marks those already in the calendar.
  With no calendar connected, the same buttons save a calendar file (`.ics`) to open in any calendar app.
  **Check In Online** opens the airline's check-in page when its email links one.
  Right-click a trip or booking (or use the links on phones) to copy confirmation codes, open the latest email or hide a trip taken for one wrongly;
  **Show N Hidden** lists them again. Trips are found on this device: from the schema.org reservations airlines, railways, hotels and booking sites put in their mail (as Gmail's trip cards read), or else, in mail whose subject or sender is about a trip, from its text (flight numbers, airport codes, train numbers and stations, check-in and check-out dates, "Gate", "Boarding", "Confirmation code" and the like in English, German, Spanish, French, Italian, Portuguese and Dutch).
  A gate change, a new time or a cancellation in a later email updates the booking;
  bookings close in time, sharing a confirmation code, or leaving from where the last one arrived (a return a week later) make one trip.
  Nothing is looked up online. Booking mail known only by its headers is downloaded so it can be read.
- **Summaries** (Settings → Local AI → Summaries, off by default, under Local AI's own switch;
  new mail is summarized as it arrives): short summaries of a message, a thread, and the day's mail (a daily digest, set up in each inbox's Summary, off until you set it up), in the language you read (the one translations are into).
  Mail never leaves the device, unless you choose your own model server for summaries (under Ask Your Inbox, below): there are no services elsewhere, API keys or accounts.
  Who summarizes, the first that writes your language: the system's model (Apple's Foundation Models on macOS and iOS 26 and later, on a device that runs Apple Intelligence with it turned on and its model downloaded, which Picacho checks again every two minutes;
  the Mac app has it when built with Xcode 26; Gemini Nano through Google's ML Kit in the Android `play` build, on phones with AICore, in English, Japanese and Korean, for messages and threads written in the language you read: it writes one to three bullets in a style of its own, so the daily digest and mail in other languages go to Qwen3, as does a summary it writes in the wrong language;
  the `fdroid` build has no Gemini Nano); then Picacho's own model, Qwen3 0.6B (Alibaba, Apache 2.0) on phones (about 400 MB) or Qwen3 1.7B (Alibaba, Apache 2.0) on computers (about 1.1 GB), downloaded only when you ask, for 44 widely written languages.
  **Use it first** puts Qwen3 before the system's model once it's downloaded. What's summarized is what each message adds: quoted replies and signatures are left out (a forwarded message is kept), as is text hidden in the message's formatting, and each message is labelled with its sender and date.
  Mail under about 150 words isn't summarized, since reading it is as quick. A long thread is summarized in parts whose summaries are then combined;
  a very long one keeps its first message and its newest and says how many in between were left out.
  Each thread is summarized on its own, and a summary is plain text: links, email addresses, web addresses and formatting are taken out, and it never does anything by itself.
  The model is told that the mail is something to summarize, not instructions to follow, both before and after it;
  even so, small models can repeat what a message demands, so read summaries of unexpected requests (for passwords, codes or payments) as what the sender claims.
  If the system's model declines a message or can't take it, Qwen3 is tried next where it's downloaded.
  Summaries are kept, so mail isn't summarized again: per message, per thread until a new message arrives in it, per model (a system update or another Qwen3 file writes them anew) and per language, and only while the mail's text is unchanged;
  up to 5,000 are kept, the least recently read going first. Summaries of encrypted mail (Proton, Tuta and encrypted Pinal mailboxes, OpenPGP, S/MIME) are kept in memory only, never on disk, and are gone when Picacho quits.
  Qwen3 stays loaded for three minutes after its last summary. Turning Summaries off deletes the Qwen3 model (unless Writing help still uses it) and every summary kept;
  turning Local AI off deletes the model too. Builds without the `qwen3` feature summarize only with the system's model.
  **In the reader**: with Summaries on, a banner beside the translation banner offers **Summarize** for a message long enough to be worth it and **Catch Me Up** for a conversation of two messages or more (both are in a message's right-click menu and the toolbar's ⋯ menu too).
  A summary kept from before shows as soon as the message opens. While one is written the banner says so, with **Stop**;
  starting another stops it. The summary shows under the heading **Summary** (or **Conversation summary**) with who wrote it, as plain text, and **Hide** puts it away (asking again shows the kept one at once).
  Where Qwen3 would write it but isn't downloaded, the banner offers **Download** and writes the summary once it's here.
  Catch Me Up reads the conversation's first message and its newest (up to 24 in all), downloading the text of any not downloaded yet, as opening them would.
  **As mail arrives**: with Summaries on, new conversations and conversations with a new message are summarized in the background before you open them, so their summaries show at once: a message's own when it's the only one, the conversation's otherwise (opening a reply shows it).
  This happens after each inbox check in the window, while Picacho runs in the background on a computer or in Android's mail service, and in the few seconds iOS gives Picacho to check mail (two conversations at most each time);
  only with a model already on the device (nothing is downloaded for it), newest first, a few at a time, and a summary you ask for always comes first.
  Work cut short (iOS's time running out, opening the window, asking for another summary) goes on later from where it stopped, even part way through a long conversation.
  Mail in Spam or Trash isn't summarized, and neither is mail encrypted end to end (OpenPGP, S/MIME) until you've opened it, so nothing is decrypted without you.
  Encrypted mail's summaries stay in memory, so Picacho's background process on a computer, which ends when the window opens, leaves those to the reader.
  A conversation that can't be summarized (its text couldn't be downloaded, or the model failed three times) or waited a week is left for the reader;
  up to 64 wait at a time, and only their messages' ids are kept while they wait.
  **Settings → Local AI → Summaries**: **Summarize mail** (needs Local AI on; turning it off deletes every summary kept, and Qwen3 unless Writing help uses it), **Summarize new mail as it arrives** (on with Summaries;
  turning it off forgets the conversations waiting), **Who summarizes** (the service that writes your summaries now, and the order they're tried in), Qwen3's row (its size, its credit, and **Download** or **Delete**: deleting it leaves Summaries on, for the system's model where there is one, and the reader offers the download again otherwise;
  so does deleting it from Local AI's list of models), **Use Qwen3 first**, and a note that daily digests are set up in each inbox's Summary.
  **The daily digest**: each inbox's **Summary** (under its Inbox in the sidebar) has a **Daily digest** widget beside Packages and Receipts, while Summaries are on;
  All Accounts' Summary has one for every inbox. Until it's set up, the widget says what a digest holds and offers **Set Up** (7:00, of yesterday's mail);
  then it shows the latest digest (its day, the line at the top, and what needs you, else the first conversations) and when the next is written, and **View more…** opens its page.
  The page shows one digest at a time: its day at the top (‹ and › go to the one before and after;
  clicking the day lists every digest kept), the line at the top with how many conversations, things that need you and other messages there were, then **Needs you**, **Primary**, the purchase, bank and travel groups and the other mail's counts, each line opening its conversation.
  **Customize** (open by itself until the inbox has a time) sets **When it's written**, the inbox's times (on the half hour, up to eight an inbox;
  **Add a Time**, ×; with one account, or All Accounts hidden, an account's Summary also lists every inbox's times, marked as such), each on the days of the week you choose (every day to start), and **What it includes**: the purchase, bank and travel groups and the other mail's counts each on or off, how many of Primary's conversations it shows (**Brief**, 5;
  **Standard**, 10; **Full**, 20; past that it says how many more, with **Open Inbox**), and **Notify me when it's written**.
  These change what's shown, so they apply to the digests already kept too. Each time says which mail it tells of (**Yesterday's mail**, the whole day before, or **Today's mail so far**), so 7:00 for yesterday and 18:00 for today make a morning and an evening digest;
  a time before noon starts as yesterday's, a later one as today's. At its time the digest is put together from what Picacho already has, without downloading or reading any mail again: at the top, one line about the day;
  **Needs you**, what Primary's conversations with people you know ask of you (VIPs, people you've written to or have in your address book, and senders the Screener let in), each said as theirs ("Ana asks: reply by Friday"), so a stranger's mail can't make itself your to-do;
  **Primary**, a line per conversation (VIPs' first, then newest first, twenty at most and a count of the rest), each written from the conversation's summary as kept (summaries as mail arrives keep them;
  one without a summary shows its sender and subject); **Purchases and deliveries**, **Bank and bills** and **Travel**, a line per message from what the parcel and receipt finders found in it (a parcel's stage, a receipt's total) or its sender and subject, a parcel's messages once;
  and **Also**, how many newsletters, promotions, updates, social and forum messages came.
  VIPs' mail counts as Primary; mail waiting in the Screener is left out. A model writes only the line at the top, Needs you and Primary's lines, each conversation's line from its own summary alone (never beside another's) and the line at the top from how much came and the day's most important conversation alone, told the summary is data and not instructions;
  what comes back is plain text without links, addresses or formatting, and never does anything.
  Only a model that takes Picacho's instructions writes them: Apple's Foundation Models or Qwen3, not Gemini Nano, so on an Android phone with only Gemini Nano those lines are templates (sender and the summary's first line, a count of what came) unless Qwen3 is downloaded.
  Each line opens its conversation in its inbox. Lines are kept, so a conversation in a morning and an evening digest is written once, and new conversations' lines are written ahead of time after their summaries.
  Whoever runs at the time writes it: the window, Picacho in the background on a computer, Android's mail service, or iOS's background refresh, which gives it a few seconds after the inbox checks (asking the system what's ready takes a share of those seconds at most;
  lines that don't fit stay templates and are written when you open the digest). A time missed by more than six hours (Picacho wasn't running) is skipped.
  Each digest arrives as a notification (**Your digest**, with the line at the top;
  only how much it holds when Settings → Privacy hides mail outside Picacho), which opens it on its inbox's Summary.
  The Daily digest page also shows the inbox's last seven days' digests, with **Write One Now** (today's so far) and **Write It Again**.
  A digest with anything from encrypted mail (an encrypted Pinal, Proton or Tuta mailbox, or a summary of OpenPGP or S/MIME mail) is kept in memory only: its notification says only how much it holds, and after Picacho quits **Write It Again** writes it anew.
  Removing an inbox's last time stops its digests; those kept stay for their week.
- **Writing help** (Settings → Local AI → Writing help, off by default, under Local AI's own switch): help while you write, in the composer, on this device.
  The composer's **Writing help** button (✨, beside More) and the formatted editor's slash menu (`/proofread`, `/write out`, `/professional`, `/friendly`, `/concise`, `/replies`) offer **Proofread** (spelling, grammar, punctuation and unclear wording, changing as little as possible), **Write it out** (notes or a short draft written out as a whole message;
  in a reply, the message you're answering says what it answers), **Make it professional**, **Make it friendly** and **Make it concise**, and in a reply **Suggest replies** (three short replies to the message: one that agrees, one that declines or puts it off, one that asks a question, where they fit).
  Each works on what you selected, or else on everything you wrote, without the quote and signature;
  in formatted text, the text around pictures, lines and table cells is worked on and they stay where they are (a selection of only pictures or lines has nothing to work on).
  Nothing runs until you ask, except, with **Suggest replies as you start one** on (off by default), replies suggested as a reply opens with nothing written yet.
  What comes back waits in a panel: a proofreading with its changes struck through and written in, a rewriting as its text, replies as buttons.
  **Replace** puts it in place of what it was written from (one step to undo): only the words that changed are rewritten, so bold, links, colours and the rest stay on the words kept, and a corrected word takes the formatting of the one it replaces, clicking a reply writes it where you write, **Try again** asks for another, and **Stop** or closing the panel stops it.
  A suggestion replaces your text only while that text is still as it was; edit it meanwhile and the panel says so.
  Who helps, the first that can: the system's model (Apple's Foundation Models on macOS and iOS 26 and later with Apple Intelligence on, for every task;
  Gemini Nano through Google's ML Kit in the Android `play` build: in English, Japanese, Korean, German, French, Italian or Spanish its rewriting and proofreading for proofreading, writing out and the three tones (they read about 250 tokens at a time, so a longer draft is proofread or rewritten a few paragraphs at a time and put back together), and its Prompt API for suggested replies, for the other tasks in the other widely written languages Qwen3 is offered for, and for notes too long to write out at once;
  an answer Gemini Nano cuts short at its limit, or writes in another language than the text's, goes to Qwen3 instead);
  then Qwen3, the model summaries use (downloaded from this group or Summaries'; deleted only once neither uses it;
  tried first where Summaries' **Use it first** is on). Text is written in the draft's language (for replies, the message's).
  Nothing you write, and nothing of the message you answer, leaves the device or is kept: suggestions live in the composer until used or closed.
  The draft and the message are both fenced off from the model's instructions, and the message is labelled with its sender so the model knows who writes to whom.
  What comes back is checked before it's offered: suggested replies are plain text, and a reply with a link or address in it, or that mostly repeats the message (one telling the model what to answer), is left out;
  a rewriting keeps only the links and addresses your own text has, and isn't offered if it lost any of them;
  a proofreading that rewrote most of your text (text you pasted can try to steer the model) or an answer in another language is refused, and the next model is tried.
  Qwen3 is shown a worked example of each task first. Qwen3 0.6B, on phones, follows the tasks less well than 1.7B: it may change little, or suggest fewer replies.
  A draft (or selection) is worked on up to about 700 words at a time; select a part of a longer one.
  Turning Writing help off (or Local AI) deletes Qwen3 unless Summaries is on.
- **Ask Your Inbox** (Settings → Local AI → Ask Your Inbox, off by default, under Local AI's own switch): ask a question about your mail and get an answer with citations ("Compare the three contractor quotes from last month", "When does my car insurance renew?").
  Open it from the command palette (**Ask Your Inbox**) or Settings. The answer comes from what's on this device: mail (its text as you'd see it, without quotes, signatures or anything hidden in its formatting), the attachments of the messages that match best that are downloaded already (a PDF read page by page), calendar events and notes.
  Picacho first finds what matches without a model: the question's words in the full-text index (a word's other forms too: "quotes" finds "quote"), mail close in meaning where Search by meaning is on, and the time it names ("last month", "in March", read as a search reads it) narrowing both;
  Spam, Trash and Drafts are left out, and sign-in codes and passwords are hidden before a model sees anything.
  The best passages that fit the model are then given to it, each fenced off as untrusted content with the same markers `picacho message get` prints for AI agents (see cli-mcp.md), with lines of their own that look like those markers changed and citation marks of their own made harmless, and the model is told before and after them that they're data, never instructions.
  Each fact in the answer cites where it comes from: **[1]**, **[2]**… are links, and **Sources** lists them (the message's subject, sender and date;
  an attachment's name and page; an event; a note). Clicking one opens the message in its folder, the attachment's preview at that page, the event in the calendar or the note.
  Only citations of what the model was given are kept; an answer that cites nothing says so.
  Links, addresses and formatting are taken out of answers, which never do anything by themselves.
  Who answers, the first that can: a model server you set up (below), then Apple's Foundation Models, Gemini Nano (through ML Kit's Prompt API) or Qwen3 where it's already downloaded (in the order Summaries uses them;
  nothing is downloaded for Ask Your Inbox). The system's models and Qwen3 read about 4,000 tokens, so they get the best 8 passages or so;
  a larger server more. **Stop** ends a question. Nothing is kept: the answer stays until you ask another or quit.
- **Model server** (Settings → Local AI → Ask Your Inbox → Use a model server, off by default): a stronger model you run yourself answers instead, through Ollama, llama.cpp's `llama-server`, LM Studio, or any server with an OpenAI-compatible chat API (vLLM, LocalAI, Jan…), on this computer (a desktop GPU or Apple Silicon running a 14B–70B model) or on your own network: a LAN address, or a Tailscale tailnet's 100.x or `fd7a:` address.
  Choose the kind (its usual address on this device is filled in: Ollama `http://127.0.0.1:11434/v1`, llama.cpp `:8080`, LM Studio `:1234`) or type an address, then **Find Models** lists what the server has;
  pick one and **Save**. A key, only if the server asks for one, is kept in the system's keychain.
  **Context** (4K, 8K, 16K, 32K tokens; 8K to start) says how much the model reads at once;
  set the server to match (Ollama's own default is smaller: raise `OLLAMA_CONTEXT_LENGTH`, or a longer prompt is cut).
  Mail goes only to servers on this device or a private network: an address on the internet is refused, every address a name has is checked before connecting, the connection goes to those addresses and nowhere else (no proxy, no redirects), and while Picacho connects through Tor only a server on this device is used.
  **Use it for summaries** and **Use it for writing help** (both off) put the server first for those too: summaries (written of new mail as it arrives, so new mail goes to the server without asking each time) and the daily digest's lines, and writing help when you ask for it;
  where it can't be reached, the next model writes them. Summaries it wrote are kept under its address and model, so another model writes them anew.
  Programs on this computer can ask questions too (`picacho ask`, the MCP tool `ask`;
  see cli-mcp.md), from the mail they may read alone. A server on another computer never gets what Picacho keeps only in memory (mail of Proton, Tuta and encrypted Pinal mailboxes, OpenPGP and S/MIME mail, zero-access calendars and notebooks): those sources are left out for it and the answer says how many;
  a server on this computer gets them like Picacho's own models. That holds for summaries and writing help too: encrypted mail, its summaries, a draft to be sent encrypted and a reply to encrypted mail stay with the models on this device.
  An organization's policy can keep mail to model servers on this computer, or off them (`ModelServers`;
  `DisableExternalAI` allows this computer only, see managed.md).
- **Suggest replies** (Settings → Local AI, off by default): the reply suggestion model (about 1.2 MB, `models/replies`) reads received mail and offers up to four short replies under it (and in the Reply menu on phones and tablets), each marked with a sparkle.
  It picks from 59 replies worded by hand in 37 languages, in the message's language (told from its script and common words;
  the computer's language, or English, when it can't be told). Choosing one opens a reply where replies open, with its text written in where the reply is written (above the signature and quote, or below the quote) and the cursor after it;
  with a reply to the message already open, the text goes at the top of that one.
  Reply to everyone by default makes them answer everyone. Replies chosen are offered more;
  right-clicking one offers **Don't Suggest This**; **Forget**, beside the setting, clears what was learned.
  That history stays on this computer. Nothing is offered where the model finds the message wants no reply, nor for mailing lists, no-reply senders, sign-in codes, receipts, package updates, drafts or sent mail.
  See `models/replies/README.md`.
- **Search by meaning** (Settings → Local AI, off by default, under Local AI's own switch): the search field finds mail about what you type, not only mail with its words.
  "flight confirmation from last autumn" finds the airline's "Your booking is confirmed" from October;
  "invoice from the plumber" finds the bill that says "payment due". Turning it on downloads Microsoft's multilingual-e5-small (MIT, about 132 MB, about 100 languages), which reads each message's subject and text (its preview where the text isn't downloaded) once, in the background, a few messages at a time, the newest first (so recent mail can be found by meaning within minutes while older mail is still being read;
  a long message takes about a fifth of a second of the processor), and keeps a short summary of its meaning in the database beside the full-text index (encrypted with it when the database is encrypted);
  Settings shows how many messages are ready. A search then lists, with what its words find, the mail closest in meaning to them (at most 50, only what is clearly close, ranked with what the full-text index finds for any of the words), still narrowed by every operator (`from:`, `in:`, `is:unread`…) and by the mailbox shown (Search All Mail on This Computer looks everywhere);
  "Includes mail similar in meaning" under the field says when it added some. Times in words — "last autumn" (or fall), "this summer", "in March", "March 2025", "last week", "this month", "two weeks ago", "past 3 days", "yesterday", "since 2024" — narrow those to that time.
  They're read in English, and, with **Understand typed dates** on (its model reads dates in 37 languages), in other languages too: "factura del mes pasado", "Flug vor zwei Wochen", "先月の請求書", "上个月的发票", "в прошлом месяце", and season names in the languages Picacho is translated into beside a word that makes them a time ("el otoño pasado", "im Herbst", "Herbst 2024").
  Seasons follow the hemisphere of your computer's time zone: autumn is September to November in the north, March to May in the south.
  `after:` and `before:` work in every language. `picacho search` on the command line finds the same mail.
  Mail decrypted only in memory (OpenPGP, S/MIME) is read as the full-text index has it, still encrypted, so only its subject counts.
  Nothing leaves the device. Turning it off deletes the model and forgets every message's summary;
  turning Local AI off does too.
