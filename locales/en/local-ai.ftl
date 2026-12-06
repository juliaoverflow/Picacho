# src/display/local_ai.rs and nearby views.

local-ai-hide-code = Hide Code

local-ai-show-code = Show Code

local-ai-copy-code = Copy Code

local-ai-this-messages-sign-in-code-is = This message's sign-in code is shown.

local-ai-this-messages-sign-in-code-is-2 = This message's sign-in code is hidden.

local-ai-code-copied = Code copied

# Copied sign-in codes are cleared from the clipboard after a while
# (src/display/secret_clipboard.rs).
local-ai-code-copied-cleared-after = { $minutes ->
        [one] Code copied. It's cleared from the clipboard in { $minutes } minute.
       *[other] Code copied. It's cleared from the clipboard in { $minutes } minutes.
    }

local-ai-code-not-copied = This doesn't look like a sign-in code, so it wasn't copied. Show the code to copy it yourself.

local-ai-the-code-model-isnt-ready = The sign-in code model isn't ready yet, so the code can't be picked out. Show the code to copy it yourself.

local-ai-picacho-forgot-which-replies-you-chose = Picacho forgot which replies you chose and turned away

local-ai-deleted-the = Deleted the { $to_lowercase }

local-ai-try-again = Try Again

local-ai-local-ai = Local AI

local-ai-turning-this-off-deletes-every-model = Turning this off deletes every model it downloaded.

local-ai-features = Features

local-ai-hide-sign-in-codes = Hide sign-in codes

local-ai-find-two-factor-verification-and-sign = Show sign-in codes as { $b }{ $b }{ $b }{ $b }{ $b }{ $b } in subjects and notifications. { $size } download.

local-ai-understand-typed-dates = Understand typed dates

local-ai-type-when-to-snooze-a-message = Snooze or send later with words like “tmrw at 6”. { $size } download.

local-ai-find-tracking-numbers = Find tracking numbers

local-ai-confirm-the-tracking-numbers-found-in = Spot tracking numbers more reliably. { $size } download.

local-ai-suggest-replies = Suggest replies

local-ai-offer-a-few-short-replies-under = Offer short replies under received mail. { $size } download.

local-ai-picacho-remembers-which-suggested-replies-you = Picacho remembers the suggested replies you choose.

local-ai-picacho-remembers-which-suggested-replies-you-2 = Picacho remembers the suggested replies you choose, and { $hidden } you turned away.

local-ai-forget = Forget

local-ai-models = Models

# How much room the models take ("1.2 GB on this computer.")
local-ai-on-this-computer = { $size } on this device.

local-ai-installing = Installing…

local-ai-downloading-of = Downloading… { $percent }% of { $size }

local-ai-installed = Installed · { $size }

local-ai-not-installed-download = Not installed · { $size } download

local-ai-used-by = { $detail } · Used by { $features }

local-ai-delete-model = @Delete model

local-ai-delete-the = Delete the { $model } ({ $size })?

local-ai-deleting-it-turns-off-these-features = { $count ->
        [one] Deleting it turns off this feature:
       *[other] Deleting it turns off these features:
    }

local-ai-turning-the-feature-on-again-downloads = Turning the feature on again downloads the model again.

local-ai-cancel = Cancel

local-ai-delete = Delete

local-ai-delete-model-2 = Delete Model

local-ai-mb = { $mb } MB

local-ai-sort-the-inbox = Sort the inbox

local-ai-sort-the-inbox-caption = A { $size } model reads each message's sender, subject and preview to choose its inbox category where the rules aren't sure, and learns from the mail you move

local-ai-semantic-search = Search by meaning

local-ai-semantic-search-caption = A { $size } model finds mail about what you search for, not only mail with its words: “flight confirmation from last autumn” finds the airline's booking from October. Each message's subject and text is read once, in the background

local-ai-semantic-ready = { $count ->
        [one] { $shown } message can be found by meaning.
       *[other] All { $shown } messages can be found by meaning.
    }

local-ai-semantic-indexing = { $count ->
        [one] Reading messages for search by meaning: { $done } of { $shown }…
       *[other] Reading messages for search by meaning: { $done } of { $shown }…
    }

local-ai-picacho-learned-from-messages-you-moved = { $count ->
        [one] Picacho learned from { $count } message you moved to another category.
       *[other] Picacho learned from { $count } messages you moved to another category.
    }

local-ai-picacho-forgot-how-you-sorted = Picacho forgot what it learned from the mail you moved.

local-ai-translation = Translation

local-ai-ocr-text-in-pictures = Text in pictures

local-ai-ocr-read-text-in-pictures = Read text in pictures and scans

local-ai-ocr-read-text-in-pictures-caption = Attachments that are pictures, and PDFs that are scans, are read by Tesseract on this computer so searching finds their words. Nothing is downloaded and nothing leaves the computer; mail already here is read in the background.

local-ai-ocr-looking = Looking for Tesseract…

local-ai-ocr-found = Tesseract { $version }, reading { $languages }.

local-ai-ocr-not-found = Tesseract isn't installed. Install it with your package manager (tesseract-ocr), Homebrew (brew install tesseract) or its Windows installer, then restart Picacho, or name the program in { $variable }.

## Settings → Local AI → Writing help (src/display/compose_assist.rs)

# The group's heading
local-ai-writing-help = Writing help

local-ai-writing-help-me-write = Help me write

local-ai-writing-help-me-write-caption = In the composer, suggest replies, write out notes as a whole message, change a draft’s tone and proofread it. Runs on this device: nothing you write is sent anywhere or kept. Nothing runs until you ask.

local-ai-writing-who = Who helps

local-ai-writing-checking = Checking what this device has…

# $service: "Apple Foundation Models", "Gemini Nano", "Qwen3 1.7B"; $language: a language's name
local-ai-writing-ready = { $service } helps write in { $language }.

# $model: "Qwen3 1.7B"; $language: a language's name
local-ai-writing-plan-download = Download { $model } below to get help writing in { $language }.

local-ai-writing-unavailable = Nothing on this device helps write in { $language }.

local-ai-writing-replies-on-open = Suggest replies as you start one

local-ai-writing-replies-on-open-caption = When you reply to a message and haven’t written anything yet, suggest a few short replies. Each suggestion runs the model on this device.
