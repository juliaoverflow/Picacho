"""Compositional generator & hard-negative anti-false-positive data for Sift Categories v2 (15 classes).

Generates combinatorially diverse, realistic emails across all 15 categories
(primary, transactions, travel, finance, security, events, developer, jobs,
health, support, updates, newsletters, promotions, social, forums), with:
- Richly randomized order, tracking, PNR, invoice, ticket, case, PR, and flight IDs
  (never emitting user-specific ZIP prefixes)
- ~40% empty previews (`preview == ""`) to match synced IMAP header lists
- Missing `List-Id` headers on real-world newsletters and automated mail
- Cross-category sender disambiguation across banks, airlines, carriers, social
  networks, stores, dev platforms, health portals, job boards, and helpdesks
- Hard lexical false-positive traps and hard Primary protection

Every pool has >= 2 alternatives and uses `_pick(rng, pool, half)` (even vs odd)
so `half=0` (train) and `half=1` (held-out) have strictly disjoint phrasings and
synthetic brand stems. Nothing in this file is real personal data.
"""

import string

_ALNUM_UP = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"
_HEX = "0123456789abcdef"

# Synthetic brand syllable pools strictly split by even/odd index for half=0 / half=1.
COMP_BRAND_A = [
    "Velo", "Kori", "Nava", "Tera", "Lumo", "Cira", "Bram", "Sola",
    "Miro", "Orbi", "Zeno", "Pika", "Riva", "Faro", "Dune", "Vira",
    "Aera", "Kova", "Lira", "Talo", "Nero", "Sava", "Brio", "Cove",
    "Helio", "Prism", "Cedar", "Alder", "Maple", "Birch", "Aspen", "Rowan",
    "Flint", "Slate", "Quartz", "Amber", "Coral", "Ochre", "Cobalt", "Indigo",
    "Harbor", "Summit", "Canyon", "Meadow", "Ridge", "Valley", "Brook", "Glade",
]
COMP_BRAND_B = [
    "craft", "labs", "works", "ware", "pulse", "flow", "grid", "spark",
    "nest", "loop", "deck", "vault", "forge", "beam", "wave", "mint",
    "lane", "port", "base", "line", "core", "link", "sync", "path",
    "goods", "supply", "gear", "studio", "press", "media", "cloud", "tech",
    "direct", "mart", "shop", "store", "home", "life", "style", "play",
]
COMP_TLDS = [
    "com", "com", "com", "net", "org", "io", "co", "app", "dev", "ai",
    "shop", "store", "live", "co.uk", "de", "fr", "es", "ca", "au", "jp",
]

# Synthetic cities, states & anonymized ZIPs (never real user locations).
SYNTH_PLACES = [
    ("Springfield", "IL", "62701"),
    ("Madison", "WI", "53703"),
    ("Portland", "OR", "97205"),
    ("Denver", "CO", "80202"),
    ("Austin", "TX", "78701"),
    ("Raleigh", "NC", "27601"),
    ("Columbus", "OH", "43215"),
    ("Pittsburgh", "PA", "15222"),
    ("Omaha", "NE", "68102"),
    ("Boise", "ID", "83702"),
    ("Burlington", "VT", "05401"),
    ("Tacoma", "WA", "98402"),
]

COMP_PRODUCTS = [
    "Mechanical Keyboard", "USB-C Hub", "Noise-Cancelling Headphones", "Laptop Stand",
    "4K Monitor", "Smart Thermostat", "Wireless Mouse", "Power Bank 20000mAh",
    "Gaming Headset", "NVMe SSD 2TB", "Espresso Machine", "Running Shoes",
    "Linen Shirt", "Backpack 28L", "Desk Lamp", "Ceramic Mug",
    "Winter Parka", "Bluetooth Speaker", "Graphics Card RX", "Mini PC Pro",
    "Smart Watch Series 9", "E-Reader Paper", "Action Camera 4K", "Mesh Router",
]

COMP_TOPICS = [
    "climate policy", "chip supply chains", "housing markets", "open-source AI",
    "battery chemistry", "city transit", "space telescopes", "remote teams",
    "database engines", "browser security", "renewable grids", "electric rail",
    "indie games", "privacy laws", "cloud pricing", "software reliability",
    "home cooking", "personal finance", "public health", "design systems",
]

COMP_ROLES = [
    "Senior Software Engineer", "Staff Backend Engineer", "Frontend Developer",
    "Product Designer", "Site Reliability Engineer", "Machine Learning Engineer",
    "Data Engineer", "Security Engineer", "iOS Engineer", "Product Manager",
    "Technical Writer", "Solutions Architect", "Systems Engineer", "QA Lead",
]

COMP_FIRST = [
    "Alex", "Sam", "Maya", "Liam", "Nora", "Owen", "Tessa", "Gabe",
    "Claire", "Devon", "Elena", "Marcus", "Hannah", "Victor", "Priya", "Daniel",
    "Sofia", "Lucas", "Keiko", "Omar", "Zoe", "Ethan", "Chloe", "Mateo",
    "Aria", "Julian", "Mina", "Noah", "Iris", "Leo", "Toby", "Grace",
]
COMP_LAST = [
    "Miller", "Clark", "Lewis", "Walker", "Hall", "Young", "King", "Wright",
    "Scott", "Green", "Baker", "Adams", "Nelson", "Hill", "Moore", "Taylor",
    "Perez", "Turner", "Phillips", "Parker", "Evans", "Collins", "Stewart", "Morris",
    "Nguyen", "Patel", "Kim", "Chen", "Silva", "Rossi", "Weber", "Novak",
]

PUBLIC_SOCIAL = [
    ("Twitter", "twitter.com", "notify"),
    ("Twitter", "twitter.com", "info"),
    ("X", "x.com", "notify"),
    ("Facebook", "facebookmail.com", "notification"),
    ("Instagram", "mail.instagram.com", "no-reply"),
    ("LinkedIn", "linkedin.com", "notifications-noreply"),
    ("LinkedIn", "linkedin.com", "messages-noreply"),
    ("Reddit", "redditmail.com", "noreply"),
    ("YouTube", "youtube.com", "noreply"),
    ("Discord", "discord.com", "noreply"),
    ("Discord", "discordapp.com", "noreply"),
    ("Twitch", "twitch.tv", "no-reply"),
    ("TikTok", "service.tiktok.com", "noreply"),
    ("Nextdoor", "ss.email.nextdoor.com", "reply"),
    ("Nextdoor", "is.email.nextdoor.com", "reply"),
    ("Snapchat", "snapchat.com", "no_reply"),
    ("Duolingo", "duolingo.com", "hello"),
    ("Wattpad", "wattpadmail.com", "no-reply"),
    ("Zoosk", "messaging.zoosk.com", "info"),
    ("Match", "match.com", "noreply"),
    ("Bumble", "bumble.com", "noreply"),
    ("OkCupid", "okcupid.com", "noreply"),
]

PUBLIC_CARRIERS = [
    ("USPS", "usps.com", "auto-reply"),
    ("USPS Informed Delivery", "email.informeddelivery.usps.com", "uspsinformeddelivery"),
    ("FedEx", "fedex.com", "trackingupdates"),
    ("FedEx Delivery Manager", "fedex.com", "noreply"),
    ("UPS", "ups.com", "pkginfo"),
    ("DHL", "dhl.com", "noreply"),
    ("Royal Mail", "royalmail.com", "noreply"),
    ("PostNL", "postnl.nl", "noreply"),
]

PUBLIC_BANKS = [
    ("Wells Fargo", "notify.wellsfargo.com", "alerts"),
    ("Wells Fargo Online", "notify.wellsfargo.com", "alerts"),
    ("Chase", "chase.com", "no.reply.alerts"),
    ("Capital One", "notification.capitalone.com", "capitalone"),
    ("American Express", "welcome.americanexpress.com", "americanexpress"),
    ("PayPal", "paypal.com", "service"),
    ("PayPal", "mail.paypal.com", "paypal"),
    ("Synchrony Bank", "mail.synchronybank.com", "alerts"),
    ("Wealthfront", "wealthfront.com", "noreply"),
    ("Wealthfront", "em.wealthfront.com", "statements"),
    ("Bank of America", "ealerts.bankofamerica.com", "onlinebanking"),
    ("Credit Karma", "mail.creditkarma.com", "notifications"),
    ("Credit Karma", "reminder.creditkarma.com", "mail"),
    ("Credit Karma", "notifications.creditkarma.com", "mail"),
    ("Robinhood", "robinhood.com", "noreply"),
    ("Fidelity", "mail.fidelity.com", "alerts"),
    ("Vanguard", "vanguard.com", "alerts"),
]

PUBLIC_DEV = [
    ("GitHub", "github.com", "notifications"),
    ("GitLab", "gitlab.com", "gitlab"),
    ("Linear", "linear.app", "notifications"),
    ("Jira", "atlassian.net", "jira"),
    ("Sentry", "md.getsentry.com", "noreply"),
    ("Datadog", "datadoghq.com", "noreply"),
    ("PagerDuty", "pagerduty.com", "no-reply"),
    ("Vercel", "vercel.com", "notifications"),
    ("Cloudflare", "notify.cloudflare.com", "noreply"),
    ("AWS", "amazon.com", "no-reply-aws"),
    ("Netlify", "netlify.com", "notifications"),
    ("Docker Hub", "docker.com", "noreply"),
]

PUBLIC_JOBS = [
    ("Indeed", "match.indeed.com", "alert"),
    ("Glassdoor", "glassdoor.com", "noreply"),
    ("Greenhouse", "greenhouse.io", "no-reply"),
    ("Lever", "hire.lever.co", "no-reply"),
    ("Ashby", "ashbyhq.com", "no-reply"),
    ("Workday", "myworkdayjobs.com", "noreply"),
    ("Wellfound", "wellfound.com", "notifications"),
    ("ZipRecruiter", "ziprecruiter.com", "alerts"),
    ("Handshake", "handshake.com", "notifications"),
]

PUBLIC_HEALTH = [
    ("MyChart", "mychart.pacifichealth.org", "donotreply"),
    ("Quest Diagnostics", "questdiagnostics.com", "noreply"),
    ("Labcorp", "labcorp.com", "no-reply"),
    ("CVS Pharmacy", "cvs.com", "pharmacy"),
    ("Walgreens Pharmacy", "walgreens.com", "noreply"),
    ("One Medical", "onemedical.com", "care"),
    ("Teladoc Health", "teladoc.com", "noreply"),
    ("Kaiser Permanente", "kaiserpermanente.org", "alerts"),
]

PUBLIC_SUPPORT = [
    ("Zendesk Support", "acme.zendesk.com", "support"),
    ("Intercom Support", "intercom.io", "support"),
    ("Help Scout", "helpscout.net", "help"),
    ("ServiceNow", "servicenow.com", "noreply"),
    ("Roblox Support", "roblox.com", "support"),
    ("Apple Support", "email.apple.com", "support"),
    ("Google Support", "google.com", "support"),
]

PUBLIC_EVENTS = [
    ("Google Calendar", "google.com", "calendar-notification"),
    ("Zoom", "zoom.us", "no-reply"),
    ("Calendly", "calendly.com", "notifications"),
    ("Eventbrite", "eventbrite.com", "noreply"),
    ("Ticketmaster", "ticketmaster.com", "customer_support"),
    ("Luma", "lu.ma", "calendar"),
    ("Evite", "evite.com", "info"),
    ("Partiful", "partiful.com", "noreply"),
    ("OpenTable", "opentable.com", "reservations"),
    ("Resy", "resy.com", "noreply"),
]

PUBLIC_STORES_AND_TECH = [
    ("Amazon", "amazon.com", "store-news"),
    ("Best Buy", "email.bestbuy.com", "bestbuyinfo"),
    ("Newegg", "promo.newegg.com", "promo"),
    ("Newegg", "newegg.com", "info"),
    ("Lenovo", "ecomm.lenovo.com", "offers"),
    ("Microsoft Store", "microsoftstoreemail.com", "microsoftstore"),
    ("Microsoft", "e.microsoft.com", "microsoft"),
    ("Microsoft", "communication.microsoft.com", "noreply"),
    ("Adobe", "mail.adobe.com", "mail"),
    ("eBay", "reply.ebay.com", "ebay"),
    ("eBay", "ebay.com", "ebay"),
    ("Walmart", "walmart.com", "help"),
    ("AliExpress", "deals.aliexpress.com", "promotion"),
    ("AliExpress", "selections.aliexpress.com", "notice"),
    ("AliExpress", "newarrival.aliexpress.com", "notice"),
    ("Hulu", "hulumail.com", "hulu"),
    ("Meta Horizon", "email.meta.com", "noreply"),
    ("Oculus", "mail.oculus.com", "noreply"),
    ("Xbox", "engage.xbox.com", "xbox"),
    ("Nintendo", "nintendo.net", "no-reply"),
    ("Steam", "steampowered.com", "noreply"),
    ("NVIDIA", "nvidia.com", "noreply"),
    ("Cloudflare", "em1.cloudflare.com", "info"),
    ("Cloudflare", "em2.cloudflare.com", "noreply"),
    ("Mozilla Add-ons", "mozilla.org", "noreply"),
    ("Fandom", "fandom.com", "community"),
    ("Roblox", "roblox.com", "no-reply"),
    ("DigitalOcean", "news.digitalocean.com", "news"),
    ("Spotify", "spotify.com", "no-reply"),
    ("Apple News", "insideapple.apple.com", "newshighlights"),
    ("Apple", "insideapple.apple.com", "noreply"),
    ("Apple", "email.apple.com", "noreply"),
    ("Bitwarden", "bitwarden.com", "no-reply"),
    ("T-Mobile", "notifications.t-mobile.com", "donotreply"),
    ("US Mobile", "usmobile.com", "help"),
    ("DoorDash", "messages.doordash.com", "no-reply"),
    ("Uber", "uber.com", "uber"),
    ("Dropbox", "dropbox.com", "no-reply"),
    ("Notion", "mail.notion.so", "notify"),
    ("Figma", "figma.com", "comments-noreply"),
    ("Google Docs", "docs.google.com", "comments-noreply"),
]

PERSONAL_FREEMAIL = [
    "gmail.com", "outlook.com", "hotmail.com", "yahoo.com", "icloud.com",
    "proton.me", "fastmail.com", "live.com", "hey.com", "gmx.de", "web.de",
    "orange.fr", "libero.it", "wp.pl", "ziggo.nl", "tuta.io",
]


def _pick(rng, seq, half):
    if half is not None and len(seq) >= 2:
        sub = [x for i, x in enumerate(seq) if i % 2 == half]
        if sub:
            return rng.choice(sub)
    return rng.choice(seq)


def _safe_id(s):
    """Ensures randomly generated IDs never accidentally contain 8514x."""
    if "8514" in s:
        s = s.replace("8514", "4271")
    return s


def _rand_alnum(rng, k):
    return "".join(rng.choice(_ALNUM_UP) for _ in range(k))


def _rand_digits(rng, k):
    return "".join(rng.choice("0123456789") for _ in range(k))


def rand_order_id(rng, style="any"):
    """Richly randomized realistic order/tracking/booking/invoice/ticket IDs."""
    if style == "tracking":
        fmt = rng.randrange(6)
        if fmt == 0:
            s = f"1Z{_rand_alnum(rng, 6)}{_rand_digits(rng, 10)}"
        elif fmt == 1:
            s = f"9400{_rand_digits(rng, 16)}"
        elif fmt == 2:
            s = _rand_digits(rng, rng.choice([10, 12, 14, 15]))
        elif fmt == 3:
            s = f"0034{_rand_digits(rng, 16)}"
        elif fmt == 4:
            s = f"{rng.choice(['LON', 'NYC', 'BER', 'ORD', 'PDX'])}-{rng.randint(10, 999)}"
        else:
            s = f"TRK-{_rand_alnum(rng, 8)}"
        return _safe_id(s)

    if style == "pnr":
        fmt = rng.randrange(5)
        if fmt == 0:
            s = _rand_alnum(rng, 6)
        elif fmt == 1:
            s = f"{rng.randint(1000, 9999)}.{rng.randint(100, 999)}.{rng.randint(100, 999)}"
        elif fmt == 2:
            s = f"{rng.choice(['HA', 'BK', 'TR', 'FL'])}-{_rand_digits(rng, 6)}"
        elif fmt == 3:
            s = f"{rng.choice('ABCDEFGHJKLMNPQRSTUVWXYZ')}{_rand_digits(rng, 8)}"
        else:
            s = f"{_rand_digits(rng, 4)}-{_rand_digits(rng, 4)}-{_rand_digits(rng, 4)}"
        return _safe_id(s)

    if style == "ticket":
        fmt = rng.randrange(6)
        if fmt == 0:
            s = _rand_digits(rng, rng.choice([5, 6, 7, 8]))
        elif fmt == 1:
            s = f"CASE-{_rand_digits(rng, 6)}"
        elif fmt == 2:
            s = f"TKT-{_rand_digits(rng, 6)}"
        elif fmt == 3:
            s = f"0-{_rand_digits(rng, 12)}"
        elif fmt == 4:
            s = f"RMA-{_rand_alnum(rng, 7)}"
        else:
            s = f"{rng.choice(['INC', 'SUP', 'REQ', 'SR'])}-{_rand_digits(rng, 6)}"
        return _safe_id(s)

    if style == "rx":
        fmt = rng.randrange(6)
        if fmt == 0:
            s = _rand_digits(rng, rng.choice([6, 7, 8]))
        elif fmt == 1:
            s = f"RX{_rand_digits(rng, 7)}"
        elif fmt == 2:
            s = f"{_rand_digits(rng, 7)}-{_rand_digits(rng, 5)}"
        elif fmt == 3:
            s = f"{rng.choice(['MRN', 'ENC', 'LAB', 'ACC'])}-{_rand_digits(rng, rng.choice([6, 8]))}"
        elif fmt == 4:
            s = f"{rng.choice('ABCDEFGHJKLMNPRSTUVWXYZ')}{_rand_digits(rng, 2)}-{_rand_digits(rng, 4)}"
        else:
            s = f"{_rand_digits(rng, 3)}-{_rand_digits(rng, 3)}-{_rand_digits(rng, 3)}"
        return _safe_id(s)

    if style == "job":
        fmt = rng.randrange(6)
        if fmt == 0:
            s = f"R{_rand_digits(rng, rng.choice([5, 6, 7]))}"
        elif fmt == 1:
            s = f"JR{_rand_digits(rng, 6)}"
        elif fmt == 2:
            s = f"REQ-{_rand_digits(rng, rng.choice([4, 5, 6]))}"
        elif fmt == 3:
            s = f"{rng.choice(['ENG', 'OPS', 'MKT', 'FIN', 'DES'])}-{rng.randint(100, 9999)}"
        elif fmt == 4:
            s = _rand_digits(rng, rng.choice([4, 5, 6, 7]))
        else:
            s = f"{rng.choice([2026, 2027])}-{_rand_digits(rng, 5)}"
        return _safe_id(s)

    if style == "invoice":
        fmt = rng.randrange(6)
        if fmt == 0:
            s = f"{_rand_digits(rng, 4)}-{_rand_digits(rng, 4)}"
        elif fmt == 1:
            s = f"INV-{rng.choice([2025, 2026, 2027])}-{_rand_digits(rng, 5)}"
        elif fmt == 2:
            s = f"{''.join(rng.choice(_HEX) for _ in range(8)).upper()}-{_rand_digits(rng, 4)}"
        elif fmt == 3:
            s = f"GPA.{_rand_digits(rng, 4)}-{_rand_digits(rng, 4)}-{_rand_digits(rng, 4)}"
        elif fmt == 4:
            s = f"{rng.choice(['D', 'LN', 'FM', 'ST'])}-{_rand_digits(rng, 6)}"
        else:
            s = _rand_digits(rng, rng.choice([7, 9, 11]))
        return _safe_id(s)

    if style == "dev":
        fmt = rng.randrange(5)
        if fmt == 0:
            s = str(rng.randint(12, 9999))
        elif fmt == 1:
            s = f"{rng.choice(['ENG', 'PIC', 'APP', 'CORE', 'INFRA'])}-{rng.randint(10, 9999)}"
        elif fmt == 2:
            s = "".join(rng.choice(_HEX) for _ in range(7))
        elif fmt == 3:
            s = f"v{rng.randint(1, 5)}.{rng.randint(0, 24)}.{rng.randint(0, 12)}"
        else:
            s = _rand_digits(rng, 5)
        return _safe_id(s)

    # Default / general order number: 12 varied real-world formats.
    fmt = rng.randrange(12)
    if fmt == 0:
        s = f"{rng.randint(100, 999)}-{_rand_digits(rng, 7)}-{_rand_digits(rng, 7)}"
    elif fmt == 1:
        s = _rand_digits(rng, rng.choice([5, 6, 7, 8, 9, 10]))
    elif fmt == 2:
        s = f"ORD-{_rand_digits(rng, rng.choice([6, 7, 8]))}"
    elif fmt == 3:
        s = f"{rng.choice(['US', 'EU', 'UK', 'CA', 'JP', 'AU'])}{_rand_digits(rng, 7)}"
    elif fmt == 4:
        s = f"{rng.choice(['BBY01', 'WM', 'TG', 'BH', 'PT', 'WP', 'SF', 'GF'])}-{_rand_digits(rng, rng.choice([6, 8, 10]))}"
    elif fmt == 5:
        s = f"R{_rand_digits(rng, 9)}"
    elif fmt == 6:
        s = f"{_rand_alnum(rng, 3)}{_rand_digits(rng, 7)}"
    elif fmt == 7:
        s = f"{_rand_digits(rng, 4)}-{_rand_digits(rng, 4)}"
    elif fmt == 8:
        s = f"{rng.choice('ABCDEFGHJKLMNPQRSTUVWXYZ')}{_rand_digits(rng, 6)}"
    elif fmt == 9:
        s = f"INV-{_rand_digits(rng, 6)}"
    elif fmt == 10:
        s = f"{_rand_alnum(rng, 4)}-{_rand_alnum(rng, 4)}"
    else:
        s = str(rng.randint(1000, 999999))
    return _safe_id(s)


def _synth_brand(rng, half):
    a = _pick(rng, COMP_BRAND_A, half)
    b = _pick(rng, COMP_BRAND_B, half)
    name = a + b
    dom = f"{name.lower()}.{rng.choice(COMP_TLDS)}"
    return name, dom


def _money(rng):
    return rng.choice([
        f"${rng.randint(2, 99)}.{rng.choice(['00', '99', '49', '50', '95', '25', '80'])}",
        f"${rng.randint(100, 2999)}.{rng.choice(['00', '50', '25', '99', '40', '15'])}",
        f"${rng.randint(5, 850)}",
        f"€{rng.randint(5, 650)}.{rng.choice(['00', '90', '50', '80'])}",
        f"£{rng.randint(5, 450)}.{rng.choice(['00', '99', '50'])}",
    ])


def _maybe_empty_preview(rng, preview, empty_prob=0.40):
    if rng.random() < empty_prob:
        return ""
    if rng.random() < 0.08:
        return preview.lower()
    return preview


def _maybe_unsub(rng, dom, prob):
    if rng.random() >= prob:
        return ""
    if rng.random() < 0.35:
        return f"<mailto:unsubscribe@{dom}>"
    return f"<https://{dom}/email/unsubscribe?id={_safe_id(str(rng.randint(10000, 99999)))}>"


# =============================================================================
# 1. PROMOTIONS
# =============================================================================
_PROMO_SUBJ = [
    "Check out new titles for {brand}",
    "Check out today's deals at {brand}",
    "Check out what's new this month on {brand}",
    "Check out our newest {prod} lineup",
    "Check out these weekend savings on {prod}",
    "Check out our top picks for you",
    "Reminder: Spring Sale deals on now",
    "Final Reminder: Save up to {pct}% before midnight",
    "Reminder | You can still take advantage of these holiday savings",
    "Don't Forget! Earn {money}: Participate in our new survey",
    "End of summer deals: starts now!",
    "Survey is closing soon. Don't miss out on this reward!",
    "Last chance to earn rewards with {brand}",
    "Final Days ⏳ Semi-Annual Sale at {brand}",
    "Don't forget: your {money} voucher expires tonight",
    "Last call for {pct}% off {prod}",
    "See recommendations just for you",
    "End your week with a movie marathon on {brand}",
    "Introducing {prod} from {brand}",
    "Meet the new {prod} 2026",
    "{prod} is available now",
    "Upgrade your gear & accessories today",
    "Top {prod} — picks for you ✨",
    "Refreshed apps, worlds and more on {brand}",
    "Trade in, get cash, upgrade to a new {prod}",
    "Exclusive Offer: Get {brand} Plus for only {money}/month",
    "Get 1 free month of {brand} Premium this weekend",
    "Claim Your {money} Coupon Pack (Ends Soon)",
    "Top deals are here to shop",
    "{money} Price Drop! Save on {prod}",
    "Back in Stock at {brand}: {prod}",
    "Upgrade to {prod} with {brand} Pro",
    "New Year, more savings! Unwrap cash back deals",
    "Active deals are live — save up to {pct}%",
    "Wanna win {n}00 bonus coins? 💰",
    "New Paid Survey Available — earn {money}",
    "Come back and keep earning with {brand}",
    "PaidEmail from {brand}: new offers inside",
    "{prod} is a customer favorite",
    "Heads up! Your bank account will thank you for checking out these savings",
    "Book your holiday flights today from {money}!",
    "Use your miles to book a cruise or hotel getaway",
    "Save {pct}% on {brand} Premium for {n} months",
    "Gift {brand} Pro and get a holiday reward",
    "Enter to get a free gift kit — {brand} Survey inside!",
    "Help lower electricity bills with {brand} Solar & Battery",
    "Now taking dinner reservations near you on {brand}",
    "Book tables with {brand} Reservations",
    "Your reservation at The Golden Castle awaits — play the new update!",
    "Pre-order {prod} now — reserve yours today",
    "Score a free bonus gift with {prod} pre-order",
    "Checkout Reminder — complete your {brand} enrollment",
    "Checkout Reminder",
    "Earn a {money} statement credit with a {brand} Mastercard",
    "Get your Credit Scores FREE for a limited time!",
    "There's more to the {brand} app than meal delivery, {first}",
    "Order Saturdays for this month's streak and earn {money} off",
]
_PROMO_PREVS = [
    "View online. Explore our newest offers and limited-time deals before they end.",
    "Tap to claim · Auto-applied at checkout · Save up to {pct}% on {prod}.",
    "Limited-time offer for members. Shop {prod} and more at {brand}. Terms apply.",
    "Don't miss out! Claim your exclusive deal today. Unsubscribe anytime.",
    "Can't-miss deals up to {pct}% off · {money} · Shop now before they sell out.",
    "Your higher score unlocked new credit card offers with cash back rewards. Apply now.",
    "Earn {money} when you complete our 10-minute survey. Spots fill fast!",
    "Discover what's new this season at {brand}. Free shipping on orders over {money}.",
]


def _gen_promo(rng, half):
    r = rng.random()
    first = rng.choice(COMP_FIRST)
    prod = _pick(rng, COMP_PRODUCTS, half)
    pct = rng.choice([10, 15, 20, 25, 30, 40, 50, 60, 70])
    money = _money(rng)
    n = rng.randint(2, 9)

    if r < 0.25:
        if rng.random() < 0.35:
            brand, dom, local = rng.choice(PUBLIC_BANKS)
            sub_pool = [
                "Congratulations, {first}! Here's your invitation to apply for the {brand} Cashback Mastercard",
                "Confirmed — {first}! You're pre-approved for {brand} Rewards Card",
                "Your hard work has paid off, {first} — unlock new credit card offers",
                "Earn {money} cash back with a new {brand} card — apply now",
                "{money} Price Drop! Save on {prod}",
                "Earn a {money} statement credit with a {brand} Mastercard",
                "Exclusive cardmember offer: earn {pct}% back at dining & travel",
            ]
        elif rng.random() < 0.55:
            brand, dom, local = rng.choice(PUBLIC_SOCIAL)
            sub_pool = [
                "{first}, enjoy {pct}% off {brand} Premium for {n} months",
                "Gift {brand} Pro and get a seasonal reward 🎁",
                "Reminder | You can still take advantage of these Black Friday savings",
                "Try {brand} Plus free for 1 month — claim offer",
            ]
        else:
            brand, dom, local = rng.choice(PUBLIC_STORES_AND_TECH)
            sub_pool = _PROMO_SUBJ
    else:
        brand, base_dom = _synth_brand(rng, half)
        sub_prefix = rng.choice(["", "", "e.", "em.", "promo.", "deals.", "offers.", "mail.", "shop.", "engage.", "ecomm."])
        dom = sub_prefix + base_dom
        local = rng.choice(["offers", "deals", "news", "promo", "hello", "marketing", "noreply", "info", "store", "rewards"])
        sub_pool = _PROMO_SUBJ

    subj = _pick(rng, sub_pool, half).format(brand=brand, prod=prod, pct=pct, money=money, first=first, n=n)
    prev = _pick(rng, _PROMO_PREVS, half).format(brand=brand, prod=prod, pct=pct, money=money)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.45)
    unsub = _maybe_unsub(rng, dom, 0.72)
    name = rng.choice([brand, brand, f"{brand} Deals", f"{brand} Store", ""])
    return dict(
        lang="en", name=name, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=unsub, list_id="", list_post=False, category="promotions", kind="comp_promo",
        target={"promotions": 1.0},
    )


# =============================================================================
# 2. SECURITY — sign-ins, password resets, 2FA/MFA, recovery, deletions,
#    identity verification (including from carriers, banks, social, stores!)
# =============================================================================
_SEC_SUBJS = [
    "New Device Logged In From Safari Extension",
    "New sign-in to {brand} from Safari on macOS",
    "Security alert: new or unusual {brand} login",
    "Did you log in to {brand} from somewhere new?",
    "2FA Setup Confirmation — {brand}",
    "{brand} Multifactor Authentication enabled",
    "Your Recovery Email Has Been Updated on {brand}",
    "Verify Your Email Address to Complete {brand} Account Setup",
    "Confirm your {brand} account, {first}",
    "Your {brand} Password Inquiry",
    "{brand} Password Reset Request",
    "{brand} - Forgotten Password",
    "Your {brand} password was changed",
    "Keep your {brand} Account safe and secure.",
    "Help us protect your {brand} account",
    "An update on your {brand} account security",
    "Did you just add an email address to {brand}?",
    "Did you just remove an email address from {brand}?",
    "Your {brand} email address has been changed",
    "Your {brand} contact information has been updated",
    "Your biometric sign-on is set on {brand}!",
    "Update on Recent Security Incident at {brand}",
    "Account Scheduled for Deletion — {brand}",
    "Your {brand} account is about to be deleted",
    "Your account on {dom} has been deleted",
    "Request received: Closing {brand} account",
    "{brand} Identity Verification",
    "{brand} confirmation code: {code}",
    "Two-factor authentication enabled on {brand}",
    "Passkey added to your {brand} account",
    "Your {brand} ID was used to sign in on a MacBook Pro",
    "New sign-in to your {brand} account on Linux",
]
_SEC_PREVS = [
    "We noticed a new sign-in from Safari on macOS near {city}, {st}. If this wasn't you, secure your account immediately.",
    "The password for your {brand} account was updated today. If you didn't make this change, reset it right away.",
    "Two-factor authentication was turned on for your account. Save your recovery codes in a safe place.",
    "Click the button below to verify your email address and finish securing your {brand} account.",
    "Someone signed in to your {brand} account from a new device. Review recent account activity.",
    "If you did not request this change to your {brand} security settings, contact us immediately.",
]


def _gen_security(rng, half):
    first = rng.choice(COMP_FIRST)
    city, st, _ = rng.choice(SYNTH_PLACES)
    code = f"{_rand_alnum(rng, 3)}-{_rand_alnum(rng, 3)}"
    r = rng.random()
    if r < 0.40:
        pool_src = rng.choice([PUBLIC_CARRIERS, PUBLIC_BANKS, PUBLIC_SOCIAL, PUBLIC_STORES_AND_TECH])
        brand, dom, local = rng.choice(pool_src)
    else:
        brand, base_dom = _synth_brand(rng, half)
        dom = rng.choice(["", "security.", "accounts.", "accountprotection.", "mail."]) + base_dom
        local = rng.choice(["security", "no-reply", "noreply", "security-noreply", "account", "donotreply"])

    subj = _pick(rng, _SEC_SUBJS, half).format(brand=brand, dom=dom, first=first, code=code)
    prev = _pick(rng, _SEC_PREVS, half).format(brand=brand, city=city, st=st)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.42)
    name = rng.choice([brand, brand, f"{brand} Security", f"{brand} Account", ""])
    return dict(
        lang="en", name=name, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub="", list_id="", list_post=False, category="security", kind="comp_security",
        target=({"security": 0.65, "updates": 0.35} if subj.startswith(("Verify Your Email", "Confirm your"))
                else {"security": 1.0}),
    )


# =============================================================================
# 3. EVENTS — calendar invites, RSVPs, Zoom/Meet reminders, appointments,
#    event/concert/movie tickets, restaurant reservations
# =============================================================================
_EVT_SUBJS = [
    "Invitation: {topic} @ {day} 10am - 11am",
    "Updated invitation: {topic} @ {day} 2pm - 3pm",
    "Canceled event: {topic} on {day}",
    "Reminder: {topic} starts in 15 minutes",
    "Reminder: {brand} appointment tomorrow at 10:30 AM",
    "Appointment confirmed for {day} at {brand}",
    "Your upcoming {brand} Genius Bar reservation",
    "Your tickets for {brand} Live on {day} (Order #{order})",
    "RSVP confirmed: {topic} meetup in {city}",
    "Booking confirmation: table for {n} at {brand}",
    "Zoom meeting reminder: {topic} starts in 10 minutes",
    "New event booked via {brand}: {first} on {day}",
    "You're invited: {topic} Summit on {day}",
    "Rescheduled: {topic} — now {day} at 3:30 PM",
]
_EVT_PREVS = [
    "You have been invited to the following event. Organizer: {first}. Going? Yes - Maybe - No.",
    "Your scheduled Zoom meeting begins shortly. Join URL and dial-in details inside.",
    "Remember to bring a photo ID. Confirm or reschedule your appointment online.",
    "Order #{order}: {n} tickets for {day} at 8:00 PM. Show QR code at the entrance.",
    "Your table reservation for {n} guests on {day} at 7:30 PM is confirmed. Modify anytime.",
    "The organizer updated the time for this calendar event. View updated details.",
]


def _gen_events(rng, half):
    first = rng.choice(COMP_FIRST)
    city, _, _ = rng.choice(SYNTH_PLACES)
    topic = _pick(rng, COMP_TOPICS, half).title()
    order = rand_order_id(rng, "any")
    n = rng.randint(2, 6)
    day = rng.choice(["Mon", "Tue", "Thu Dec 17", "Fri", "Saturday", "tomorrow"])

    if rng.random() < 0.55:
        brand, dom, local = rng.choice(PUBLIC_EVENTS)
    else:
        brand, base_dom = _synth_brand(rng, half)
        dom = rng.choice(["", "calendar.", "events.", "bookings.", "mail."]) + base_dom
        local = rng.choice(["calendar-notification", "reminders", "events", "noreply", "reservations", "tickets"])

    subj = _pick(rng, _EVT_SUBJS, half).format(brand=brand, topic=topic, day=day, order=order, city=city, n=n, first=first)
    prev = _pick(rng, _EVT_PREVS, half).format(first=first, order=order, n=n, day=day)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.38)
    name = rng.choice([brand, brand, f"{brand} Calendar", f"{brand} Events", ""])
    return dict(
        lang="en", name=name, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=_maybe_unsub(rng, dom, 0.25), list_id="", list_post=False, category="events", kind="comp_events",
        target={"events": 1.0},
    )


# =============================================================================
# 4. DEVELOPER — GitHub/GitLab PRs, CI builds, Sentry/Datadog/PagerDuty alerts,
#    cloud quotas, deployments, releases, API keys, repo transfers, Linear/Jira
# =============================================================================
_DEV_SUBJS = [
    "[{brand}/{slug}] Fix crash on empty header (#{devid})",
    "[{brand}/{slug}] Run failed: CI - main ({commit})",
    "[{brand}/{slug}] Pull request #{devid} merged by {first}",
    "[{brand}/{slug}] Repository transfer from @{first}",
    "Failed: {brand}/{slug} #{devid} on main",
    "{first} assigned {devid} to you: Improve {topic}",
    "[ALERT] {brand}-Prod: High error rate in sync_worker",
    "Deployment succeeded for {slug} ({commit})",
    "Database storage reaching {pct}% of quota on {slug}-prod",
    "Billing Alarm: Forecasted cloud spend exceeded {money}",
    "Domain renewal reminder: {slug}.dev expires in {n} days",
    "New release {ver} published on {brand}/{slug}",
    "API rate limit warning on {slug} production",
    "New API key created on {brand}",
    "{n}.64 GB of data transferred from {n} of your sites in April",
    "[{brand}] Task marked \"Closed\": Refactor {topic}",
    "Weekly Request Summary for {brand} ({n}0k API calls)",
    "Webhook delivery failing for endpoint on {brand}",
]
_DEV_PREVS = [
    "{first} requested your review on #{devid}. +42 -11 across {n} files. View pull request on {brand}.",
    "Workflow CI failed on branch main. Job clippy exited with code 1. View build logs.",
    "Triggered rule: > 50 events in 5 minutes affecting {n} users. View stack trace in {brand}.",
    "Your project database is using 6.8 GB of its 8 GB disk allocation. Prune old rows or upgrade.",
    "{first} merged pull request #{devid}: Refactor connection pooler into main.",
    "CloudWatch billing alarm triggered in us-east-1. Review Cost Explorer in the console.",
]


def _gen_developer(rng, half):
    first = rng.choice(COMP_FIRST)
    topic = _pick(rng, COMP_TOPICS, half)
    slug = topic.replace(" ", "-")[:14]
    devid = rand_order_id(rng, "dev")
    commit = "".join(rng.choice(_HEX) for _ in range(7))
    ver = f"v{rng.randint(1, 4)}.{rng.randint(0, 18)}.{rng.randint(0, 9)}"
    money = _money(rng)
    pct = rng.choice([80, 85, 90, 95])
    n = rng.randint(2, 29)

    if rng.random() < 0.60:
        brand, dom, local = rng.choice(PUBLIC_DEV)
    else:
        brand, base_dom = _synth_brand(rng, half)
        dom = rng.choice(["", "notify.", "builds.", "alerts.", "ci."]) + base_dom
        local = rng.choice(["notifications", "builds", "noreply", "no-reply", "alerts", "ci"])

    subj = _pick(rng, _DEV_SUBJS, half).format(
        brand=brand, slug=slug, devid=devid, commit=commit, first=first,
        topic=topic, pct=pct, money=money, n=n, ver=ver,
    )
    prev = _pick(rng, _DEV_PREVS, half).format(first=first, devid=devid, n=n, brand=brand)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.40)
    list_id = f"{brand.lower()}/{slug}.{dom}" if dom == "github.com" and rng.random() < 0.5 else ""
    return dict(
        lang="en", name=brand, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=_maybe_unsub(rng, dom, 0.35), list_id=list_id, list_post=False, category="developer", kind="comp_developer",
        target={"developer": 1.0},
    )


# =============================================================================
# 5. JOBS — job alerts, applications received, interview portals, recruiting
# =============================================================================
_JOB_SUBJS = [
    "{role} at {brand} in {city}, {st} and {n} more new jobs",
    "New job matches for {role} in {city}, {st} {zip}",
    "Job Alert: {n} new remote {role} roles this week",
    "Thank you for applying to {brand} ({role})",
    "Application received — {role} at {brand}",
    "Update on your application for {role} at {brand}",
    "Interview invitation: {role} at {brand}",
    "Your technical screen with {brand} is scheduled for {day}",
    "{brand} Recruiting: Next steps for {role}",
    "Action required: Complete your {brand} candidate assessment",
    "New jobs matching \"{role}\" — apply on {brand}",
    "Hiring team message regarding your {role} application (#{order})",
    "Your application for {role} (Req {order})",
    "{brand} is hiring: {role}",
    "Recommended jobs for you",
    "We've reviewed your application",
    "Your interview with {brand} is confirmed",
    "{n} companies viewed your profile",
    "Offer letter from {brand}",
    "Unfortunately, we've decided to move forward with other candidates",
]
_JOB_PREVS = [
    "We received your application for {role} at {brand}. Our recruiting team will review your resume and follow up.",
    "{n} new roles posted in the last 24 hours near {city}, {st}. View salary ranges and apply on {brand}.",
    "Our hiring team would like to invite you to schedule a 45-minute interview for the {role} position.",
    "Thank you for your interest in {brand}. Log in to the candidate portal to check your application status.",
    "Based on your saved job alert: {role} (Remote) and {n} other open positions.",
]


def _gen_jobs(rng, half):
    role = _pick(rng, COMP_ROLES, half)
    city, st, zc = rng.choice(SYNTH_PLACES)
    n = rng.randint(2, 15)
    order = rand_order_id(rng, "job")
    day = rng.choice(["Monday", "Wednesday", "Thursday", "Friday"])

    if rng.random() < 0.55:
        brand, dom, local = rng.choice(PUBLIC_JOBS)
    else:
        brand, base_dom = _synth_brand(rng, half)
        dom = rng.choice(["", "careers.", "jobs.", "talent.", "recruiting."]) + base_dom
        local = rng.choice(["careers", "jobs", "recruiting", "talent", "no-reply", "noreply", "hiring"])

    subj = _pick(rng, _JOB_SUBJS, half).format(role=role, brand=brand, city=city, st=st, zip=zc, n=n, day=day, order=order)
    prev = _pick(rng, _JOB_PREVS, half).format(role=role, brand=brand, city=city, st=st, n=n)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.40)
    name = rng.choice([brand, f"{brand} Careers", f"{brand} Recruiting", f"{brand} Jobs", ""])
    return dict(
        lang="en", name=name, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=_maybe_unsub(rng, dom, 0.45), list_id="", list_post=False, category="jobs", kind="comp_jobs",
        target={"jobs": 1.0},
    )


# =============================================================================
# 6. HEALTH — patient portals (MyChart), lab results, pharmacy/Rx, medical EOB
# =============================================================================
_HEALTH_SUBJS = [
    "You have a new test result in {brand}",
    "Your lab results from {brand} are ready to view",
    "New message from your care team on {brand}",
    "Your prescription #{order} is ready for pickup at {brand}",
    "Rx refill reminder from {brand} Pharmacy",
    "After-visit clinical summary from {brand}",
    "Your telehealth visit with {brand} is confirmed for {day}",
    "Explanation of Benefits (EOB) ready in your {brand} health portal",
    "Annual checkup & immunization reminder from {brand}",
    "Dental cleaning appointment confirmed at {brand} for {day}",
    "Blood work report uploaded to your {brand} patient portal",
    "Medication refill processed — Rx #{order}",
    "Your prescription is ready for pickup",
    "Prescription ready: {n} item(s) at {brand}",
    "Your {brand} pharmacy order is ready",
    "Time to refill Rx #{order}",
    "Your test results are available",
    "Reminder: your appointment with Dr. {first} on {day}",
    "Your vaccination record has been updated",
    "Message from your doctor's office",
    "Your insurance claim for your visit on {day} was processed",
    "Your {brand} visit summary is ready",
]
_HEALTH_PREVS = [
    "Sign in to your {brand} patient portal to view your new lab result and message from Dr. {first}.",
    "Your prescription #{order} has been filled and is ready for pickup at the {city} pharmacy counter.",
    "A new medical claim summary (EOB) for your visit on {day} is ready in your member health portal.",
    "View your after-visit summary, care plan, and follow-up instructions in {brand}.",
    "Your virtual care appointment begins {day} at 11:00 AM. Join via the {brand} patient portal.",
    "Rx #{order} is ready. Pick up at the pharmacy counter within 7 days or it will be returned to stock.",
    "Dr. {first} sent you a message. Sign in to read it securely.",
    "Bring your insurance card and arrive 15 minutes early. Reply C to confirm.",
    "Your provider has released new results. They may not have reviewed them yet.",
]


def _gen_health(rng, half):
    first = rng.choice(COMP_LAST)
    city, _, _ = rng.choice(SYNTH_PLACES)
    order = rand_order_id(rng, "rx")
    day = rng.choice(["Monday", "Tuesday", "Thursday", "Friday"])

    if rng.random() < 0.55:
        brand, dom, local = rng.choice(PUBLIC_HEALTH)
    else:
        b, base_dom = _synth_brand(rng, half)
        brand = rng.choice([f"{b} Health", f"{b} Clinic", f"{b} Pharmacy", f"{b} Medical", f"{b} MyChart"])
        dom = rng.choice(["", "mychart.", "portal.", "patient.", "pharmacy."]) + base_dom
        local = rng.choice(["donotreply", "noreply", "no-reply", "care", "pharmacy", "portal", "notifications"])

    subj = _pick(rng, _HEALTH_SUBJS, half).format(brand=brand, order=order, day=day, first=first, n=rng.randint(1, 4))
    prev = _pick(rng, _HEALTH_PREVS, half).format(brand=brand, first=first, order=order, city=city, day=day, n=rng.randint(1, 4))
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.38)
    return dict(
        lang="en", name=brand, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=_maybe_unsub(rng, dom, 0.15), list_id="", list_post=False, category="health", kind="comp_health",
        target={"health": 1.0},
    )


# =============================================================================
# 7. SUPPORT — helpdesk tickets, support cases, agent replies, RMAs, reports
# =============================================================================
_SUP_SUBJS = [
    "[Request #{tkt}] Your support ticket has been updated",
    "Re: [Ticket #{tkt}] {topic}",
    "{brand} Support Ticket {tkt}",
    "Case #{tkt} resolved — {brand} Support",
    "Helpdesk ticket #{tkt} received",
    "[{brand} Support] Re: Changing email address - (#{tkt})",
    "CASE-{tkt}: Your report about @{first} has been received.",
    "Price Adjustment Inquiry for {prod} - Case ID [{tkt}]",
    "RMA Warranty Case #{tkt} — {brand} Support",
    "[Request received] {brand} Helpdesk #{tkt}",
    "Support request received regarding {topic} (#{tkt})",
    "How would you rate the support you received on ticket #{tkt}?",
]
_SUP_PREVS = [
    "A support agent has replied to your ticket #{tkt}. Reply to this email or view the ticket online.",
    "Our engineering support team updated your ticket #{tkt}. Log into the support portal to respond.",
    "We received your support request and assigned Case #{tkt}. Expected response time: 24 hours.",
    "Your support case #{tkt} has been marked resolved. Reply anytime to reopen it.",
    "Your RMA return authorization #{tkt} has been approved by {brand} Customer Care.",
]


def _gen_support(rng, half):
    first = rng.choice(COMP_FIRST)
    prod = _pick(rng, COMP_PRODUCTS, half)
    topic = _pick(rng, COMP_TOPICS, half)
    tkt = rand_order_id(rng, "ticket")

    if rng.random() < 0.50:
        brand, dom, local = rng.choice(PUBLIC_SUPPORT)
    else:
        b, base_dom = _synth_brand(rng, half)
        brand = rng.choice([f"{b} Support", f"{b} Helpdesk", f"{b} Care", b])
        dom = rng.choice(["", "support.", "help.", "desk."]) + base_dom
        local = rng.choice(["support", "help", "helpdesk", "noreply", "cases", "care"])

    subj = _pick(rng, _SUP_SUBJS, half).format(tkt=tkt, brand=brand, topic=topic, first=first, prod=prod)
    prev = _pick(rng, _SUP_PREVS, half).format(tkt=tkt, brand=brand)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.40)
    return dict(
        lang="en", name=brand, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=_maybe_unsub(rng, dom, 0.15), list_id="", list_post=False, category="support", kind="comp_support",
        target={"support": 1.0},
    )


# =============================================================================
# 8. UPDATES — general app/account/doc/policy/quota/welcome/education notices
# =============================================================================
_UPD_SUBJS = [
    "Updates to our Terms of Service and Privacy Policy",
    "Notice of Policy Updates — {brand}",
    "My {brand} Gold Points are being discontinued",
    "Your {brand} storage is almost full ({pct}% used)",
    "Member, Activate your {brand} Account",
    "Welcome to {brand}!",
    "Welcome to {brand} — Your #1 Source for Tech",
    "Get started with {topic} on {brand}",
    "{first} shared a document with you: \"{topic}\"",
    "{first} invited you to edit \"{topic}\" in {brand}",
    "{first} commented on \"{topic}\" in {brand}",
    "Your {brand} eSIM transfer is completed for your line ending in {last4}",
    "Preview {city} conference sessions and training opportunities",
    "Free interactive business trainings from {brand}",
    "Shopping, setup, or training — product experts can help",
    "Your corporate training continues on {brand}",
    "California introduces stronger privacy bills — {brand} Policy Alert",
    "Page on {brand} Wiki has been edited by {first}",
    "{brand} Add-on User Rating: {topic}",
    "{brand} Add-on v2.{n}.1 Updated",
    "Installing an Operating System on your new {prod} DIY Edition #{order}",
    "Your {brand} data package is ready!",
    "Your {brand} plan will renew on {day}",
    "Grade posted: {topic} — Assignment {n}",
    "Lawmakers announce bill to ban single-use plastic — {brand} update",
    "Account update from {brand}",
]
_UPD_PREVS = [
    "We're updating our Terms of Service and Privacy Notice effective next month. No action is needed.",
    "You've used 1.92 TB of your 2 TB storage quota on {brand}. Free up space to keep syncing.",
    "{first} invited you to collaborate on \"{topic}\". Open in {brand} to view changes.",
    "Your requested data export archive is ready to download from your {brand} account settings.",
    "Your Standard plan ({money}/month) will automatically renew on {day}. Manage membership anytime.",
    "A new grade has been posted for Assignment {n}. Log in to view instructor feedback.",
]


def _gen_updates(rng, half):
    first = rng.choice(COMP_FIRST)
    city, _, _ = rng.choice(SYNTH_PLACES)
    prod = _pick(rng, COMP_PRODUCTS, half)
    topic = _pick(rng, COMP_TOPICS, half)
    order = rand_order_id(rng, "any")
    last4 = _safe_id(f"{rng.randint(1000, 9999)}")
    money = _money(rng)
    pct = rng.choice([88, 92, 96, 98])
    n = rng.randint(2, 12)
    day = rng.choice(["Monday", "Friday", "Dec 20", "Jan 15"])

    if rng.random() < 0.48:
        brand, dom, local = rng.choice(PUBLIC_STORES_AND_TECH)
    else:
        brand, base_dom = _synth_brand(rng, half)
        dom = rng.choice(["", "notify.", "notifications.", "mail.", "docs.", "account."]) + base_dom
        local = rng.choice(["noreply", "no-reply", "donotreply", "notifications", "info", "notify", "comments-noreply"])

    subj = _pick(rng, _UPD_SUBJS, half).format(
        brand=brand, first=first, city=city, prod=prod, topic=topic,
        order=order, last4=last4, pct=pct, n=n, day=day,
    )
    prev = _pick(rng, _UPD_PREVS, half).format(brand=brand, first=first, topic=topic, money=money, day=day, n=n)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.42)
    return dict(
        lang="en", name=brand, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=_maybe_unsub(rng, dom, 0.30), list_id="", list_post=False, category="updates", kind="comp_updates",
        target={"updates": 1.0},
    )


# =============================================================================
# 9. SOCIAL
# =============================================================================
_SOCIAL_NOISY_POSTS = [
    "{first} Tweeted: Baking the new animations now.",
    "{first} tweeted: This train delay is wild today.",
    "\"{first} just used GitHub to log into a burger shop and got a coupon\"",
    "\"Two passengers removed from a flight after argument over seats...\"",
    "\"Welcome to the future, everyone\"",
    "\"Payment question for freelance designers\"",
    "Popular video by {first}: \"Hilarious flight attendant story!\"",
    "{first}: \"Minecraft Adventure Map #{n} - The Trivia!\" and more",
    "{first} uploaded: \"Full review of the new {prod} DIY Edition\"",
    "COWARD!!",
    "We're Hiring! Part-time help needed in Oakwood",
    "Lost golden retriever near Maple Street — please share",
    "Anyone recommend a good plumber near {city}?",
    "{n}0 new singles we think you'll like: {first}_{n}8, 2{n} years old from {city}, and more!",
    "SmartPick - {first}{last4}",
    "You have {n} new matches near {city} on {brand}!",
    "{first} liked your profile on {brand}",
    "Read a new story from {first} on {brand}",
    "{first} wanted you to know about their new chapter",
    "Trending in r/{topic_slug}: Why everyone is switching tools",
    "u/{first} replied to your comment in r/{topic_slug}",
    "Popular in your network: {first} shared a post about {topic}",
    "{first} posted a new reel on {brand}",
    "LEVEL UP | World Championship Edition — watch live on {brand}",
    "{first} started following you on {brand}",
    "{first} sent you a direct message on {brand}",
]
_SOCIAL_PREVS = [
    "See more posts and replies from people you follow on {brand}.",
    "To the person who left a note in the neighborhood... Reply on {brand}.",
    "Help us spread the word in {city}. View neighborhood post on {brand}.",
    "Open {brand} to see your new matches and start chatting.",
    "Watch now on {brand}. You're receiving this because you subscribe to {first}.",
    "Reply to this comment or view the full thread on {brand}.",
]


def _gen_social(rng, half):
    first = rng.choice(COMP_FIRST)
    city, _, _ = rng.choice(SYNTH_PLACES)
    prod = _pick(rng, COMP_PRODUCTS, half)
    topic = _pick(rng, COMP_TOPICS, half)
    topic_slug = topic.replace(" ", "")
    n = rng.randint(2, 9)
    last4 = _safe_id(f"{rng.randint(1000, 9999)}")

    if rng.random() < 0.72:
        brand, dom, local = rng.choice(PUBLIC_SOCIAL)
    else:
        brand, base_dom = _synth_brand(rng, half)
        dom = rng.choice(["", "mail.", "messaging.", "service."]) + base_dom
        local = rng.choice(["notify", "noreply", "no-reply", "notifications", "info", "reply"])

    subj = _pick(rng, _SOCIAL_NOISY_POSTS, half).format(
        first=first, brand=brand, city=city, prod=prod, topic=topic,
        topic_slug=topic_slug, n=n, last4=last4,
    )
    prev = _pick(rng, _SOCIAL_PREVS, half).format(first=first, brand=brand, city=city)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.50)
    unsub = _maybe_unsub(rng, dom, 0.55)
    name = rng.choice([brand, brand, f"{brand} Notifications", "Popular in your network", ""])
    return dict(
        lang="en", name=name, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=unsub, list_id="", list_post=False, category="social", kind="comp_social",
        target={"social": 1.0},
    )


# =============================================================================
# 10. NEWSLETTERS
# =============================================================================
_NL_HEADLINES = [
    "The future of {topic}, when to ask for a flight upgrade, and more",
    "Big changes coming to Social Security, the founders making $1 million, and more",
    "How to get the best deal on a car, a surprising happiness study, and more",
    "Why retail giants are in trouble, the new {topic} wave, and more",
    "The {topic} shift, how wealthy parents transfer money, and more",
    "Six ways the budget talks could shift, {topic} trends, and more",
    "What we know and don't know about {topic}",
    "The {brand} Newsletter: {topic} & weekly picks",
    "{brand} Transmission | Monthly Edition",
    "{brand} Insider #{n}: deep dive into {topic}",
    "July Blog Recap: {topic}, cloud risks, and more!",
    "Launch Week Day {n}: Realtime updates and {topic}",
    "Weekly Digest: Top stories on {topic}",
    "{first}'s Digest: What did history get right about {topic}?",
    "Why save the media? Notes on {topic}",
    "{brand} PC Buying Guide: {prod} tested and reviewed",
    "The Morning Briefing: {topic} and global markets",
    "Sunday Letters: what I'm reading on {topic}",
    "Theaters brace for record weekend, plus {topic}",
    "🔮 The {topic} edition — {brand} Snacks",
    "Why {city} is rethinking transit, plus {n} stories to read",
    "A short note on {topic} — Issue #{n}",
]
_NL_PREVS = [
    "View in browser. Good morning! Here are today's top stories on {topic}.",
    "Read online. In this edition: essays, reporting, and links worth your time.",
    "Forwarded this email? Subscribe here. Today's briefing in five minutes.",
    "{first}'s Digest ----- Question: What matters most in {topic}? Read more answers.",
    "Take a look at what's new in {topic} this week. Read the full post online.",
    "An excerpt from our latest essay on {topic}. Read in browser.",
]


def _gen_newsletter(rng, half):
    first = rng.choice(COMP_FIRST)
    city, _, _ = rng.choice(SYNTH_PLACES)
    prod = _pick(rng, COMP_PRODUCTS, half)
    topic = _pick(rng, COMP_TOPICS, half)
    n = rng.randint(2, 99)

    if rng.random() < 0.25:
        brand, dom, local = rng.choice([
            ("Apple News", "insideapple.apple.com", "newshighlights"),
            ("Quora Digest", "quora.com", "english-digest-noreply"),
            ("Morning Brew", "morningbrew.com", "crew"),
            ("Medium Daily Digest", "medium.com", "noreply"),
            ("The New York Times", "nytimes.com", "nytdirect"),
            ("DigitalOcean", "news.digitalocean.com", "news"),
            ("Substack", "substack.com", "writer"),
        ])
    else:
        b, base_dom = _synth_brand(rng, half)
        brand = rng.choice([f"{b} News", f"{b} Daily", f"{b} Weekly", f"{b} Digest", f"{b} Dispatch", b])
        dom = rng.choice(["", "news.", "newsletter.", "daily.", "letters."]) + base_dom
        local = rng.choice(["news", "newsletter", "digest", "editor", "daily", "weekly", "briefing", "crew", "noreply"])

    subj = _pick(rng, _NL_HEADLINES, half).format(brand=brand, first=first, city=city, prod=prod, topic=topic, n=n)
    prev = _pick(rng, _NL_PREVS, half).format(first=first, topic=topic)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.45)
    unsub = _maybe_unsub(rng, dom, 0.85)
    list_id = f"news.{dom}" if rng.random() < 0.35 else ""
    return dict(
        lang="en", name=brand, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=unsub, list_id=list_id, list_post=False, category="newsletters", kind="comp_newsletter",
        target={"newsletters": 1.0},
    )


# =============================================================================
# 11. FINANCE
# =============================================================================
_FIN_SUBJS = [
    "{brand} card was used for a purchase online, by phone, or mail",
    "Your {brand} statement for account Checking ...{last4} is ready",
    "Your {brand} Cashback Mastercard statement is ready.",
    "Your Monthly {brand} Brokerage Statement",
    "You just got paid! Direct deposit of {money}",
    "Deposit complete — {money} added to account {last4}",
    "Your {money} statement credit is on the way!",
    "A hard credit check was just added to your credit report, {first}.",
    "Your credit score changed, {first}. See your new TransUnion score.",
    "Your Equifax credit score went up by {n} points",
    "Thanks for making a {brand} bill payment",
    "Your {brand} wireless bill of {money} is ready",
    "Your {brand} electric bill is due {day}",
    "Good news! Your federal tax return has been accepted by the IRS",
    "Your state tax return was accepted — expected tax refund: {money}",
    "Your 2026 Form 1099-DIV tax document is ready",
    "Your W-2 tax form from {brand} is available",
    "Trade Confirmation: Bought {n}0 shares of VTI in account {last4}",
    "Quarterly dividend of {money} credited to your IRA ending {last4}",
    "AutoPay Scheduled for Card Ending in {last4} ({money})",
    "Declined transaction alert on card ending {last4}",
    "Incoming wire transfer of {money} settled in account {last4}",
    "Your mortgage escrow statement for loan ending {last4}",
    "Auto insurance policy premium of {money} due {day}",
]
_FIN_PREVS = [
    "Your monthly statement for account ending in {last4} is ready to view online. Payment due {day}.",
    "A charge of {money} was authorized on your card ending {last4}. Contact us if you don't recognize it.",
    "Transfer from Checking - {last4} to Individual Cash Account completed for {money}.",
    "Someone checked your TransUnion credit report. Review your score update online.",
    "Your 2026 e-file tax submission was accepted. Estimated tax refund: {money}.",
    "Awesome — you redeemed your rewards for a {money} statement credit on card ending {last4}.",
    "Your scheduled automatic payment of {money} will process on {day}.",
]


def _gen_finance(rng, half):
    first = rng.choice(COMP_FIRST)
    money = _money(rng)
    last4 = _safe_id(f"{rng.randint(1000, 9999)}")
    n = rng.randint(2, 25)
    day = rng.choice(["Monday", "Friday", "Jan 15", "Dec 28"])

    if rng.random() < 0.55:
        brand, dom, local = rng.choice(PUBLIC_BANKS)
    else:
        b, base_dom = _synth_brand(rng, half)
        brand = rng.choice([f"{b} Bank", f"{b} Financial", f"{b} Capital", f"{b} Credit", f"{b} Tax", b])
        dom = rng.choice(["", "alerts.", "ealerts.", "notify.", "bill.", "mail."]) + base_dom
        local = rng.choice(["alerts", "noreply", "no-reply", "billing", "statements", "onlinebanking", "service"])

    subj = _pick(rng, _FIN_SUBJS, half).format(brand=brand, first=first, money=money, last4=last4, n=n, day=day)
    prev = _pick(rng, _FIN_PREVS, half).format(money=money, last4=last4, day=day)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.42)
    unsub = _maybe_unsub(rng, dom, 0.18)
    return dict(
        lang="en", name=brand, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=unsub, list_id="", list_post=False, category="finance", kind="comp_finance",
        target={"finance": 1.0},
    )


# =============================================================================
# 12. TRANSACTIONS
# =============================================================================
_TRANS_SUBJS = [
    "Your {brand} order #{order} has shipped",
    "Your shipment is scheduled for delivery tomorrow {trk}",
    "Expected Delivery on {day} between 11:45am and 3:45pm {trk}",
    "Your Daily Digest for {day} is ready to view — {n} mailpieces arriving soon",
    "Order {order} has been canceled",
    "Your order #{order} from {brand} is confirmed",
    "Delivered: your {prod} from {brand}",
    "Out for delivery today: shipment {trk}",
    "Your parcel #{trk} is ready for pickup at Locker",
    "Refund notification — {brand} Order #{order}",
    "You have a refund from {brand} ({money})",
    "{brand} Payment Succeeded — Receipt #{inv}",
    "Your receipt from {brand} ({money})",
    "Receipt for your {brand} subscription ({money})",
    "Return label ready for Order #{order}",
    "Your {brand} delivery confirmation — {prod}",
    "Invoice #{inv} paid — {brand} ({money})",
    "Your food order from {brand} is on the way",
]
_TRANS_PREVS = [
    "Your package will arrive: {day}. Track package. Order #{order}. Tracking: {trk}.",
    "Amount paid: {money}. Payment method: Visa ending {last4}. Invoice #{inv}.",
    "{brand} sent you a refund of {money}. Allow 3-5 business days to appear on your card.",
    "Your package was delivered and left at the front porch. Order #{order}.",
    "Tracking number {trk}. Carrier scanned your parcel for delivery to {city}, {st} {zip}.",
    "Thanks for your purchase! Subtotal: {money}. Keep this receipt for your records.",
]


def _gen_transactions(rng, half):
    city, st, zc = rng.choice(SYNTH_PLACES)
    prod = _pick(rng, COMP_PRODUCTS, half)
    order = rand_order_id(rng, "any")
    trk = rand_order_id(rng, "tracking")
    inv = rand_order_id(rng, "invoice")
    money = _money(rng)
    last4 = _safe_id(f"{rng.randint(1000, 9999)}")
    n = rng.randint(2, 9)
    day = rng.choice(["Monday", "Tuesday", "Thursday", "Saturday", "Wed, 10/29"])

    r = rng.random()
    if r < 0.30:
        brand, dom, local = rng.choice(PUBLIC_CARRIERS)
    elif r < 0.55:
        brand, dom, local = rng.choice([
            ("Amazon.com", "amazon.com", "auto-confirm"),
            ("Discord", "discord.com", "noreply"),
            ("Apple", "email.apple.com", "no_reply"),
            ("Stripe", "stripe.com", "receipts"),
            ("PayPal", "paypal.com", "service"),
            ("Best Buy", "emailinfo.bestbuy.com", "bestbuyinfo"),
            ("Steam", "steampowered.com", "noreply"),
            ("DoorDash", "doordash.com", "no-reply"),
            ("Uber Receipts", "uber.com", "noreply"),
        ])
    else:
        brand, base_dom = _synth_brand(rng, half)
        dom = rng.choice(["", "orders.", "mail.", "delivery."]) + base_dom
        local = rng.choice(["orders", "receipts", "noreply", "no-reply", "shipping", "billing", "confirmation"])

    subj = _pick(rng, _TRANS_SUBJS, half).format(
        brand=brand, order=order, trk=trk, inv=inv, prod=prod, money=money, day=day, n=n,
    )
    prev = _pick(rng, _TRANS_PREVS, half).format(
        brand=brand, order=order, trk=trk, inv=inv, money=money, last4=last4, day=day, city=city, st=st, zip=zc,
    )
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.40)
    unsub = _maybe_unsub(rng, dom, 0.15)
    return dict(
        lang="en", name=brand, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=unsub, list_id="", list_post=False, category="transactions", kind="comp_trans",
        target={"transactions": 1.0},
    )


# =============================================================================
# 13. TRAVEL
# =============================================================================
_TRAVEL_SUBJS = [
    "Online check-in is open for your flight {flt} to {city}",
    "Boarding pass ready: flight {flt} to {city} (Confirmation #{pnr})",
    "Gate change for your flight {flt} to {city} — now Gate B{n}",
    "Flight delay alert: flight {flt} to {city} departs at 5:40 PM",
    "eTicket Itinerary and Receipt — Flight {flt} to {city} ({pnr})",
    "Your {brand} hotel reservation in {city} is confirmed (#{pnr})",
    "Hotel check-in instructions for your stay in {city}",
    "Your stay folio from {brand} {city} ({n} nights)",
    "Checkout reminder for your stay in {city}",
    "Your {brand} train ticket to {city} — Coach {n}, Seat 14A",
    "Car rental reservation confirmed at {city} Airport (#{pnr})",
    "Your {brand} trip in {city} starts tomorrow — pickup instructions",
    "Schedule change for your flight {flt} to {city} (Booking {pnr})",
    "Ferry booking confirmed to {city} — {n} passengers",
]
_TRAVEL_PREVS = [
    "Confirmation #{pnr}. Flight {flt} departs {day} at 8:15 AM from Terminal 2. Download your boarding pass.",
    "Check-in starts {day} at 3:00 PM at {brand} {city}. Entry code and directions inside.",
    "Booking reference {pnr}. Train departs {day} at 10:30 AM, Coach {n}, Seat 22B.",
    "Rental car pickup at {city} Airport Economy Lot on {day} at 10:00 AM. Confirmation #{pnr}.",
    "Your itinerary for {n} nights in {city} ({money} total airfare and taxes). Confirmation {pnr}.",
]


def _gen_travel(rng, half):
    city, _, _ = rng.choice(SYNTH_PLACES)
    pnr = rand_order_id(rng, "pnr")
    flt = f"{rng.choice(['DL', 'UA', 'AA', 'LH', 'BA', 'AF', 'KL', 'IB', 'NH'])}{rng.randint(100, 2999)}"
    money = _money(rng)
    n = rng.randint(2, 12)
    day = rng.choice(["Monday", "Friday", "tomorrow", "Dec 21"])

    b, base_dom = _synth_brand(rng, half)
    brand = rng.choice([f"{b} Airlines", f"{b} Air", f"{b} Hotels", f"{b} Rail", f"{b} Rentals", f"{b} Travel"])
    dom = rng.choice(["", "reservations.", "t.", "mail."]) + base_dom
    local = rng.choice(["reservations", "checkin", "itinerary", "noreply", "bookings", "etickets", "flightupdates"])

    subj = _pick(rng, _TRAVEL_SUBJS, half).format(brand=brand, city=city, pnr=pnr, flt=flt, n=n)
    prev = _pick(rng, _TRAVEL_PREVS, half).format(brand=brand, city=city, pnr=pnr, flt=flt, n=n, day=day, money=money)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.38)
    unsub = _maybe_unsub(rng, dom, 0.15)
    return dict(
        lang="en", name=brand, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub=unsub, list_id="", list_post=False, category="travel", kind="comp_travel",
        target={"travel": 1.0},
    )


# =============================================================================
# 14. FORUMS
# =============================================================================
_FORUM_SUBJS = [
    "Re: [{group}] {topic}",
    "[{group}] {topic} — proposal",
    "Re: [PATCH v{n}] {group}: fix edge case in {topic}",
    "[{group} Forum] Weekly summary",
    "{group} Digest, Vol 1{n}2, Issue {n}",
    "Re: Draft minutes from {group} working group",
    "[{group}] [Support] Question about {topic}",
    "Re: [{group}] RFC: {topic} (Discussion #{order})",
]
_FORUM_PREVS = [
    "Thanks for the updated patch set, the benchmarks look solid. On Tue, {first} wrote: > Here is v{n}...",
    "Today's Topics: 1. {topic} ({first}) 2. Re: Release schedule. Reply to the list to join.",
    "Popular topics this week: \"{topic}\" ({n}4 replies). You received this because you are subscribed to {group}.",
    "I ran into the same issue last week. Have you tried checking the logs? > On Mon, {first} wrote:",
]
_FORUM_GROUPS = [
    "kernel-dev", "db-hackers", "web-standards", "bike-club", "makers-guild",
    "book-circle", "sysadmin-list", "lang-design", "garden-coop", "radio-club",
]


def _gen_forums(rng, half):
    first = rng.choice(COMP_FIRST)
    last = rng.choice(COMP_LAST)
    group = _pick(rng, _FORUM_GROUPS, half)
    topic = _pick(rng, COMP_TOPICS, half)
    n = rng.randint(2, 9)
    order = rng.randint(100, 9999)
    _, base_dom = _synth_brand(rng, half)
    host = rng.choice(["googlegroups.com", "groups.io", f"lists.{base_dom}", f"discourse.{base_dom}"])
    subj = _pick(rng, _FORUM_SUBJS, half).format(group=group, topic=topic, n=n, order=order)
    prev = _pick(rng, _FORUM_PREVS, half).format(group=group, topic=topic, first=first, n=n)
    prev = _maybe_empty_preview(rng, prev, empty_prob=0.35)
    list_id = f"{group}.{host}"
    unsub = f"<mailto:{group}+unsubscribe@{host}>" if rng.random() < 0.85 else ""
    if rng.random() < 0.45:
        name = f"{first} via {group}"
        addr = f"{group}@{host}"
    else:
        name = f"{first} {last}"
        addr = f"{first.lower()}.{last.lower()}@{rng.choice(PERSONAL_FREEMAIL)}"
    return dict(
        lang="en", name=name, address=addr, subject=subj, preview=prev,
        unsub=unsub, list_id=list_id, list_post=rng.random() < 0.85, category="forums", kind="comp_forums",
        target={"forums": 1.0},
    )


# =============================================================================
# 15. PRIMARY — hard anti-false-positive human mail covering ALL 14 confusers!
# =============================================================================
_PRIM_CASUAL = [
    ("Hi Testing!!!", "Meow!!"),
    ("(No subject)", ""),
    ("Hey!", "Are you around later today?"),
    ("Quick check", "Just making sure you got my last message."),
    ("Thanks!", ""),
    ("Call me when free", "Nothing urgent, just wanted to catch up."),
    ("Check this out", "Thought you might find this interesting!"),
    ("Checking in", "Hey, how has your week been going?"),
    ("Dinner this weekend?", "Let me know if Friday or Saturday works better."),
    ("See attached", "Here's the file we talked about earlier."),
    ("Running 5 min late", "Almost there, see you in a sec!"),
    ("Question for you", "Do you have a minute to chat tomorrow morning?"),
    ("Happy birthday!", "Hope you have an awesome day today!"),
    ("Photos from the trip", "Uploaded everything to the shared folder."),
]
_PRIM_TRIGGERS = [
    ("Re: Safari bug on our site", "Hey {first}, I reproduced the CSS issue in Safari 18 on macOS. Pushing a fix now."),
    ("Training session next Tuesday", "Hi {first}, are you joining the onboarding training session at 2 PM?"),
    ("Check out this new restaurant in {city}", "We tried it last night and the tacos were amazing, we should go!"),
    ("Check in before Friday's demo", "Can we do a quick 10-minute check-in Thursday afternoon?"),
    ("Fwd: Thank you for booking your appointment", "Forwarding this so you have the clinic address and time on your calendar."),
    ("Fwd: Order confirmation #{order}", "Here's the confirmation for the {prod} we ordered for the office."),
    ("Re: Return request for Order #{order}", "Hi {first}, I checked with our team and approved the return for your {prod}. Sorry for the trouble!"),
    ("Re: Delivery question for {city}, {st} {zip}", "Hey, just confirming the shipping address is 412 Oak St, {city}, {st} {zip}, right?"),
    ("Splitting the {money} utility bill", "Hey! Electric and internet came to {money} total this month."),
    ("Did the bank transfer land?", "I sent {money} over this morning for the tickets, let me know when you see it."),
    ("Big {pct}% off sale on {prod}!", "Saw this deal on {prod} and immediately thought of you — might grab one myself."),
    ("Do you have a promo code?", "About to renew my subscription and wondered if you still had a referral code."),
    ("Tax return questions", "Hi {first}, quick question before I send my W-2 and 1099 forms to the CPA."),
    ("Loved the latest newsletter on {topic}", "Did you read that piece about {topic}? We should discuss it at lunch."),
    ("Flight lands at 6:30 PM", "Just booked my flight into {city} for {day}. Can I crash on your couch?"),
    ("Hotel + train plans", "Found a hotel near the train station for {money}/night. Want me to book both rooms?"),
    ("Re: Your {prod} Limited Edition", "Hey, I still have an extra copy of the Special Edition if you want to borrow it!"),
    ("Account verification help?", "Hey {first}, did you get the login email when setting up the staging server?"),
    ("Re: Wire instructions for closing", "Please call my office directly to confirm the wire details before transferring funds."),
    # Hard Primary overlapping with the 6 new categories (Security, Events, Developer, Jobs, Health, Support):
    ("Follow-up on your visit", "Hi {first}, your blood work came back completely normal. No changes needed — see you in six months."),
    ("Did you pick up my prescription?", "Hey, could you grab my refill from the pharmacy on your way home?"),
    ("Interview availability for {role}", "Hi {first}, the team really enjoyed speaking with you. Are you free {day} afternoon for the final round?"),
    ("Are you still hiring for {role}?", "A friend of mine is looking for a new role — mind if I send over their resume?"),
    ("Can we move tomorrow's Zoom meeting?", "Something came up at 2 PM, could we push our call to 3:30 instead?"),
    ("Extra concert tickets for {day}?", "Paid {money} each for two seats, can't make it anymore — want them?"),
    ("Re: Bug in pull request #{devid}", "Hey {first}, I left two comments on the PR and fixed the flaky CI test locally."),
    ("Password manager setup", "Hey mom, I wrote down how to turn on 2FA and set up a passkey when we talk Sunday."),
    ("Re: Support ticket #{tkt}", "Hey {first}, Jamie here! I manually reset your quota on our side — try refreshing now!"),
    ("Re: Doctor appointment on {day}", "Just confirming I can give you a ride to the clinic after lunch."),
    # People talking about sign-ins, passwords and accounts: Security's words, a person's mail.
    ("Can't log in to the shared account", "Hey {first}, it keeps saying my password is wrong. Did you change it?"),
    ("New login code?", "The app sent the verification code to your phone, can you text it to me?"),
    ("Re: Password for the wifi", "It's on the fridge, but I changed it last week, I'll send you the new one."),
    ("Did you reset the router?", "Nothing connects since this morning. Did you change the admin password?"),
    ("2FA on the family account", "I turned on two-factor for the streaming account, so the codes go to my phone now."),
    ("Re: Locked out again", "Sorry {first}, I tried the recovery email but it went to my old address."),
    ("Your account on the staging server", "I created your user, the temporary password is in the team vault. Change it when you log in."),
    ("Quick security question", "Did you get a weird sign-in alert from the bank too? Wondering if it's a scam."),
    ("Re: Verify your email?", "Ha, no, that one's phishing. Don't click it, I got the same thing yesterday."),
    ("Passkeys for grandma", "Set up a passkey on her iPad so she doesn't need to remember passwords anymore."),
    ("Login for the school portal", "Hi {first}, the username is the kid's student number and I reset the password to the usual one."),
    ("Re: Someone logged into my account", "That was me on the laptop in the office, sorry for the scare!"),
    # People talking about health, jobs, code and support.
    ("Lab results", "Got my blood test back, everything looks fine. Thanks for asking!"),
    ("Pharmacy run", "I'm stopping by the pharmacy at 5, need anything?"),
    ("Re: Physio appointment", "Moved it to {day}, can you still drive me?"),
    ("Dentist on {day}", "Booked us both for cleanings at 9:30, back to back."),
    ("Referral for {role}", "Hi {first}, I put your name forward for the {role} opening. Expect a call from their recruiter."),
    ("Re: Job offer", "Congrats!! When do you start? We should celebrate {day}."),
    ("Your resume", "Read it over, looks great. Maybe cut the second page and lead with the {topic} project."),
    ("Re: Interview tomorrow", "You'll do great. Ask them about the team and the on-call rotation."),
    ("Re: CI is red again", "I think it's the flaky integration test, I'll rerun the build after lunch."),
    ("Can you review my PR?", "It's small, just the {topic} cleanup. No rush, before {day} is fine."),
    ("The server went down", "Restarted it, looks like the disk filled up with logs again."),
    ("Re: Deploy tonight?", "Let's wait until {day}, I want one more look at the migration."),
    ("Re: My laptop is broken", "Bring it by {day}, I'll take a look. Probably the battery."),
    ("Help with the printer", "Hi {first}, it says paper jam but there's nothing in there. Any idea?"),
    ("Re: Can you call support for me?", "I'm on hold with them now, they said ticket {tkt}. Will update you."),
    ("Refund came through", "Finally got my money back for the broken {prod}, took three emails."),
]


def _gen_primary(rng, half):
    first = rng.choice(COMP_FIRST)
    last = rng.choice(COMP_LAST)
    other = rng.choice(COMP_FIRST)
    role = _pick(rng, COMP_ROLES, half)
    city, st, zc = rng.choice(SYNTH_PLACES)
    prod = _pick(rng, COMP_PRODUCTS, half)
    topic = _pick(rng, COMP_TOPICS, half)
    order = rand_order_id(rng, "any")
    devid = rand_order_id(rng, "dev")
    tkt = rand_order_id(rng, "ticket")
    money = _money(rng)
    pct = rng.choice([15, 20, 30, 40, 50])
    day = rng.choice(["Monday", "Thursday", "Friday", "Sunday"])

    if rng.random() < 0.30:
        subj, prev = _pick(rng, _PRIM_CASUAL, half)
    else:
        subj, prev = _pick(rng, _PRIM_TRIGGERS, half)
        subj = subj.format(
            first=other, role=role, city=city, st=st, zip=zc, order=order,
            devid=devid, tkt=tkt, prod=prod, money=money, pct=pct, topic=topic, day=day,
        )
        prev = prev.format(
            first=other, role=role, city=city, st=st, zip=zc, order=order,
            devid=devid, tkt=tkt, prod=prod, money=money, pct=pct, topic=topic, day=day,
        )

    prev = _maybe_empty_preview(rng, prev, empty_prob=0.38)

    r_snd = rng.random()
    if r_snd < 0.45:
        dom = rng.choice(PERSONAL_FREEMAIL)
        local = rng.choice([f"{first.lower()}.{last.lower()}", f"{first.lower()}{rng.randint(1, 99)}", first.lower()])
        name = rng.choice([f"{first} {last}", first, ""])
    elif r_snd < 0.72:
        handle = f"{first.lower()}{rng.choice(['', last.lower()[:3], 'dev', 'mail'])}"
        dom = f"{handle}.{rng.choice(['live', 'dev', 'me', 'io', 'net', 'com', 'org'])}"
        local = rng.choice([first.lower(), "hi", "me", "mail", handle])
        name = rng.choice([first, handle.capitalize(), f"{first} {last}"])
    else:
        b, base_dom = _synth_brand(rng, half)
        dom = base_dom
        local = rng.choice([f"{first.lower()}.{last.lower()}", first.lower(), "hello", "support", "contact"])
        name = rng.choice([f"{first} {last}", f"{first} at {b}", f"{first} from {b}", f"Support — {first}"])

    return dict(
        lang="en", name=name, address=f"{local}@{dom}", subject=subj, preview=prev,
        unsub="", list_id="", list_post=False, category="primary", kind="comp_primary",
        target={"primary": 1.0},
    )


GENERATORS = {
    "primary": _gen_primary,
    "transactions": _gen_transactions,
    "travel": _gen_travel,
    "finance": _gen_finance,
    "security": _gen_security,
    "events": _gen_events,
    "developer": _gen_developer,
    "jobs": _gen_jobs,
    "health": _gen_health,
    "support": _gen_support,
    "updates": _gen_updates,
    "newsletters": _gen_newsletter,
    "promotions": _gen_promo,
    "social": _gen_social,
    "forums": _gen_forums,
}


def sample(rng, category, half=None):
    return GENERATORS[category](rng, half)
