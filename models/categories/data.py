"""Made-up mail for training the inbox category model, labelled as it is
written.

Each message is what a message list holds of it: the sender's name and
address, a subject, a preview, and its list headers (List-Unsubscribe,
List-Id, List-Post). Nothing in it is real.

- Primary is people's mail: the reply model's messages
  (../replies/languages.py, 38 languages) plus hard human near-misses
  (data_hard.py: people talking about flights, bills, sales, orders, work,
  medical follow-ups, and forwarded mail) from personal, work, and small
  business addresses without bulk list headers.
- Transactions, Travel, Finance, Updates, Newsletters, Promotions and
  Social combine templates_a.py to templates_i.py (all 38 languages) with
  data_extra.py (parcel lockers/pickup, food/rideshare, digital receipts,
  trains/cars/hotel folios, brokerage/paystubs/utilities/fraud, dev/work
  tools, calendar/medical/support, editorial newsletters, subtle promos,
  cross-category bank/airline/hotel/social promos, security alerts, and
  paid receipts).
- Forums takes people's messages sent through discussion lists plus
  Google Groups, Mailman, [PATCH] series, and Discourse summaries.

Targets are distributions over CLASSES: one category, or for mail that
could be either, a share for the other. `half` picks the alternatives used
(0: even-numbered, 1: odd), so the held-out half measures wording the
model never saw; in the languages with one base wording of each kind, it
picks base kinds instead (`kinds_for`), while multi-wording extra templates
still split by even/odd.
"""

import importlib.util
import random
import sys
from pathlib import Path

import data_comp
from data_extra import (
    CARRIERS,
    CROSS_PLATFORM_RECEIPTS,
    CROSS_PLATFORM_SECURITY,
    CROSS_PROMO_SENDERS,
    DEV_SENDERS,
    EVENT_SENDERS,
    EXTRA_KINDS,
    EXTRA_SOFT,
    EXTRA_TEMPLATES,
    FINANCE_SENDERS,
    FOOD_AND_DIGITAL,
    HEALTH_SENDERS,
    JOB_SENDERS,
    NEWSLETTER_SENDERS,
    SOCIAL_RICH_SENDERS,
    SUPPORT_SENDERS,
    TRAVEL_SENDERS,
    WORK_APP_SENDERS,
)
from data_hard import (
    HARD_PRIMARY_EN,
    HARD_PRIMARY_MULTI,
    HUMAN_ORG_DOMAINS,
    HUMAN_ROLE_LOCALS,
    HUMAN_TITLES,
)
from templates_a import T as TA
from templates_b import T as TB
from templates_c import T as TC
from templates_d import L as LD
from templates_e import L as LE
from templates_f import L as LF
from templates_g import L as LG
from templates_h import L as LH
from templates_i import L as LI
from templates_new_cats import NEW_CAT_TEMPLATES
from templates_more_a import H as MORE_HUMAN
from templates_more_a import M as MORE_A
from templates_more_b import M as MORE_B
from templates_more_c import M as MORE_C

HERE = Path(__file__).parent
CLASSES = [
    "primary", "transactions", "travel", "finance",
    "security", "events", "developer", "jobs", "health", "support",
    "updates", "newsletters", "promotions", "social", "forums",
]
INDEX = {c: i for i, c in enumerate(CLASSES)}


def _replies():
    """The reply model's data module (people's mail in 38 languages)."""
    # Both categories/ and replies/ have a data_hard.py; isolate replies' copy while loading it.
    saved_hard = sys.modules.pop("data_hard", None)
    sys.path.insert(0, str(HERE.parent / "replies"))
    try:
        spec = importlib.util.spec_from_file_location("replies_data", HERE.parent / "replies" / "data.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
    finally:
        sys.path.pop(0)
        if saved_hard is not None:
            sys.modules["data_hard"] = saved_hard
    return module


REPLIES = _replies()
days = sys.modules["languages"].days
REPLY_LANGUAGES = REPLIES.LANGUAGES

TEMPLATES = {}
for part in (TA, TB, TC):
    for kind, by_lang in part.items():
        TEMPLATES.setdefault(kind, {}).update(by_lang)
WORDED = ["en", "es", "de", "fr", "pt", "it", "nl", "pl"]
OTHER_LANGUAGES = {}
for part in (LD, LE, LF, LG, LH, LI):
    OTHER_LANGUAGES.update(part)
for lang, entries in OTHER_LANGUAGES.items():
    for kind, text in entries.items():
        if not kind.startswith("_"):
            TEMPLATES.setdefault(kind, {})[lang] = [text]
for kind, by_lang in NEW_CAT_TEMPLATES.items():
    for lang, alts in by_lang.items():
        TEMPLATES.setdefault(kind, {})[lang] = list(alts)
for kind, by_lang in EXTRA_TEMPLATES.items():
    for lang, alts in by_lang.items():
        TEMPLATES.setdefault(kind, {})[lang] = list(alts)
# Appended after each kind's own wordings, so the even/odd held-out split
# still divides old and new alike.
for more in (MORE_A, MORE_B, MORE_C):
    for lang, kinds in more.items():
        for kind, alts in kinds.items():
            TEMPLATES[kind][lang] = TEMPLATES[kind].get(lang, []) + list(alts)
for lang, alts in MORE_HUMAN.items():
    HARD_PRIMARY_MULTI[lang] = HARD_PRIMARY_MULTI.get(lang, []) + list(alts)

LANGUAGES = list(REPLY_LANGUAGES)
LANGUAGE_WEIGHT = {"en": 5.5, **{l: 1.6 for l in WORDED if l != "en"}}

KINDS = {
    "transactions": ["order", "shipped", "delivered", "receipt", "refund"],
    "travel": ["booking", "flight"],
    "finance": ["statement", "bill", "banking", "account", "money"],
    "security": ["security"],
    "events": ["reminder"],
    "developer": ["dev_alert"],
    "jobs": ["jobs_alert"],
    "health": ["health_portal"],
    "support": ["support_ticket"],
    "updates": ["renewal", "notification", "welcome", "policy"],
    "newsletters": ["newsletter", "issue"],
    "promotions": ["sale", "code", "arrivals", "freeship", "loyalty", "event", "comeback"],
    "social": ["comment", "follow", "message", "friend", "mention", "memories", "like"],
    "forums": ["post", "digest", "topic"],
}
SOFT = {
    "newsletter": {"newsletters": 0.85, "updates": 0.08, "promotions": 0.07},
    # Confirming a new account's address is a sign-up step and a security one.
    "welcome": {"updates": 0.72, "security": 0.18, "promotions": 0.10},
    "event": {"promotions": 0.85, "events": 0.15},
    "reminder": {"events": 0.90, "updates": 0.10},
    "memories": {"social": 0.88, "updates": 0.12},
    "booking": {"travel": 0.9, "transactions": 0.1},
    "bill": {"finance": 0.88, "updates": 0.12},
    "banking": {"finance": 0.82, "transactions": 0.18},
    "money": {"finance": 0.85, "transactions": 0.15},
    "renewal": {"updates": 0.82, "transactions": 0.18},
    **EXTRA_SOFT,
}
SHARE = {
    "primary": 0.21,
    "transactions": 0.085,
    "travel": 0.05,
    "finance": 0.075,
    "security": 0.06,
    "events": 0.05,
    "developer": 0.05,
    "jobs": 0.045,
    "health": 0.045,
    "support": 0.045,
    "updates": 0.06,
    "newsletters": 0.055,
    "promotions": 0.085,
    "social": 0.05,
    "forums": 0.035,
}
REAL_BY_CATEGORY = {
    "travel": ["Booking.com", "Airbnb", "Delta", "Lufthansa", "Ryanair", "Iberia", "Expedia", "KLM",
               "Air France", "Trainline", "SNCF", "Marriott", "Hilton", "easyJet", "Eurostar", "Amtrak", "Hertz"],
    "finance": ["PayPal", "Chase", "Revolut", "N26", "ING", "Santander", "BBVA", "Wise", "Monzo",
                "Barclays", "HSBC", "Capital One", "American Express", "Nubank", "Fidelity", "Vanguard", "Venmo"],
    "newsletters": ["Morning Brew", "The Hustle", "Stratechery", "Platformer", "The Browser",
                    "Dense Discovery", "Benedict's Newsletter", "TLDR", "Pointer", "Bytes"],
}
SYLLABLES_TRAVEL = ["Air", "Jet", "Sky", "Rail", "Stay", "Trip", "Voya", "Wander", "Atlas", "Horizon"]
SYLLABLES_FINANCE = ["Bank", "Pay", "Capital", "Trust", "Credit", "Fin", "Coin", "Ledger", "Union", "Mutual"]
PUBLICATIONS = ["The Weekly Byte", "Morning Notes", "The Long Read", "Field Notes", "The Margin",
                "Signal & Noise", "Sunday Letters", "The Quiet Week", "Tech Brief", "Kitchen Table",
                "The Dispatch", "Reading List", "Weekend Notes", "The Digest"]
NEWSLETTER_HOSTS = ["substack.com", "beehiiv.com", "buttondown.email", "ghost.io", "kit.com"]

FIRST = ["Ana", "Luis", "Sam", "Mei", "Ravi", "Olga", "Kofi", "Yuki", "Fatima", "Lars", "Ingrid", "Marta",
         "Tomás", "Priya", "Jonas", "Camille", "Giulia", "João", "Sven", "Wei", "Minji", "Ivan", "Ayşe",
         "Noah", "Emma", "Lukas", "Chloé", "Mateo", "Zofia", "Pieter", "Hanna", "Diego", "Amara", "Leo",
         "Maya", "David", "Claire", "Hannah", "Rachel", "Marco", "Sarah", "Jordan", "Alex", "Ben", "Elena",
         "Samir", "Nadia", "Olivia", "Chris", "Daniel", "Katrin", "Carlos", "Lisa"]
LAST = ["Silva", "García", "Müller", "Martin", "Rossi", "de Vries", "Kowalski", "Smith", "Chen", "Patel",
        "Nowak", "Dubois", "Santos", "Novak", "Jensen", "Kim", "Okafor", "Haddad", "Ivanova", "Larsen",
        "Moreau", "Bianchi", "Jansen", "Wójcik", "Ferreira", "Schmidt", "López", "Brown", "Tanaka",
        "Rivera", "Nair", "Carter", "Brooks", "Meyer", "Weber", "Laurent", "Conti", "Mendoza", "Nguyen",
        "Beaumont", "Cho", "Herrera", "Green", "Lee", "Lind"]
PERSONAL_DOMAINS = ["gmail.com", "outlook.com", "yahoo.com", "icloud.com", "hotmail.com", "proton.me",
                    "gmx.de", "web.de", "orange.fr", "free.fr", "libero.it", "uol.com.br", "wp.pl",
                    "ziggo.nl", "yandex.ru", "mail.ru", "fastmail.com", "hey.com", "qq.com", "naver.com",
                    "163.com", "yahoo.co.jp", "seznam.cz", "t-online.de", "live.com", "tuta.io"]
WORK_DOMAINS = ["acme-corp.com", "northwind.io", "studio-luma.design", "kestrel.co", "brightline.org",
                "mail.university.edu", "email.arizona.edu", "cs.uni-bonn.de", "hospital-sur.es", "lyon-avocats.fr"]
ROLE_LOCALS = ["hello", "info", "contact", "office", "team", "studio"]

SYLLABLES_A = ["Lu", "Ka", "Mo", "Ve", "Zen", "Tri", "Bri", "Ar", "No", "Sol", "Fin", "Cor", "Del", "Pix",
               "Quo", "Ro", "Sta", "Ul", "Wi", "Ya", "Ever", "Blue", "North", "Oak", "Peak", "Silver"]
SYLLABLES_B = ["ra", "vo", "lix", "ton", "ly", "ify", "dex", "mo", "nova", "stack", "bay", "mart", "wear",
               "home", "go", "pay", "bank", "air", "fit", "hub", "lane", "field", "works", "box"]
REAL_BRANDS = ["Amazon", "IKEA", "Zara", "Nike", "Delta", "Spotify", "Netflix", "Uber", "Airbnb", "PayPal",
               "Chase", "Booking.com", "Etsy", "Decathlon", "Lidl", "Zalando", "MediaMarkt", "Fnac", "Notion",
               "GitHub", "Dropbox", "Revolut", "N26", "Vodafone", "REI", "Uniqlo", "Patagonia", "Target", "Apple"]
TLDS = ["com", "com", "com", "co", "io", "de", "fr", "es", "it", "nl", "pl", "com.br", "co.uk", "app", "shop", "co.jp"]

REAL_SOCIAL = [("Facebook", "facebookmail.com"), ("Instagram", "mail.instagram.com"), ("LinkedIn", "linkedin.com"),
               ("Twitter", "twitter.com"), ("X", "x.com"), ("TikTok", "tiktok.com"), ("Pinterest", "pinterest.com"), ("Reddit", "redditmail.com"),
               ("Nextdoor", "nextdoor.com"), ("Strava", "strava.com"), ("Bluesky", "bsky.app"),
               ("Discord", "discord.com"), ("Tinder", "gotinder.com"), ("Bumble", "bumble.com"),
               ("Meetup", "meetup.com"), ("Goodreads", "goodreads.com"), ("YouTube", "youtube.com"),
               ("Twitch", "twitch.tv"), ("Duolingo", "duolingo.com")]
MADE_UP_SOCIAL = ["Circlo", "Snapverse", "Kinnect", "Pallo", "Vibely", "Hoots", "Glimpse", "Tribely", "Yapster",
                  "Mingle", "Huddl", "Nookly"]
SOCIAL_LOCALS = ["notification", "notifications", "no-reply", "noreply", "friends", "update", "info", "messages",
                 "notify", "member", "updates", "invitations", "messages-noreply", "reply"]

LOCALS = {
    "transactions": ["orders", "order-update", "auto-confirm", "shipment-tracking", "receipts", "noreply", "no-reply",
                     "payments", "billing", "store", "shop", "service", "info", "pkginfo",
                     "trackingupdates", "confirmation", "ship-confirm", "transaction", "invoice"],
    "security": ["security", "security-noreply", "accounts", "no-reply", "noreply", "verify", "auth",
                 "account-security", "alerts", "identity", "donotreply"],
    "events": ["calendar-notification", "invites", "events", "reservations", "tickets", "noreply", "no-reply",
               "notifications", "rsvp", "reminders"],
    "developer": ["notifications", "noreply", "no-reply", "alerts", "ci", "builds", "deployments",
                  "bot", "gitlab", "jira", "monitor"],
    "jobs": ["jobs", "careers", "recruiting", "talent", "hiring", "jobalerts-noreply", "alert",
             "no-reply", "noreply", "notifications"],
    "health": ["donotreply", "noreply", "no-reply", "patientportal", "care", "pharmacy", "rx",
               "appointments", "notifications", "health"],
    "support": ["support", "help", "helpdesk", "tickets", "care", "service", "servicedesk",
                "case", "customercare", "support-reply"],
    "updates": ["noreply", "no-reply", "notifications", "alerts", "account", "info", "hello", "news",
                "team", "updates", "do-not-reply", "mailer", "notify", "comments-noreply", "donotreply"],
    "promotions": ["news", "hello", "offers", "deals", "marketing", "newsletter", "info", "shop", "store", "team",
                   "promo", "rewards", "vip", "email", "hi", "events", "discover", "weeklyad"],
    "travel": ["reservations", "bookings", "noreply", "no-reply", "travel", "flights", "itinerary", "checkin",
               "confirmation", "confirmations", "customer-service", "trips", "etickets", "receipts", "automated"],
    "finance": ["alerts", "noreply", "no-reply", "statements", "billing", "notifications", "service",
                "onlinebanking", "customerservice", "info", "payments", "account", "donotreply", "no.reply.alerts"],
    "newsletters": ["newsletter", "news", "digest", "editor", "weekly", "hello", "daily", "briefing", "team",
                    "letters", "noreply", "dispatch", "crew", "changelog", "boletin", "email"],
}
SUBDOMAINS = {
    "transactions": ["", "", "", "", "mail.", "orders.", "email.", "e.", "notifications."],
    "security": ["", "", "accounts.", "security.", "auth.", "id.", "mail.", "notify."],
    "events": ["", "", "calendar.", "events.", "tickets.", "mail.", "notifications."],
    "developer": ["", "", "notify.", "alerts.", "ci.", "cloud.", "mail.", "notifications."],
    "jobs": ["", "", "jobs.", "careers.", "hire.", "mail.", "alerts."],
    "health": ["", "", "mychart.", "portal.", "care.", "pharmacy.", "mail."],
    "support": ["", "", "support.", "help.", "helpdesk.", "mail.", "desk."],
    "updates": ["", "", "", "mail.", "notifications.", "alerts.", "notify.", "docs."],
    "promotions": ["", "", "e.", "email.", "mail.", "em.", "news.", "info.", "go.", "m.", "mkt.", "notices."],
    "travel": ["", "", "", "mail.", "email.", "t.", "reservations.", "notifications."],
    "finance": ["", "", "", "alerts.", "ealerts.", "mail.", "notifications.", "bill.", "notification."],
    "newsletters": ["", "", "", "news.", "mail.", "email.", "letters.", "newsletters."],
}
HEADERS = {  # unsubscribe, list-id, list-post, through a marketing service
    "transactions": (0.30, 0.04, 0.0, 0.04),
    "security": (0.12, 0.02, 0.0, 0.0),
    "events": (0.40, 0.08, 0.0, 0.04),
    "developer": (0.38, 0.28, 0.0, 0.01),
    "jobs": (0.72, 0.15, 0.0, 0.06),
    "health": (0.15, 0.02, 0.0, 0.0),
    "support": (0.18, 0.03, 0.0, 0.0),
    "updates": (0.50, 0.22, 0.0, 0.06),
    "promotions": (0.96, 0.38, 0.0, 0.50),
    "social": (0.78, 0.20, 0.0, 0.04),
    "travel": (0.35, 0.05, 0.0, 0.04),
    "finance": (0.28, 0.03, 0.0, 0.02),
    "newsletters": (0.95, 0.35, 0.0, 0.22),
}
SERVICE_LINKS = ["https://{b}.us{n}.list-manage.com/unsubscribe?u=a1b2&id=c3d4", "https://manage.kmail-lists.com/klclick/{b}",
                 "https://click.e.{d}/unsub_center.aspx?qs=exct.net", "https://{b}.hs-sites.com/hubspotemail/unsub",
                 "https://visitor.constantcontact.com/do?p=un&m={b}", "https://{b}.createsend1.com/t/unsubscribe",
                 "https://r.sendinblue.com/{b}/unsub", "https://{b}.omnisend.com/unsubscribe",
                 "https://link.iterable.com/u/{b}", "https://{b}.braze.com/unsubscribe"]

ITEMS = {
    "en": ["running shoes", "wireless headphones", "coffee maker", "linen shirt", "backpack", "desk lamp",
           "USB-C cable", "merino sweater", "winter jacket", "ceramic mug", "mechanical keyboard"],
    "es": ["zapatillas", "auriculares", "cafetera", "camisa de lino", "mochila", "lámpara"],
    "de": ["Laufschuhe", "Kopfhörer", "Kaffeemaschine", "Leinenhemd", "Rucksack", "Schreibtischlampe"],
    "fr": ["baskets", "écouteurs", "cafetière", "chemise en lin", "sac à dos", "lampe de bureau"],
    "pt": ["tênis", "fones de ouvido", "cafeteira", "camisa de linho", "mochila", "luminária"],
    "it": ["scarpe da corsa", "cuffie", "macchina da caffè", "camicia di lino", "zaino", "lampada"],
    "nl": ["hardloopschoenen", "koptelefoon", "koffiezetapparaat", "linnen overhemd", "rugzak", "bureaulamp"],
    "pl": ["buty do biegania", "słuchawki", "ekspres do kawy", "lniana koszula", "plecak", "lampka"],
}
TOPICS = {
    "en": ["product design", "climate", "remote work", "the Q3 roadmap", "AI", "the budget", "release 2.4",
           "home cooking", "distributed systems", "energy grids", "housing markets", "software craft"],
    "es": ["diseño de producto", "el clima", "teletrabajo", "el presupuesto", "la versión 2.4", "cocina"],
    "de": ["Produktdesign", "Klima", "Homeoffice", "das Budget", "Version 2.4", "Kochen"],
    "fr": ["design produit", "le climat", "télétravail", "le budget", "la version 2.4", "cuisine"],
    "pt": ["design de produto", "clima", "trabalho remoto", "o orçamento", "a versão 2.4", "culinária"],
    "it": ["design di prodotto", "clima", "lavoro da remoto", "il budget", "la versione 2.4", "cucina"],
    "nl": ["productontwerp", "klimaat", "thuiswerken", "het budget", "versie 2.4", "koken"],
    "pl": ["projektowanie produktu", "klimat", "praca zdalna", "budżet", "wersja 2.4", "gotowanie"],
}
CITIES = ["Lisbon", "Berlin", "Madrid", "Paris", "Rome", "Amsterdam", "Warsaw", "New York", "Tokyo", "São Paulo",
          "Boston", "Kyoto", "Barcelona", "London", "Denver", "Frankfurt", "Miami", "Chicago", "Oslo", "Athens"]
GROUPS = ["rust-users", "photo-club", "hoa-board", "ml-reading", "linux-dev", "bike-commuters", "parents-network",
          "jazz-fans", "python-es", "makers-berlin", "astro-lisboa", "chess-club", "debian-devel", "python-dev", "linux-mm"]
GROUP_HOSTS = ["googlegroups.com", "lists.{d}", "groups.io", "freelists.org", "discoursemail.com",
               "lists.sourceforge.net", "lists.debian.org", "kvack.org", "users.rust-lang.org", "meta.discourse.org"]

PREHEADERS = {
    "en": ["View this email in your browser", "Having trouble viewing this email? View it online", "{brand} |"],
    "es": ["Ver este correo en el navegador", "¿No ves bien este correo? Ábrelo en tu navegador"],
    "de": ["E-Mail im Browser anzeigen", "Wird diese E-Mail nicht richtig angezeigt?"],
    "fr": ["Voir cet e-mail dans votre navigateur", "Vous ne voyez pas bien ce message ?"],
    "pt": ["Ver este e-mail no navegador", "Não consegue ver este e-mail?"],
    "it": ["Visualizza questa e-mail nel browser", "Non visualizzi correttamente questa e-mail?"],
    "nl": ["Bekijk deze e-mail in je browser", "Wordt deze e-mail niet goed weergegeven?"],
    "pl": ["Zobacz tę wiadomość w przeglądarce", "Wiadomość nie wyświetla się poprawnie?"],
}
FOOTERS = {
    "en": ["Unsubscribe · Privacy policy · © 2026 {brand}", "You're receiving this because you signed up at {brand}."],
    "es": ["Darse de baja · Privacidad · © 2026 {brand}", "Recibes este correo porque te registraste en {brand}."],
    "de": ["Abmelden · Datenschutz · © 2026 {brand}", "Sie erhalten diese E-Mail, weil Sie sich bei {brand} angemeldet haben."],
    "fr": ["Se désinscrire · Confidentialité · © 2026 {brand}", "Vous recevez cet e-mail car vous êtes inscrit chez {brand}."],
    "pt": ["Cancelar inscrição · Privacidade · © 2026 {brand}", "Você recebe este e-mail porque se cadastrou na {brand}."],
    "it": ["Annulla iscrizione · Privacy · © 2026 {brand}", "Ricevi questa e-mail perché sei iscritto a {brand}."],
    "nl": ["Afmelden · Privacy · © 2026 {brand}", "Je ontvangt deze e-mail omdat je je hebt aangemeld bij {brand}."],
    "pl": ["Wypisz się · Prywatność · © 2026 {brand}", "Otrzymujesz tę wiadomość, ponieważ zarejestrowałeś się w {brand}."],
}


def ascii_name(s):
    table = str.maketrans("áàâãäçéèêëíìîïñóòôõöúùûüýşğıłńśźżćąęøåæß", "aaaaaceeeeiiiinooooouuuuysgilnszzcaeoaas")
    return "".join(c for c in s.lower().translate(table) if c.isascii() and (c.isalnum() or c in ".-"))


def brand_name(rng, category=None):
    if category in REAL_BY_CATEGORY and rng.random() < 0.4:
        return rng.choice(REAL_BY_CATEGORY[category])
    if category == "travel" and rng.random() < 0.6:
        return rng.choice(SYLLABLES_TRAVEL) + rng.choice(["line", "go", "way", "air", "stay", "trip", "rail"])
    if category == "finance" and rng.random() < 0.6:
        return rng.choice(SYLLABLES_FINANCE) + rng.choice(["ly", "ex", "first", "one", "wise", "bank", ""])
    if category == "newsletters" and rng.random() < 0.6:
        return rng.choice(PUBLICATIONS)
    if rng.random() < 0.3:
        return rng.choice(REAL_BRANDS)
    return rng.choice(SYLLABLES_A) + rng.choice(SYLLABLES_B)


def brand_domain(rng, brand):
    base = ascii_name(brand.replace(" ", "")).replace(".", "") or "brand"
    if brand == "Booking.com":
        return "booking.com"
    return f"{base}.{rng.choice(TLDS)}"


DECIMAL_POINT = {"en", "he", "hi", "bn", "th", "ja", "zh", "zh-hant", "ko", "tl", "ms", "sw"}


def price(rng, lang):
    amount = f"{rng.randint(3, 480)}{rng.choice(['.00', '.99', '.50', '.10'])}"
    if lang in OTHER_LANGUAGES:
        if lang not in DECIMAL_POINT:
            amount = amount.replace(".", ",")
        if lang in ("ja", "ko", "vi", "id", "hu"):
            amount = f"{rng.randint(3, 480) * 100:,}".replace(",", "." if lang in ("vi", "id", "hu") else ",")
        return OTHER_LANGUAGES[lang]["_currency"].format(amount=amount)
    if lang == "en":
        return rng.choice([f"${amount}", f"£{amount}", f"€{amount}"])
    comma = amount.replace(".", ",")
    if lang == "pt":
        return rng.choice([f"R$ {comma}", f"€{comma}", f"{comma}€"])
    if lang == "pl":
        return rng.choice([f"{comma} zł", f"{comma} PLN", f"€{comma}"])
    return rng.choice([f"{comma} €", f"€{comma}", f"{comma}€"])


def person(rng):
    first, last = rng.choice(FIRST), rng.choice(LAST)
    r = rng.random()
    local = ascii_name(first)
    if r < 0.4:
        local = f"{ascii_name(first)}.{ascii_name(last).replace(' ', '')}"
    elif r < 0.6:
        local = f"{ascii_name(first)[0]}{ascii_name(last).replace(' ', '')}"
    elif r < 0.75:
        local = f"{ascii_name(first)}{rng.randint(1, 99)}"
    title = rng.choice(HUMAN_TITLES) if rng.random() < 0.08 else ""
    name = rng.choice([f"{title}{first} {last}", f"{first} {last}", first, ""])
    return first, name, local


def items(lang):
    return ITEMS[lang] if lang in ITEMS else OTHER_LANGUAGES[lang]["_items"]


def topics(lang):
    return TOPICS[lang] if lang in TOPICS else OTHER_LANGUAGES[lang]["_topics"]


def preheaders(lang):
    return PREHEADERS[lang] if lang in PREHEADERS else [OTHER_LANGUAGES[lang]["_preheader"]]


def footers(lang):
    return FOOTERS[lang] if lang in FOOTERS else [OTHER_LANGUAGES[lang]["_footer"]]


def fill(text, rng, lang, brand, app, order_style="any"):
    first = rng.choice(FIRST)
    if order_style == "otp":
        order_val = data_comp._safe_id(str(rng.randint(100000, 999999)))
    else:
        order_val = data_comp.rand_order_id(rng, order_style)
    last4 = data_comp._safe_id(f"{rng.randint(0, 9999):04d}")
    values = {
        "{brand}": brand, "{app}": app, "{name}": first, "{group}": rng.choice(GROUPS),
        "{topic}": rng.choice(topics(lang)), "{item}": rng.choice(items(lang)), "{n}": str(rng.randint(2, 9)),
        "{pct}": str(rng.choice([10, 15, 20, 25, 30, 40, 50, 60, 70])), "{price}": price(rng, lang),
        "{order}": order_val, "{day}": rng.choice(days(lang)),
        "{last4}": last4, "{city}": rng.choice(CITIES),
    }
    for k, v in values.items():
        text = text.replace(k, v)
    return text


def template(rng, kind, lang, half):
    alts = TEMPLATES[kind][lang]
    if half is not None:
        alts = [a for i, a in enumerate(alts) if i % 2 == half] or alts
    subject, preview = rng.choice(alts).split(" || ")
    return subject, preview


def unsubscribe(rng, domain, brand, service):
    b = ascii_name(brand.replace(" ", "")).replace(".", "") or "brand"
    if service:
        link = rng.choice(SERVICE_LINKS).format(b=b, d=domain, n=rng.randint(1, 21))
        return f"<{link}>" + (f", <mailto:unsub@{domain}>" if rng.random() < 0.4 else "")
    if rng.random() < 0.5:
        return f"<mailto:unsubscribe@{domain}?subject=unsubscribe>"
    uid = data_comp._safe_id(str(rng.randint(1000, 99999)))
    return f"<https://{domain}/email/unsubscribe?u={uid}>" + (
        f", <mailto:unsubscribe@{domain}>" if rng.random() < 0.5 else "")


def untidy(rng, subject, preview):
    if rng.random() < 0.08:
        subject, preview = subject.lower(), preview.lower()
    if rng.random() < 0.28:
        preview = ""
    return subject, preview


def from_person_text(rng, half):
    """People's mail from the reply model: (language, subject, preview)."""
    weights = [REPLIES.WEIGHT.get(lang, 1.5) if hasattr(REPLIES, "WEIGHT") else 1.5 for lang in REPLY_LANGUAGES]
    lang = rng.choices(REPLY_LANGUAGES, weights)[0]
    while True:
        subject, body, sit, _ = REPLIES.message(rng, lang, half if half is not None else rng.randrange(2))
        if sit != "automated":
            break
    preview = " ".join(body.split())[:200]
    return lang, subject, preview


def _pick_from(rng, alts, half):
    if half is not None:
        alts = [a for i, a in enumerate(alts) if i % 2 == half] or alts
    return rng.choice(alts)


def primary(rng, half):
    r_src = rng.random()
    if r_src < 0.70:
        lang, subject, preview = from_person_text(rng, half)
        kind = "person"
    elif r_src < 0.90:
        lang = "en"
        topic_key = rng.choice(list(HARD_PRIMARY_EN))
        raw = _pick_from(rng, HARD_PRIMARY_EN[topic_key], half)
        brand = brand_name(rng)
        subject, preview = fill(raw, rng, lang, brand, brand).split(" || ")
        kind = f"hard_{topic_key}"
    else:
        lang = rng.choice(list(HARD_PRIMARY_MULTI))
        raw = _pick_from(rng, HARD_PRIMARY_MULTI[lang], half)
        brand = brand_name(rng)
        subject, preview = fill(raw, rng, lang, brand, brand).split(" || ")
        kind = "hard_multi"

    first, name, local = person(rng)
    r = rng.random()
    if r < 0.58:
        domain = rng.choice(PERSONAL_DOMAINS)
    elif r < 0.90:
        domain = rng.choice(WORK_DOMAINS + HUMAN_ORG_DOMAINS)
    else:
        local = rng.choice(HUMAN_ROLE_LOCALS)
        domain = rng.choice(WORK_DOMAINS + HUMAN_ORG_DOMAINS)
        b = brand_name(rng)
        name = rng.choice([f"{first} from {b}", f"{first} at {b}", f"Support — {first}", first, name])
    if rng.random() < 0.05 and not subject.startswith(("Fwd:", "Re:")):
        subject = "Fwd: " + subject
    if rng.random() < 0.20:
        preview = ""
    unsub = list_id = ""
    if rng.random() < 0.005:
        unsub = f"<mailto:leave@{domain}>"
    return dict(lang=lang, name=name, address=f"{local}@{domain}", subject=subject, preview=preview,
                unsub=unsub, list_id=list_id, list_post=False, category="primary", kind=kind,
                target={"primary": 1.0})


def kinds_for(category, lang, half):
    """Base kinds for `(category, lang, half)`. For the 30 languages with one
    base wording per kind, `half` holds out kinds (even vs odd)."""
    kinds = KINDS[category]
    if half is None or lang in WORDED or len(kinds) < 2:
        return kinds
    return [k for i, k in enumerate(kinds) if i % 2 == half]


def extra_kinds_for(category, lang):
    return [k for k in EXTRA_KINDS.get(category, ()) if lang in TEMPLATES.get(k, ())]


def automated(rng, category, half):
    lang = rng.choices(LANGUAGES, [LANGUAGE_WEIGHT.get(l, 1) for l in LANGUAGES])[0]
    base_ks = kinds_for(category, lang, half)
    extra_ks = extra_kinds_for(category, lang)
    if extra_ks and rng.random() < (0.58 if lang == "en" else 0.40):
        kind = rng.choice(extra_ks)
    else:
        kind = rng.choice(base_ks)

    brand = brand_name(rng, category)
    app, domain, local = brand, None, None
    forced_list_id = ""

    # Realistic sender pools matching the specific kind (with cross-domain counterexamples).
    if kind == "parcel_pickup" and rng.random() < 0.55:
        brand, domain, local = rng.choice(CARRIERS)
        name = rng.choice([brand, f"{brand} Delivery", ""])
    elif kind in ("food_ride", "digital_receipt") and rng.random() < 0.60:
        pool = CROSS_PLATFORM_RECEIPTS if (kind == "digital_receipt" and rng.random() < 0.35) else FOOD_AND_DIGITAL
        brand, domain, local = rng.choice(pool)
        name = rng.choice([brand, f"{brand} Billing", f"{brand} Receipts", ""])
    elif kind in ("train_car", "hotel_stay", "flight_ops") and rng.random() < 0.60:
        brand, domain, local = rng.choice(TRAVEL_SENDERS)
        name = rng.choice([brand, f"{brand} Reservations", ""])
    elif kind in ("brokerage", "payroll_tax", "utility_ins", "fraud_card") and rng.random() < 0.60:
        brand, domain, local = rng.choice(FINANCE_SENDERS)
        name = rng.choice([brand, f"{brand} Alerts", ""])
    elif category == "developer" and rng.random() < 0.65:
        brand, domain, local = rng.choice(DEV_SENDERS)
        name = brand
        if domain == "github.com":
            forced_list_id = f"{ascii_name(brand)}/{ascii_name(rng.choice(TOPICS['en']))[:10]}.github.com"
    elif category == "events" and rng.random() < 0.62:
        brand, domain, local = rng.choice(EVENT_SENDERS)
        name = rng.choice([brand, f"{brand} Events", ""])
    elif category == "jobs" and rng.random() < 0.62:
        brand, domain, local = rng.choice(JOB_SENDERS)
        name = rng.choice([brand, f"{brand} Recruiting", ""])
    elif category == "health" and rng.random() < 0.62:
        brand, domain, local = rng.choice(HEALTH_SENDERS)
        name = rng.choice([brand, f"{brand} Care Team", ""])
    elif category == "support" and rng.random() < 0.62:
        brand, domain, local = rng.choice(SUPPORT_SENDERS)
        name = rng.choice([brand, f"{brand} Helpdesk", ""])
    elif kind == "app_updates" and rng.random() < 0.62:
        brand, domain, local = rng.choice(WORK_APP_SENDERS)
        name = brand
    elif category == "security" and rng.random() < 0.72:
        brand, domain, local = rng.choice(CROSS_PLATFORM_SECURITY)
        name = brand
    elif kind in ("editorial", "digest_read") and rng.random() < 0.65:
        if rng.random() < 0.55:
            name, domain, local, forced_list_id = rng.choice(NEWSLETTER_SENDERS)
            brand = name
        else:
            first, last = rng.choice(FIRST), rng.choice(LAST)
            local = ascii_name(first) or "writer"
            domain = rng.choice(NEWSLETTER_HOSTS)
            name = rng.choice([f"{first} {last}", brand, f"{brand} by {first}"])
            forced_list_id = f"{ascii_name(brand) or local}.{domain}"
        if rng.random() < 0.55:
            forced_list_id = ""
    elif kind in ("subtle_promo", "cart_upsell", "brand_promo") and rng.random() < 0.62:
        brand, domain, local = rng.choice(CROSS_PROMO_SENDERS)
        name = rng.choice([brand, brand, f"{brand} Team", ""])
    elif kind == "social_rich" and rng.random() < 0.70:
        app, domain, local = rng.choice(SOCIAL_RICH_SENDERS)
        brand = app
        name = rng.choice([app, app, f"{app} Notifications", ""])
    elif category == "social":
        if rng.random() < 0.55:
            app, domain = rng.choice(REAL_SOCIAL)
        else:
            app = rng.choice(MADE_UP_SOCIAL)
            domain = f"{rng.choice(['', 'mail.', 'notifications.'])}{ascii_name(app)}.{rng.choice(['com', 'app', 'social', 'io'])}"
        local = rng.choice(SOCIAL_LOCALS)
        name = rng.choice([app, app, f"{app} Notifications", f"{rng.choice(FIRST)} via {app}", ""])
    else:
        pool = category if rng.random() >= 0.22 else rng.choice(list(LOCALS))
        domain = rng.choice(SUBDOMAINS[pool]) + brand_domain(rng, brand)
        local = rng.choice(LOCALS[pool])
        name = rng.choice([brand, brand, brand, f"{brand} Team", f"{brand} Support", ""])
        if category not in ("travel", "finance") and rng.random() < 0.015:
            local, domain = ascii_name(brand) or "shop", rng.choice(PERSONAL_DOMAINS)
        elif category == "newsletters" and rng.random() < 0.35:
            first, last = rng.choice(FIRST), rng.choice(LAST)
            local = ascii_name(first) or "writer"
            domain = rng.choice(NEWSLETTER_HOSTS)
            name = rng.choice([brand, f"{first} {last}", f"{brand} by {first}"])

    if kind in ("parcel_pickup", "shipped", "delivered") and rng.random() < 0.55:
        order_style = "tracking"
    elif category == "travel" and rng.random() < 0.70:
        order_style = "pnr"
    elif category == "support":
        order_style = "ticket"
    elif category == "developer" and rng.random() < 0.65:
        order_style = "dev"
    elif category == "finance" and rng.random() < 0.65:
        order_style = "invoice"
    elif category == "security":
        order_style = "otp"
    elif category == "health":
        order_style = "rx"
    elif category == "jobs" and rng.random() < 0.7:
        order_style = "job"
    else:
        order_style = "any"

    subject, preview = template(rng, kind, lang, half)
    subject = fill(subject, rng, lang, brand, app, order_style)
    preview = fill(preview, rng, lang, brand, app, order_style)
    if category in ("promotions", "updates", "transactions", "newsletters", "travel", "jobs", "events") and rng.random() < 0.25:
        preview = fill(rng.choice(preheaders(lang)), rng, lang, brand, app) + " " + preview
    if category in ("promotions", "updates", "social", "newsletters", "jobs") and rng.random() < 0.22:
        preview = preview + " " + fill(rng.choice(footers(lang)), rng, lang, brand, app)

    p_unsub, p_list, p_post, p_service = HEADERS[category]
    service = category not in ("social", "updates", "finance", "travel", "security", "health", "support", "developer") and rng.random() < p_service
    unsub = unsubscribe(rng, domain, brand, service) if (rng.random() < p_unsub or forced_list_id) else ""
    list_id = forced_list_id
    if not list_id and rng.random() < p_list:
        hex_id = data_comp._safe_id(f"{rng.randint(10**5, 10**9):x}")
        list_id = rng.choice([f"{hex_id}.list-id.mcsv.net", f"news.{domain}",
                              f"{ascii_name(rng.choice(TOPICS['en']))[:12] or 'news'}.{domain}"])
    subject, preview = untidy(rng, subject, preview)
    target = SOFT.get(kind, {category: 1.0})
    return dict(lang=lang, name=name, address=f"{local}@{domain}", subject=subject, preview=preview,
                unsub=unsub, list_id=list_id, list_post=rng.random() < p_post, category=category, kind=kind,
                target=target)


def forum(rng, half):
    group = rng.choice(GROUPS)
    host = rng.choice(GROUP_HOSTS).format(d=rng.choice(WORK_DOMAINS + ["example.org", "python.org", "debian.org"]))
    first, name, local = person(rng)
    r = rng.random()
    if r < 0.42:
        lang, subject, preview = from_person_text(rng, half)
        if rng.random() < 0.7:
            subject = f"[{group}] {subject}" if rng.random() < 0.6 else f"Re: [{group}] {subject}"
        kind = "person"
    else:
        lang = rng.choices(LANGUAGES, [LANGUAGE_WEIGHT.get(l, 1) for l in LANGUAGES])[0]
        extra_ks = extra_kinds_for("forums", lang)
        if extra_ks and rng.random() < (0.55 if lang == "en" else 0.40):
            kind = rng.choice(extra_ks)
        else:
            kind = rng.choice(kinds_for("forums", lang, half))
        subject, preview = template(rng, kind, lang, half)
        subject = fill(subject.replace("{group}", group), rng, lang, group, group)
        preview = fill(preview.replace("{group}", group), rng, lang, group, group)
    if rng.random() < 0.40:
        address = f"{group}@{host}"
        name = rng.choice([f"{first} via {group}", f"'{first}' via {group}", group, f"{group} Forum"])
    else:
        address = f"{local}@{rng.choice(PERSONAL_DOMAINS + WORK_DOMAINS)}"
    unsub = f"<mailto:{group}+unsubscribe@{host}>" if rng.random() < 0.85 else ""
    list_id = f"{group}.{host}"
    subject, preview = untidy(rng, subject, preview)
    return dict(lang=lang, name=name, address=address, subject=subject, preview=preview, unsub=unsub,
                list_id=list_id, list_post=rng.random() < 0.85, category="forums", kind=kind,
                target={"forums": 1.0})


def message(rng, half=None):
    category = rng.choices(list(SHARE), list(SHARE.values()))[0]
    if rng.random() < 0.34:
        return data_comp.sample(rng, category, half)
    if category == "primary":
        return primary(rng, half)
    if category == "forums":
        return forum(rng, half)
    return automated(rng, category, half)


def examples(rng, n, half=None):
    return [message(rng, half) for _ in range(n)]


def check():
    """Validates all base, new-category, extra, and hard-Primary templates and placeholders."""
    import re
    known = {"{brand}", "{app}", "{name}", "{group}", "{topic}", "{item}", "{n}", "{pct}", "{price}",
             "{order}", "{day}", "{last4}", "{city}"}
    assert set(CLASSES) == {"primary"} | set(KINDS), set(CLASSES) ^ ({"primary"} | set(KINDS))
    assert abs(sum(SHARE.values()) - 1.0) < 1e-9, sum(SHARE.values())
    assert set(LANGUAGES) == set(WORDED) | set(OTHER_LANGUAGES), set(LANGUAGES) ^ (set(WORDED) | set(OTHER_LANGUAGES))
    kinds_all = {k for ks in KINDS.values() for k in ks}
    for lang, entries in OTHER_LANGUAGES.items():
        extra = {k for k in entries if not k.startswith("_")} - kinds_all
        assert not extra, (lang, extra)
        for key in ("_items", "_topics", "_preheader", "_footer", "_currency"):
            assert entries.get(key), (lang, key)
    for category, kinds in KINDS.items():
        for kind in kinds:
            for lang in LANGUAGES:
                alts = TEMPLATES[kind].get(lang)
                assert alts, (kind, lang)
                assert len(alts) >= (2 if lang in WORDED else 1), (kind, lang)
                for a in alts:
                    assert a.count(" || ") == 1, (kind, lang, a)
                    unknown = set(re.findall(r"\{\w+\}", a)) - known
                    assert not unknown, (kind, lang, unknown)
    for kind, by_lang in NEW_CAT_TEMPLATES.items():
        for lang, alts in by_lang.items():
            assert lang in LANGUAGES, (kind, lang)
            assert len(alts) >= 2, (kind, lang)
            for a in alts:
                assert a.count(" || ") == 1, (kind, lang, a)
                unknown = set(re.findall(r"\{\w+\}", a)) - known
                assert not unknown, (kind, lang, unknown)
    for kind, by_lang in EXTRA_TEMPLATES.items():
        for lang, alts in by_lang.items():
            assert lang in LANGUAGES, (kind, lang)
            assert len(alts) >= 2, (kind, lang)
            for a in alts:
                assert a.count(" || ") == 1, (kind, lang, a)
                unknown = set(re.findall(r"\{\w+\}", a)) - known
                assert not unknown, (kind, lang, unknown)
    for key, alts in HARD_PRIMARY_EN.items():
        assert len(alts) >= 4, key
        for a in alts:
            assert a.count(" || ") == 1, (key, a)
            unknown = set(re.findall(r"\{\w+\}", a)) - known
            assert not unknown, (key, unknown)
    for lang, alts in HARD_PRIMARY_MULTI.items():
        assert lang in LANGUAGES, lang
        assert len(alts) >= 4, lang
        for a in alts:
            assert a.count(" || ") == 1, (lang, a)
            unknown = set(re.findall(r"\{\w+\}", a)) - known
            assert not unknown, (lang, unknown)


if __name__ == "__main__":
    check()
    rng = random.Random(1)
    for m in examples(rng, 12):
        print(f"--- {m['category']}/{m['kind']} ({m['lang']}) {m['target']}")
        print(f"From: {m['name']} <{m['address']}>  unsub={bool(m['unsub'])} list={m['list_id']} post={m['list_post']}")
        print(f"Subject: {m['subject']}\n{m['preview']}\n")
