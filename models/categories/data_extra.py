"""Expanded realistic templates, senders, and domain-disambiguation pools for
Sift Categories v2.

Adds the high-frequency real-world email kinds missing from v1 across all 8
non-Primary categories, plus additional wordings in English and major global
languages. Every template list has an even count >= 2 (typically 4-10 in
English) so even/odd splitting (`half=0` vs `half=1`) yields strictly disjoint
held-out wordings.
"""

# New kinds added to `data.KINDS` (all use the existing placeholder set).
EXTRA_KINDS = {
    "transactions": ["parcel_pickup", "food_ride", "digital_receipt", "order_change"],
    "travel": ["train_car", "hotel_stay", "flight_ops"],
    "finance": ["brokerage", "payroll_tax", "utility_ins", "fraud_card"],
    "security": ["security_cross"],
    "events": ["cal_events"],
    "developer": ["devtools"],
    "jobs": ["jobs_extra"],
    "health": ["health_extra"],
    "support": ["support_extra"],
    "updates": ["app_updates"],
    "newsletters": ["editorial", "digest_read"],
    "promotions": ["subtle_promo", "cart_upsell", "brand_promo"],
    "social": ["social_rich"],
    "forums": ["forums_rich"],
}

# Soft targets for genuinely borderline new kinds (same philosophy as data.SOFT).
EXTRA_SOFT = {
    "food_ride": {"transactions": 0.9, "travel": 0.1},
    "hotel_stay": {"travel": 0.9, "transactions": 0.1},
    "flight_ops": {"travel": 0.92, "transactions": 0.08},
    "utility_ins": {"finance": 0.85, "updates": 0.15},
    "digest_read": {"newsletters": 0.85, "updates": 0.15},
}

# Richer real & realistic sender pools by domain/category.
CARRIERS = [
    ("UPS", "ups.com", "pkginfo"),
    ("FedEx", "fedex.com", "trackingupdates"),
    ("DHL Express", "dhl.com", "noreply"),
    ("DHL Paket", "dhl.de", "noreply"),
    ("USPS", "usps.com", "auto-reply"),
    ("Royal Mail", "royalmail.com", "noreply"),
    ("DPD", "dpd.co.uk", "notifications"),
    ("InPost", "inpost.co.uk", "noreply"),
    ("InPost", "inpost.pl", "powiadomienia"),
    ("PostNL", "postnl.nl", "noreply"),
    ("Posti", "posti.fi", "noreply"),
    ("Colissimo", "laposte.fr", "ne-pas-repondre"),
    ("Chronopost", "chronopost.fr", "noreply"),
    ("Yamato", "kuronekoyamato.co.jp", "mail"),
    ("Nova Poshta", "novaposhta.ua", "noreply"),
    ("Canada Post", "canadapost.ca", "noreply"),
]

FOOD_AND_DIGITAL = [
    ("DoorDash", "doordash.com", "no-reply"),
    ("Uber Eats", "uber.com", "noreply"),
    ("Uber Receipts", "uber.com", "noreply"),
    ("Lyft", "lyftmail.com", "no-reply"),
    ("Deliveroo", "deliveroo.co.uk", "noreply"),
    ("Grubhub", "grubhub.com", "orders"),
    ("Instacart", "instacart.com", "orders"),
    ("Wolt", "wolt.com", "info"),
    ("Stripe", "stripe.com", "receipts"),
    ("Square", "messaging.squareup.com", "receipts"),
    ("Apple", "email.apple.com", "no_reply"),
    ("Google Play", "google.com", "googleplay-noreply"),
    ("Steam", "steampowered.com", "noreply"),
    ("Anthropic", "mail.anthropic.com", "invoice+statements"),
    ("OpenAI", "tm.openai.com", "noreply"),
    ("Paddle", "paddle.com", "help"),
    ("Gumroad", "customers.gumroad.com", "receipts"),
    ("Best Buy", "emailinfo.bestbuy.com", "bestbuyinfo"),
    ("Target", "em.target.com", "orders"),
    ("Amazon.com", "amazon.com", "auto-confirm"),
    ("Amazon.es", "amazon.es", "confirmacion-envio"),
    ("Amazon.co.jp", "amazon.co.jp", "ship-confirm"),
    ("Amazon.de", "amazon.de", "versandbestaetigung"),
    ("Bol.com", "bol.com", "bestelling"),
    ("Mercado Livre", "mercadolivre.com.br", "nao-responder"),
    ("Ozon", "ozon.ru", "noreply"),
    ("Trendyol", "trendyol.com", "siparis"),
    ("Flipkart", "flipkart.com", "noreply"),
    ("Lazada", "lazada.vn", "orders"),
    ("Alza.cz", "alza.cz", "objednavky"),
    ("Coupang", "coupang.com", "noreply"),
    ("JD.com", "jd.com", "order"),
    ("KSP", "ksp.co.il", "orders"),
]

TRAVEL_SENDERS = [
    ("Delta Air Lines", "t.delta.com", "deltaairlines"),
    ("United Airlines", "united.com", "receipts"),
    ("American Airlines", "info.email.aa.com", "no-reply"),
    ("Lufthansa", "lufthansa.com", "noreply"),
    ("British Airways", "ba.com", "confirmation"),
    ("Air France", "airfrance.fr", "confirmation"),
    ("KLM", "klm.com", "noreply"),
    ("Iberia", "iberia.com", "checkin"),
    ("ANA", "ana.co.jp", "noreply"),
    ("Emirates", "emirates.com", "checkin"),
    ("SAS", "sas.no", "checkin"),
    ("Aegean Airlines", "aegeanair.com", "checkin"),
    ("Ryanair", "ryanair.com", "itinerary"),
    ("easyJet", "easyjet.com", "donotreply"),
    ("Airbnb", "airbnb.com", "automated"),
    ("Airbnb", "airbnb.com", "express"),
    ("Booking.com", "booking.com", "noreply"),
    ("Expedia", "expediamail.com", "travel"),
    ("Hilton Honors", "hilton.com", "confirmations"),
    ("Marriott Bonvoy", "marriott.com", "reservations"),
    ("Hyatt", "hyatt.com", "reservations"),
    ("Eurostar", "eurostar.com", "noreply"),
    ("Amtrak", "amtrak.com", "etickets"),
    ("Deutsche Bahn", "bahn.de", "buchungsbestaetigung"),
    ("SNCF Connect", "sncf-connect.com", "confirmation"),
    ("Trenitalia", "trenitalia.it", "biglietti"),
    ("Renfe", "renfe.es", "billetes"),
    ("Hertz", "hertz.com", "reservations"),
    ("Enterprise", "enterprise.com", "reservations"),
    ("Sixt", "sixt.com", "reservation"),
    ("Avis", "avis.com", "reservations"),
]

FINANCE_SENDERS = [
    ("Chase", "chase.com", "no.reply.alerts"),
    ("American Express", "welcome.americanexpress.com", "americanexpress"),
    ("Capital One", "notification.capitalone.com", "capitalone"),
    ("Citi", "info6.citi.com", "citicards"),
    ("Bank of America", "ealerts.bankofamerica.com", "onlinebanking"),
    ("Wells Fargo", "notify.wellsfargo.com", "alerts"),
    ("Fidelity Investments", "mail.fidelity.com", "fidelity.investments"),
    ("Vanguard", "eonline.e-vanguard.com", "vanguard"),
    ("Charles Schwab", "schwab.com", "alerts"),
    ("Robinhood", "robinhood.com", "noreply"),
    ("Interactive Brokers", "interactivebrokers.com", "donotreply"),
    ("Coinbase", "coinbase.com", "no-reply"),
    ("Venmo", "venmo.com", "venmo"),
    ("PayPal", "paypal.com", "service"),
    ("Wise", "wise.com", "noreply"),
    ("Revolut", "revolut.com", "no-reply"),
    ("Gusto", "gusto.com", "no-reply"),
    ("ADP", "adp.com", "noreply"),
    ("Credit Karma", "mail.creditkarma.com", "notifications"),
    ("PG&E", "bill.pge.com", "donotreply"),
    ("Con Edison", "coned.com", "billing"),
    ("Verizon", "ecrmemail.verizon.com", "verizonbilling"),
    ("AT&T", "email.att-mail.com", "billing"),
    ("T-Mobile", "t-mobile.com", "donotreply"),
    ("State Farm", "statefarm.com", "billing"),
    ("GEICO", "geico.com", "service"),
    ("ING", "ing.de", "info"),
    ("BBVA", "ealerts.bbva.es", "alertas"),
    ("Santander", "santander.es", "notificaciones"),
    ("Boursorama Banque", "boursorama.fr", "alertes"),
    ("Nubank", "nubank.com.br", "todomundo"),
    ("mBank", "mbank.pl", "powiadomienia"),
    ("SEB", "seb.se", "noreply"),
    ("Garanti BBVA", "garantibbva.com.tr", "bilgi"),
    ("OTP Bank", "otpbank.hu", "info"),
    ("BCA", "bca.co.id", "alerts"),
    ("Rakuten Card", "mail.rakuten-card.co.jp", "info"),
    ("Toss Bank", "tossbank.com", "no-reply"),
    ("Al Rajhi Bank", "alrajhibank.com.sa", "alerts"),
    ("T-Bank", "tbank.ru", "alerts"),
    ("E.SUN Bank", "esunbank.com.tw", "service"),
]

DEV_SENDERS = [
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
    ("Render", "render.com", "no-reply"),
    ("Heroku", "heroku.com", "notifications"),
    ("Docker Hub", "docker.com", "no-reply"),
    ("Fly.io", "fly.io", "alerts"),
    ("Grafana Cloud", "grafana.com", "alerts"),
    ("LaunchDarkly", "launchdarkly.com", "noreply"),
    ("PostHog", "posthog.com", "notifications"),
]

EVENT_SENDERS = [
    ("Google Calendar", "google.com", "calendar-notification"),
    ("Zoom", "zoom.us", "no-reply"),
    ("Calendly", "calendly.com", "notifications"),
    ("Eventbrite", "eventbrite.com", "noreply"),
    ("Luma", "lu.ma", "calendar-invite"),
    ("Ticketmaster", "ticketmaster.com", "customer_support"),
    ("StubHub", "stubhub.com", "orders"),
    ("Partiful", "partiful.com", "invites"),
    ("Resy", "resy.com", "reservations"),
    ("OpenTable", "opentable.com", "reservations"),
    ("Cal.com", "cal.com", "notifications"),
    ("Webex", "webex.com", "messenger"),
    ("Fandango", "fandango.com", "tickets"),
]

JOB_SENDERS = [
    ("Indeed", "indeed.com", "alert"),
    ("Greenhouse", "greenhouse.io", "no-reply"),
    ("Lever", "hire.lever.co", "no-reply"),
    ("Ashby", "ashbyhq.com", "no-reply"),
    ("Workday Recruiting", "myworkday.com", "recruiting"),
    ("Glassdoor", "glassdoor.com", "noreply"),
    ("ZipRecruiter", "ziprecruiter.com", "alerts"),
    ("Wellfound", "wellfound.com", "notifications"),
    ("Handshake", "joinhandshake.com", "notifications"),
    ("LinkedIn Jobs", "linkedin.com", "jobalerts-noreply"),
    ("SmartRecruiters", "smartrecruiters.com", "notifications"),
    ("iCIMS", "icims.com", "autoreply"),
]

HEALTH_SENDERS = [
    ("MyChart", "mychart.pacifichealth.org", "donotreply"),
    ("Quest Diagnostics", "questdiagnostics.com", "noreply"),
    ("LabCorp", "labcorp.com", "notifications"),
    ("CVS Pharmacy", "cvs.com", "pharmacy"),
    ("Walgreens Pharmacy", "walgreens.com", "rx"),
    ("One Medical", "onemedical.com", "care"),
    ("Teladoc", "teladoc.com", "noreply"),
    ("Kaiser Permanente", "kp.org", "donotreply"),
    ("Mayo Clinic Portal", "mayoclinic.org", "patientportal"),
    ("Sutter Health", "sutterhealth.org", "myhealthonline"),
    ("Aetna Member Portal", "aetna.com", "notifications"),
]

SUPPORT_SENDERS = [
    ("Zendesk Support", "acme.zendesk.com", "support"),
    ("Intercom Support", "intercom-mail.com", "support"),
    ("Help Scout", "helpscout.net", "support"),
    ("ServiceNow", "service-now.com", "servicedesk"),
    ("Front Support", "frontapp.com", "help"),
    ("Gorgias Support", "gorgias.com", "support"),
    ("Atlassian Support", "support.atlassian.com", "support"),
    ("Customer Support", "helpdesk.northwind.io", "tickets"),
]

WORK_APP_SENDERS = [
    ("Figma", "figma.com", "comments-noreply"),
    ("Google Docs", "docs.google.com", "comments-noreply"),
    ("Google Drive", "google.com", "drive-shares-dm-noreply"),
    ("Confluence", "atlassian.net", "confluence"),
    ("Notion", "mail.notion.so", "notify"),
    ("Slack", "slack.com", "feedback"),
    ("Asana", "asana.com", "no-reply"),
    ("Trello", "trello.com", "do-not-reply"),
    ("Dropbox", "dropbox.com", "no-reply"),
    ("Spotify", "spotify.com", "no-reply"),
    ("Netflix", "account.netflix.com", "info"),
    ("Adobe", "adobe.com", "notifications"),
    ("Apple", "email.apple.com", "noreply"),
    ("Poste Italiane", "poste.it", "noreply"),
]

NEWSLETTER_SENDERS = [
    ("Morning Brew", "morningbrew.com", "crew", "daily.morningbrew.com"),
    ("TLDR", "tldrnewsletter.com", "dan", "tech.tldrnewsletter.com"),
    ("Ben Thompson", "stratechery.com", "email", "stratechery.com"),
    ("Matt Levine", "mail.bloombergview.com", "noreply", "moneystuff.bloomberg.com"),
    ("Dense Discovery", "densediscovery.com", "kai", "dd.densediscovery.com"),
    ("The New York Times", "nytimes.com", "nytdirect", "morning.nytimes.com"),
    ("The Economist", "economist.com", "newsletters", "espresso.economist.com"),
    ("Hacker Newsletter", "hackernewsletter.com", "kale", "hn.hackernewsletter.com"),
    ("Pointer", "pointer.io", "editor", "weekly.pointer.io"),
    ("Quora Digest", "quora.com", "english-digest-noreply", "digest.quora.com"),
    ("Medium Daily Digest", "medium.com", "noreply", "digest.medium.com"),
    ("Linear Changelog", "linear.app", "changelog", "changelog.linear.app"),
    ("Bytes", "bytes.dev", "tyler", "weekly.bytes.dev"),
    ("El País", "news.elpais.com", "boletin", "manana.elpais.com"),
    ("Le Monde", "newsletters.lemonde.fr", "newsletter", "matinale.lemonde.fr"),
    ("Der Spiegel", "newsletter.spiegel.de", "redaktion", "lage.spiegel.de"),
    ("Paul Graham", "ycombinator.com", "pg", "essays.paulgraham.com"),
]

# Brands used specifically for cross-category promotions (banks, airlines, hotels, social, SaaS, retail).
CROSS_PROMO_SENDERS = [
    ("Delta Air Lines", "e.delta.com", "deltaairlines"),
    ("United Airlines", "e.united.com", "deals"),
    ("Air France", "e.airfrance.fr", "offres"),
    ("Lufthansa", "e.lufthansa.com", "news"),
    ("Airbnb", "airbnb.com", "discover"),
    ("Booking.com", "e.booking.com", "deals"),
    ("Expedia", "e.expediamail.com", "offers"),
    ("Hilton", "e.hilton.com", "offers"),
    ("Chase", "e.chase.com", "offers"),
    ("American Express", "email.americanexpress.com", "amexoffers"),
    ("Capital One", "e.capitalone.com", "offers"),
    ("PayPal", "e.paypal.com", "offers"),
    ("LinkedIn Premium", "e.linkedin.com", "offers"),
    ("Spotify", "e.spotify.com", "no-reply"),
    ("Dropbox", "em.dropbox.com", "offers"),
    ("Notion", "mail.notion.so", "team"),
    ("REI", "notices.rei.com", "rei"),
    ("Everlane", "e.everlane.com", "hello"),
    ("Uniqlo", "email.uniqlo.com", "news"),
    ("Allbirds", "e.allbirds.com", "hi"),
    ("Nike", "official.nike.com", "nike"),
    ("Target", "em.target.com", "weeklyad"),
    ("Patagonia", "e.patagonia.com", "news"),
    ("Coolblue", "e.coolblue.nl", "nieuwsbrief"),
    ("Zalando", "service-mail.zalando.de", "news"),
    ("El Corte Inglés", "e.elcorteingles.es", "ofertas"),
    ("Musinsa", "e.musinsa.com", "news"),
    ("Uniqlo JP", "e.uniqlo.co.jp", "news"),
    ("Noon", "e.noon.com", "offers"),
    ("Shopee", "mail.shopee.co.th", "promo"),
    ("Taobao", "mail.taobao.com", "promo"),
    ("Yandex Market", "mail.market.yandex.ru", "promo"),
]

# Platforms used for cross-category security/account alerts (Updates) and paid receipts (Transactions).
CROSS_PLATFORM_SECURITY = [
    ("Instagram", "mail.instagram.com", "security"),
    ("LinkedIn", "linkedin.com", "security-noreply"),
    ("Facebook", "facebookmail.com", "security"),
    ("X", "x.com", "verify"),
    ("Discord", "discord.com", "noreply"),
    ("Reddit", "redditmail.com", "noreply"),
    ("YouTube", "youtube.com", "noreply"),
    ("Delta Air Lines", "delta.com", "noreply"),
    ("Airbnb", "airbnb.com", "automated"),
    ("Booking.com", "booking.com", "noreply"),
    ("Chase", "chase.com", "no.reply.alerts"),
    ("PayPal", "paypal.com", "service"),
    ("Substack", "substack.com", "no-reply"),
    ("Medium", "medium.com", "noreply"),
    ("Amazon", "amazon.com", "account-update"),
    ("Apple", "email.apple.com", "noreply"),
    ("Google", "accounts.google.com", "no-reply"),
    ("GitHub", "github.com", "noreply"),
    ("Notion", "mail.notion.so", "notify"),
    ("Dropbox", "dropbox.com", "no-reply"),
    ("Twitter", "twitter.com", "info"),
    ("USPS", "usps.com", "auto-reply"),
    ("FedEx", "fedex.com", "noreply"),
    ("UPS", "ups.com", "noreply"),
    ("DHL", "dhl.com", "noreply"),
    ("Wells Fargo", "notify.wellsfargo.com", "alerts"),
]

CROSS_PLATFORM_RECEIPTS = [
    ("Discord", "discord.com", "noreply"),
    ("LinkedIn", "linkedin.com", "billing"),
    ("Substack", "substack.com", "no-reply"),
    ("YouTube", "youtube.com", "noreply"),
    ("X", "x.com", "billing"),
    ("Patreon", "patreon.com", "no-reply"),
    ("Medium", "medium.com", "billing"),
    ("Spotify", "spotify.com", "no-reply"),
    ("Apple", "email.apple.com", "no_reply"),
    ("Stripe", "stripe.com", "receipts"),
]

SOCIAL_RICH_SENDERS = [
    ("Instagram", "mail.instagram.com", "no-reply"),
    ("LinkedIn", "linkedin.com", "invitations"),
    ("LinkedIn", "linkedin.com", "messages-noreply"),
    ("LinkedIn", "linkedin.com", "notifications-noreply"),
    ("Reddit", "redditmail.com", "noreply"),
    ("YouTube", "youtube.com", "noreply"),
    ("Discord", "discord.com", "noreply"),
    ("X", "x.com", "notify"),
    ("Twitter", "twitter.com", "notify"),
    ("Strava", "strava.com", "no-reply"),
    ("Facebook", "facebookmail.com", "notification"),
    ("Bluesky", "bsky.app", "noreply"),
    ("Goodreads", "goodreads.com", "no-reply"),
    ("Twitch", "twitch.tv", "no-reply"),
    ("Nextdoor", "rs.email.nextdoor.com", "reply"),
    ("Duolingo", "duolingo.com", "hello"),
    ("Pinterest", "pinterest.com", "recommendations"),
    ("TikTok", "tiktok.com", "noreply"),
    ("Meetup", "meetup.com", "info"),
    ("Letterboxd", "letterboxd.com", "noreply"),
    ("Mastodon", "mastodon.social", "notifications"),
]

# Templates for all new kinds (English + key global languages; fallback to English-free or per-lang).
# Format: "subject || preview"
EXTRA_TEMPLATES = {
    # =========================================================================
    # TRANSACTIONS — parcel pickup, food/rideshare, digital receipts, order changes
    # =========================================================================
    "parcel_pickup": {
        "en": [
            "Your parcel is ready for collection at Locker #{order} || Pick up your package within 72 hours using the collection code or QR code in the {brand} app.",
            "Customs clearance required for shipment {order} || Your {brand} parcel requires import duty payment of {price} before delivery can proceed.",
            "{brand} Update: Package Scheduled for Delivery Tomorrow || Your package from {brand} is scheduled to arrive {day} between 1:00 PM and 5:00 PM. Tracking #: {order}.",
            "{brand} Shipment {order}: Delivered || Your package was delivered at 2:30 PM and left at the front porch. Signed for by: Signature not required.",
            "Ready for pickup at parcel shop || Your parcel #{order} has arrived at the nearby pickup point. Bring a photo ID to collect it by {day}.",
            "Delivery attempted — reschedule your delivery || Our courier missed you today for parcel {order}. Choose a new delivery window or locker pickup online.",
            "Out for delivery: your {brand} parcel || Your driver will deliver shipment {order} today between 11:00 AM and 1:00 PM.",
            "Shipping label created for order #{order} || {brand} has prepared your {item} for dispatch. Tracking information will update once scanned by the carrier.",
        ],
        "de": [
            "Ihr DHL Paket ist in Zustellung || Gute Nachrichten: Ihre Sendung {order} wird heute zwischen 11:00 und 14:00 Uhr zugestellt.",
            "Ihr Paket liegt in der Packstation bereit || Holen Sie Ihre Sendung {order} innerhalb von 7 Tagen mit dem Abholcode ab.",
            "Zollabfertigung für Sendung {order} erforderlich || Für Ihr Paket fallen Einfuhrabgaben von {price} an. Jetzt online bezahlen.",
            "Zustellversuch für Ihr Paket || Leider haben wir Sie heute nicht angetroffen. Wählen Sie einen neuen Liefertermin für Sendung {order}.",
        ],
        "fr": [
            "Votre colis est disponible en point relais || Retirez votre colis n°{order} sous 7 jours avec une pièce d'identité.",
            "Livraison prévue aujourd'hui || Votre colis {brand} (n°{order}) sera livré par notre livreur entre 10h et 13h.",
            "Frais de douane à régler pour le colis {order} || Un montant de {price} est requis avant la livraison de votre commande.",
            "Avis de passage pour votre colis || Nous n'avons pas pu livrer votre colis {order}. Reprogrammez la livraison en ligne.",
        ],
        "es": [
            "Tu paquete está listo para recoger || Recoge tu envío #{order} en el punto de recogida antes del {day}.",
            "Tu pedido de {brand} está en reparto || El mensajero entregará tu paquete #{order} hoy entre las 10:00 y las 14:00.",
            "Despacho de aduanas para tu envío {order} || Se requiere el pago de {price} en aranceles antes de la entrega.",
            "Intento de entrega fallido || No pudimos entregar tu paquete #{order}. Reprograma la entrega desde tu cuenta.",
        ],
        "pl": [
            "Twoja paczka czeka w Paczkomacie || Odbierz przesyłkę {order} w ciągu 48 godzin za pomocą aplikacji lub kodu odbioru.",
            "Kurier doręczy Twoją przesyłkę dzisiaj || Paczka {order} z {brand} jest w drodze do Ciebie. Przewidywana dostawa do 16:00.",
            "Przesyłka {order} gotowa do odbioru w punkcie || Możesz odebrać swoją paczkę do {day}. Zabierz kod odbioru.",
            "Nadano przesyłkę nr {order} || Sklep {brand} przekazał Twoją paczkę przewoźnikowi. Śledź status dostawy.",
        ],
        "nl": [
            "Je pakket wordt vandaag bezorgd || Bestelling #{order} is onderweg met de bezorger. Verwachte bezorgtijd tussen 14:00 en 16:30.",
            "Je pakket ligt klaar bij het afhaalpunt || Haal pakket #{order} binnen 7 dagen op met je legitimatie.",
        ],
        "it": [
            "Il tuo pacco è pronto per il ritiro || Ritira il pacco n. {order} presso il punto di ritiro entro 7 giorni.",
            "In consegna oggi: ordine n. {order} || Il corriere consegnerà il tuo pacco {brand} oggi tra le 10:00 e le 14:00.",
        ],
        "pt": [
            "Seu pedido saiu para entrega || O entregador está a caminho com seu {item}. Pedido #{order}.",
            "Seu pacote está pronto para retirada || Retire a encomenda #{order} no ponto de coleta até {day}.",
        ],
        "fi": [
            "Pakettisi on noudettavissa automaatista || Tilauksesi #{order} on saapunut pakettiautomaattiin. Nouda 7 päivän kuluessa lokerokoodilla.",
            "Lähetyksesi {order} on matkalla || Pakettisi arvioitu toimituspäivä on {day}. Seuraa lähetystä verkossa.",
        ],
        "uk": [
            "Посилка №{order} прибула у відділення || Ваше замовлення готове до отримання у відділенні. Зберігання 7 днів.",
            "Вашу посилку №{order} відправлено || Відправлення від {brand} вже в дорозі. Очікувана доставка {day}.",
        ],
        "ru": [
            "Заказ №{order} доставлен в пункт выдачи || Вы можете забрать заказ в течение 7 дней. Покажите штрихкод в приложении.",
            "Курьер доставит заказ №{order} сегодня || Ваша посылка от {brand} передана курьеру. Ожидайте доставку с 12:00 до 16:00.",
        ],
        "ja": [
            "{brand}でのご注文商品を発送しました || お届け予定日：{day}。ヤマト運輸にて発送いたしました。注文番号 {order}。",
            "お荷物の配達完了のお知らせ || 伝票番号 {order} のお荷物を玄関先に配達いたしました。",
        ],
        "zh": [
            "您的订单已发货，正在配送中 || 订单号 {order} 已由顺丰速运发出，预计{day}送达。",
            "您的快递已到达自提柜 || 运单号 {order} 已投递至快递柜，请凭取件码及时领取。",
        ],
        "ko": [
            "로켓배송 상품이 배송 완료되었습니다 || 주문하신 {item}이 문 앞에 배송 완료되었습니다. 주문번호 {order}.",
            "상품이 발송되었습니다 (주문번호 {order}) || 택배사로 인계되어 {day} 도착 예정입니다. 운송장 번호를 확인하세요.",
        ],
        "tr": [
            "Siparişiniz kargoya verildi (#{order}) || Siparişiniz kargo ile yola çıktı. Teslimat tahmini: {day}.",
            "Kargonuz teslim şubesine ulaştı || {order} numaralı kargonuz bugün dağıtıma çıkacaktır.",
        ],
        "cs": [
            "Vaše objednávka č. {order} byla odeslána || Zásilka je na cestě do výdejního boxu. Očekávané doručení {day}.",
            "Zásilka č. {order} je připravena k vyzvednutí || Vyzvedněte si balík v boxu do 48 hodin pomocí kódu.",
        ],
        "hi": [
            "आपका ऑर्डर #{order} डिलीवर हो गया है || आपका पैकेज आज दोपहर डिलीवर किया गया। ऑर्डर विवरण देखें।",
            "आपका ऑर्डर #{order} शिप हो गया है || आपका {item} रास्ते में है और {day} तक पहुंच जाएगा।",
        ],
        "vi": [
            "Đơn hàng #{order} của bạn đã được giao thành công || Cảm ơn bạn đã mua sắm tại {brand}. Đánh giá sản phẩm ngay.",
            "Đơn hàng #{order} đang trên đường giao || Đơn vị vận chuyển đang giao {item} đến địa chỉ của bạn.",
        ],
        "he": [
            "הזמנתך #{order} נשלחה אליך || החבילה שלך בדרך עם שליח ותגיע {day}. קבלה מצורפת.",
            "החבילה שלך #{order} ממתינה לאיסוף || ניתן לאסוף את החבילה מנקודת האיסוף בתוך 5 ימים.",
        ],
    },

    "food_ride": {
        "en": [
            "Order Confirmation for {name} from {brand} || Thanks for ordering! Estimated delivery: 6:25 PM - 6:40 PM. Subtotal: {price}, Delivery Fee: $2.99, Tip: $5.00.",
            "Your {day} evening trip with {brand} || Thanks for riding, {name}. Total: {price}. Visa ending {last4}. Trip fare and booking fee included.",
            "Your food order from {brand} is on the way || Your courier picked up your order #{order}. Subtotal: {price}. Track live in the app.",
            "Receipt for your {brand} ride || You rode 6.4 miles on {day}. Total charged: {price} to card ending {last4}.",
            "Your grocery delivery from {brand} is complete || Order #{order} was left at your door. Final total including tip: {price}.",
            "Receipt from {brand} || Total: {price} · Espresso & Pastry + Tip. Paid with Visa ending {last4}.",
        ],
        "es": [
            "Confirmación de tu pedido en {brand} || ¡Gracias por tu pedido! Entrega estimada en 30 minutos. Subtotal: {price}.",
            "Recibo de tu viaje con {brand} || Gracias por viajar con nosotros. Total cobrado: {price} en tu tarjeta terminada en {last4}.",
        ],
        "de": [
            "Bestellbestätigung von {brand} || Vielen Dank für deine Essensbestellung! Lieferung in ca. 35 Minuten. Gesamtbetrag: {price}.",
            "Dein Beleg für die Fahrt mit {brand} || Gesamtbetrag: {price}. Bezahlt mit Karte endend auf {last4}.",
        ],
        "fr": [
            "Confirmation de votre commande {brand} || Merci pour votre commande ! Livraison estimée vers 20h15. Total : {price}.",
            "Reçu de votre trajet {brand} || Montant total : {price}, réglé par carte se terminant par {last4}.",
        ],
    },

    "digital_receipt": {
        "en": [
            "Your receipt from {brand} #{order} || Receipt from {brand}. Amount paid: {price}. Date paid: {day}. Payment method: Visa - {last4}.",
            "Your receipt from {brand}. || Order ID: {order}. Cloud Storage 200 GB — {price}. Billed to Mastercard ending in {last4}.",
            "Thank you for your {brand} purchase! || Your digital purchase ({price}) is complete. Invoice: {order}. Keep for your records.",
            "Your {brand} subscription receipt || You paid {price} to {brand} on {day}. Payment method: card ending {last4}. Download invoice.",
            "Receipt for your {brand} Premium purchase || Thank you for your order. Amount charged: {price}. Order #{order}. View invoice in billing settings.",
            "Your {brand} Nitro Receipt || Thanks for your purchase! Monthly plan — {price} paid via Visa ending {last4}. Invoice #{order}.",
            "Payment receipt: {brand} || We received your payment of {price} for invoice #{order}. Download PDF receipt.",
            "Order receipt #{order} from {brand} || Software license key and receipt for {price} attached. Paid with card ending {last4}.",
        ],
        "es": [
            "Tu recibo de {brand} #{order} || Importe pagado: {price}. Método de pago: tarjeta terminada en {last4}. Descargar factura.",
            "Gracias por tu compra digital en {brand} || Suscripción mensual — {price}. N.º de pedido: {order}.",
        ],
        "de": [
            "Ihr Beleg von {brand} #{order} || Bezahlter Betrag: {price}. Zahlungsmethode: Karte endend auf {last4}. Rechnung herunterladen.",
            "Vielen Dank für Ihren Kauf bei {brand} || Ihr digitaler Kauf ({price}) wurde abgeschlossen. Rechnungsnummer: {order}.",
        ],
        "fr": [
            "Votre reçu {brand} n°{order} || Montant payé : {price}. Carte se terminant par {last4}. Télécharger la facture.",
            "Merci pour votre achat sur {brand} || Abonnement mensuel — {price}. Commande n°{order}.",
        ],
    },

    "order_change": {
        "en": [
            "Your order has been cancelled || Order #{order} was cancelled as requested. Any pending authorization of {price} will be released.",
            "Update on your {brand} order #{order} || One item ({item}) is temporarily backordered and will ship separately by {day}.",
            "Return label ready for order #{order} || Print your prepaid return shipping label and drop off your {item} within 14 days.",
            "Exchange confirmed for order #{order} || Your replacement {item} is being prepared and will ship once your return is scanned.",
        ],
        "es": [
            "Tu pedido #{order} ha sido cancelado || Hemos cancelado tu pedido según lo solicitado. No se ha realizado ningún cargo.",
            "Etiqueta de devolución lista || Imprime tu etiqueta para devolver tu {item} del pedido #{order}.",
        ],
        "de": [
            "Ihre Bestellung #{order} wurde storniert || Ihre Bestellung wurde wie gewünscht storniert. Eine eventuelle Vorautorisierung wird freigegeben.",
            "Ihr Rücksendeetikett für Bestellung #{order} || Drucken Sie das Retourenlabel aus und senden Sie {item} kostenlos zurück.",
        ],
        "fr": [
            "Votre commande n°{order} a été annulée || Votre commande a bien été annulée. Aucun montant ne sera débité.",
            "Votre étiquette de retour est prête || Renvoyez votre {item} (commande n°{order}) sous 14 jours.",
        ],
    },

    # =========================================================================
    # TRAVEL — trains, car rentals, hotel folios/check-in, flight ops/e-tickets
    # =========================================================================
    "train_car": {
        "en": [
            "Your {brand} e-ticket: London to {city} || Booking reference: {order}. Train 9014, Coach {n}, Seat 42. Arrive 30 minutes before departure.",
            "Your {brand} Car Rental Reservation Confirmation #{order} || Pick-up: {city} Airport, {day} at 10:00 AM. Intermediate SUV. Drop-off in {n} days.",
            "Your {brand} eTicket — Regional Express #{order} || Departure 11:05 AM to {city} Station. Reservation #{order}. Show barcode to conductor.",
            "Car rental pickup reminder for {city} || Your rental car reservation #{order} starts {day}. Bring your driver's license to the rental counter.",
            "Ferry booking confirmed to {city} || Confirmation #{order} for {n} passengers. Check-in at the terminal closes 45 minutes prior to sailing.",
            "Train seat reservation confirmed || Booking {order}: {city} Express, Coach {n}, Seat 14A, departing {day} at 08:30.",
        ],
        "de": [
            "Ihre Buchungsbestätigung: ICE 704 nach {city} || Auftragsnummer: {order}. Abfahrt 08:28, Gleis 22, Wagen {n}, Platz 64. Ihr Online-Ticket im Anhang.",
            "Mietwagen-Buchung bestätigt (#{order}) || Abholung am Flughafen {city} am {day} um 10:00 Uhr. Fahrzeugklasse Kompakt.",
        ],
        "fr": [
            "Votre billet TGV pour {city} || Référence de dossier : {order}. Départ à 10h56, Voiture {n}, Place 32.",
            "Confirmation de location de voiture #{order} || Prise en charge à l'aéroport de {city} le {day} à 10h00.",
        ],
        "it": [
            "Conferma acquisto biglietto Frecciarossa per {city} || Codice PNR: {order}. Partenza ore 09:00, Carrozza {n}, Posto 8A.",
            "Conferma noleggio auto #{order} || Ritiro presso l'aeroporto di {city} il {day} alle 10:00.",
        ],
        "es": [
            "Tus billetes de tren a {city} || Localizador {order}. Salida {day} a las 09:30, Coche {n}, Plaza 14.",
            "Confirmación de alquiler de coche #{order} || Recogida en el aeropuerto de {city} el {day}.",
        ],
    },

    "hotel_stay": {
        "en": [
            "Check-in instructions for your stay in {city} || Your check-in starts {day} at 3:00 PM. Door code and directions from your host {name} are ready in the app.",
            "Your stay folio from {brand} {city} || Thank you for staying with us! Attached is your checkout receipt for {n} nights (Confirmation #{order}).",
            "Reservation confirmed — {n} nights in {city} || Confirmation code {order}. Check-in {day} · Check-out Sunday · Total paid: {price}.",
            "Your room at {brand} {city} is ready || Check in online now to skip the front desk and get your mobile room key. Confirmation {order}.",
            "Checkout reminder for your stay in {city} || Checkout is at 11:00 AM tomorrow. View your stay summary and folio in your {brand} account.",
            "Welcome to {brand} Hotel {city}! || Reservation #{order} for {n} guests. Wi-Fi details, breakfast hours, and local directions inside.",
        ],
        "es": [
            "Instrucciones de llegada para tu estancia en {city} || El check-in empieza el {day} a las 15:00. Código de acceso en la app.",
            "Tu factura de estancia en {brand} {city} || Gracias por alojarte con nosotros. Resumen de tus {n} noches (Reserva #{order}).",
        ],
        "de": [
            "Check-in-Hinweise für Ihren Aufenthalt in {city} || Check-in ab {day} 15:00 Uhr. Türcode und Wegbeschreibung von Ihrem Gastgeber.",
            "Ihre Hotelrechnung von {brand} {city} || Vielen Dank für Ihren Aufenthalt ({n} Nächte, Buchung #{order}).",
        ],
        "fr": [
            "Instructions d'arrivée pour votre séjour à {city} || Arrivée prévue {day} à partir de 15h. Code d'accès disponible dans l'application.",
            "Facture de votre séjour chez {brand} {city} || Merci pour votre séjour de {n} nuits (réservation n°{order}).",
        ],
    },

    "flight_ops": {
        "en": [
            "eTicket Itinerary and Receipt for Confirmation {order} || Passenger: {name}. Flight to {city} · Economy · Total airfare and taxes: {price}.",
            "Gate change for your flight to {city} || Your departure gate has changed to Gate B{n}. Boarding begins at 14:35. Please proceed to the new gate.",
            "Time to Check In for Your Flight to {city} || Check in now for your flight departing {day} at 7:15 AM. Confirmation #{order}. Get your boarding pass.",
            "Flight delay alert: flight to {city} || Your flight is now scheduled to depart 55 minutes late at 5:40 PM. Itinerary #{order}.",
            "Your flight to {city} has been rebooked || Due to a schedule change, your itinerary #{order} has been updated. Review your new departure time.",
            "Seat and baggage summary for {city} || Confirmation {order}: Seat 14A confirmed, 1 checked bag included. Boarding group {n}.",
        ],
        "ja": [
            "オンラインチェックイン開始のご案内（{city}行き） || ご予約便のオンラインチェックインが可能です。搭乗券を取得してください。予約番号 {order}。",
            "航空券のご予約確認・領収書 || {city}行きフライトのeチケット控えです。合計金額：{price}。",
        ],
        "ar": [
            "تسجيل الوصول لرحلتك إلى {city} مفتوح الآن || يمكنك الآن تحميل بطاقة الصعود إلى الطائرة. رقم الحجز {order}.",
            "تأكيد حجز رحلتك إلى {city} || رقم الحجز {order}. المغادرة يوم {day} الساعة 09:00.",
        ],
        "no": [
            "Innsjekking for flyet ditt til {city} er åpen || Sjekk inn på nett og hent boardingkortet. Avgang {day} kl. 08:20.",
            "Billett og reiserute til {city} || Bestillingsreferanse {order}. Totalpris: {price}.",
        ],
        "el": [
            "Το online check-in για την πτήση σας προς {city} άνοιξε || Κατεβάστε την κάρτα επιβίβασης. Αναχώρηση {day} στις 09:30.",
            "Επιβεβαίωση κράτησης πτήσης προς {city} || Κωδικός κράτησης {order}. Συνολικό ποσό: {price}.",
        ],
        "ko": [
            "{city}행 항공편 온라인 체크인이 시작되었습니다 || 탑승권을 발급받으세요. 예약번호 {order}.",
            "{city}행 항공권 예약 확인서 || 출발 {day} 오전 9시 20분. 예약번호 {order}. 총액 {price}.",
        ],
        "th": [
            "เปิดเช็กอินออนไลน์แล้วสำหรับเที่ยวบินไป {city} || ดาวน์โหลดบัตรขึ้นเครื่องของคุณ รหัสการจอง {order}",
            "ยืนยันการจองเที่ยวบินไป {city} || ออกเดินทางวัน{day} เวลา 09:30 น. รหัสการจอง {order}",
        ],
        "sw": [
            "Uthibitisho wa safari ya ndege kwenda {city} || Nambari ya uhifadhi {order}. Kuondoka {day} saa 09:00.",
            "Kuingia mtandaoni kwa safari ya ndege kwenda {city} kumefunguliwa || Pakua pasi ya kupanda ndege. Nambari {order}.",
        ],
        "es": [
            "Tu tarjeta de embarque para el vuelo a {city} || Puerta B{n} · Salida el {day} a las 09:15. Localizador {order}.",
            "Cambio de puerta para tu vuelo a {city} || Nueva puerta de embarque C{n}. Reserva {order}.",
        ],
        "it": [
            "Carta d'imbarco pronta per il volo verso {city} || Gate B{n} · Partenza {day} alle 09:15. Codice prenotazione {order}.",
            "Avviso ritardo volo per {city} || Nuova partenza prevista alle 15:40. Prenotazione {order}.",
        ],
        "nl": [
            "Instapkaart klaar voor je vlucht naar {city} || Gate B{n} · Vertrek {day} om 09:15. Boekingsnummer {order}.",
            "Gate gewijzigd voor je vlucht naar {city} || Nieuwe gate C{n}. Referentie {order}.",
        ],
    },

    # =========================================================================
    # FINANCE — brokerage, payroll/tax, utilities/insurance, fraud/card/P2P
    # =========================================================================
    "brokerage": {
        "en": [
            "Trade Confirmation: Bought {n} shares of VTI || Your order to buy {n} shares at {price} in brokerage account ending {last4} has been executed.",
            "Trade Confirmation: Sold {n} shares in account {last4} || Your limit order was filled at {price}. View trade confirmation in your {brand} account.",
            "Monthly portfolio summary and dividend notice || You received {price} in quarterly dividends in your IRA ending in {last4}.",
            "Your brokerage account statement is available || Monthly investment statement for account ending {last4} is ready to view online.",
            "Dividend reinvested in account {last4} || A dividend of {price} was paid and automatically reinvested in your portfolio.",
            "Your 401(k) quarterly statement is ready || Review your retirement balance, contributions, and asset allocation online.",
        ],
        "de": [
            "Wertpapierabrechnung: Kauf von {n} Anteilen || Ihre Order im Depot endend auf {last4} wurde zum Kurs von {price} ausgeführt.",
            "Dividendenabrechnung verfügbar || Eine Ausschüttung von {price} wurde Ihrem Verrechnungskonto gutgeschrieben.",
        ],
        "fr": [
            "Avis d'opéré : achat de {n} actions || Votre ordre sur le compte-titres {last4} a été exécuté au prix de {price}.",
            "Versement de dividende || Un dividende de {price} a été crédité sur votre portefeuille.",
        ],
    },

    "payroll_tax": {
        "en": [
            "It's payday — your pay stub is ready || Your direct deposit of {price} from {brand} has been sent to checking account ending {last4}.",
            "Your 2026 Form 1099-DIV tax document is ready || Log in to {brand} to download your annual tax statement for your account.",
            "Your W-2 tax form is available || Your annual wage and tax statement from {brand} is ready to download for tax filing.",
            "Direct deposit confirmation || Your payroll deposit of {price} will be available in account ending {last4} on {day}.",
            "Your federal tax return was accepted || Your e-filed return has been accepted by the IRS. Estimated tax refund: {price}.",
            "Good news! Your state tax return was accepted || Your 2026 e-file tax return submission was accepted. Expected tax refund: {price}.",
            "Annual interest statement (Form 1099-INT) || Your tax document for savings account ending {last4} is ready online.",
            "Tax filing confirmation #{order} || Your federal and state tax returns have been e-filed. Track your tax refund status online.",
        ],
        "de": [
            "Ihre Gehaltsabrechnung liegt bereit || Ihr Gehalt von {price} wurde auf das Konto endend auf {last4} überwiesen.",
            "Ihre Jahressteuerbescheinigung ist verfügbar || Laden Sie Ihr Steuerdokument jetzt im Online-Banking herunter.",
        ],
    },

    "utility_ins": {
        "en": [
            "Your {brand} energy bill is ready to view || Amount due: {price}. Due date: {day}. Account ending {last4}. View your monthly statement.",
            "Your {brand} wireless bill is ready || Your monthly statement for {price} is available. Auto Pay is scheduled for {day}.",
            "Auto insurance payment due {day} || Your semi-annual auto policy premium of {price} is due soon. Policy #{order}.",
            "Your internet bill of {price} is ready || Payment is due {day} for account #{order}. Log in to manage autopay.",
            "Explanation of Benefits (EOB) available || A new insurance claim statement for {price} is ready in your {brand} member portal.",
            "Your mortgage statement is ready || Monthly escrow and principal statement for loan ending {last4}. Payment of {price} due {day}.",
        ],
        "pt": [
            "Sua fatura do cartão fechou || A fatura no valor de {price} vence {day}. Pague pelo app {brand}.",
            "Sua conta de energia está disponível || Valor a pagar: {price}, vencimento em {day}.",
        ],
        "tr": [
            "Kredi kartı hesap özetiniz hazır || Son dört hanesi {last4} olan kartınızın son ödeme tarihi {day}. Ödenecek tutar: {price}.",
            "Faturanız oluşturuldu || {brand} faturanız {price} tutarındadır. Son ödeme tarihi {day}.",
        ],
        "zh-hant": [
            "您的信用卡電子對帳單已寄出 || 本期應繳總金額 {price}，繳款截止日為{day}。請登入網路銀行查詢明細。",
            "帳單繳款提醒 || 您本期的信用卡帳單金額為 {price}，請於期限前完成繳費。",
        ],
        "id": [
            "Mutasi dan e-Statement rekening Anda telah tersedia || Silakan unduh rekening koran bulan ini melalui internet banking {brand}.",
            "Tagihan kartu kredit Anda sudah terbit || Total tagihan {price}, jatuh tempo {day}.",
        ],
        "hu": [
            "Elkészült a havi számlakivonata || A {last4} végű bankszámlája kivonata elérhető az internetbankban.",
            "Átutalás érkezett a számlájára || {price} összegű jóváírás történt a {last4} végű számlán.",
        ],
    },

    "fraud_card": {
        "en": [
            "Your {price} transaction with {brand} || A charge of {price} was authorized on your card ending in {last4}. If you don't recognize this charge, contact us.",
            "Declined transaction alert on card ending {last4} || A charge of {price} was declined due to suspected fraud. Reply YES if this was you or call us.",
            "AutoPay Scheduled for Card Ending in {last4} || Your scheduled AutoPay of {price} will be deducted from your checking account on {day}.",
            "{name} paid you {price} || {name} paid you {price} for \"dinner\". Money is in your balance — transfer to your bank anytime.",
            "Your {price} transfer to {name} is complete || We've sent {price} to {name}'s bank account via SEPA. Transfer #{order}.",
            "Your credit score changed || Your Equifax credit score went up by {n} points this month. See what changed on your credit report.",
            "You sent a payment of {price} to {name} || Transaction ID: {order}. Funding source: Checking account ending {last4}.",
            "Large withdrawal alert on account {last4} || A wire transfer of {price} was initiated on {day}. Contact fraud support if unauthorized.",
        ],
        "es": [
            "Has recibido una transferencia de {price} || Se ha abonado una transferencia en tu cuenta terminada en {last4}. Consulta tu saldo en la app.",
            "Alerta de compra con tarjeta terminada en {last4} || Se autorizó un pago de {price} en {brand}.",
        ],
        "de": [
            "Neuer Kontoauszug in Ihrer Post-Box || Ihr monatlicher Kontoauszug für das Girokonto endend auf {last4} steht im Online-Banking bereit.",
            "Kartenumsatz über {price} vorgemerkt || Ihre Karte endend auf {last4} wurde bei {brand} eingesetzt.",
        ],
        "fr": [
            "Votre relevé de compte mensuel est disponible || Consultez votre relevé pour le compte se terminant par {last4} dans votre espace client.",
            "Opération par carte de {price} || Un paiement sur la carte {last4} a été autorisé chez {brand}.",
        ],
        "pl": [
            "Twój miesięczny wyciąg z rachunku jest gotowy || Wyciąg z konta kończącego się na {last4} możesz pobrać w bankowości internetowej.",
            "Autoryzacja karty na kwotę {price} || Transakcja kartą kończącą się na {last4} w {brand}.",
        ],
        "ru": [
            "Выписка по счёту готова || Выписка по карте *{last4} доступна в личном кабинете. Остаток на счёте можно проверить в приложении.",
            "Пополнение счёта на {price} || На вашу карту *{last4} поступил перевод от {name}.",
        ],
        "ja": [
            "ご請求金額確定のご案内 || 今月のご請求金額は{price}です。お引き落とし日は27日となります。明細はオンラインでご確認ください。",
            "カードご利用のお知らせ || 末尾{last4}のカードで{price}のご利用がありました。",
        ],
        "ko": [
            "{price}이 입금되었습니다 || {name}님이 계좌 끝자리 {last4}로 {price}을 송금했습니다.",
            "카드 승인 안내 || 끝자리 {last4} 카드로 {brand}에서 {price} 결제되었습니다.",
        ],
        "ar": [
            "كشف حسابك الشهري جاهز || كشف الحساب للبطاقة المنتهية بـ {last4} متاح الآن عبر المصرفية الإلكترونية.",
            "تنبيه عملية مصرفية بمبلغ {price} || تم استخدام البطاقة المنتهية بـ {last4} في {brand}.",
        ],
        "sv": [
            "Ditt kontoutdrag för månaden är klart || Logga in i internetbanken för att se kontoutdraget för kontot som slutar på {last4}.",
            "Kortköp på {price} || Ditt kort som slutar på {last4} användes hos {brand}.",
        ],
        "th": [
            "ใบแจ้งหนี้บัตรเครดิตของคุณพร้อมแล้ว || ยอดชำระ {price} ครบกำหนดวัน{day} บัตรลงท้าย {last4}",
            "แจ้งเตือนรายการเดินบัญชี {price} || มีการโอนเงินเข้าบัญชีลงท้าย {last4} จำนวน {price}",
        ],
        "sw": [
            "Taarifa ya akaunti yako ya mwezi iko tayari || Angalia salio na miamala ya akaunti yako inayoishia na {last4}.",
            "Uhamisho wa {price} umekamilika || Umepokea malipo ya {price} kwenye akaunti yako ya {brand}.",
        ],
        "it": [
            "Il tuo estratto conto mensile è disponibile || Consulta il saldo del conto che termina con {last4} nell'area clienti.",
            "Addebito carta di {price} || È stato autorizzato un pagamento con la carta {last4} presso {brand}.",
        ],
        "nl": [
            "Je maandelijkse rekeningafschrift staat klaar || Bekijk je saldo voor rekening eindigend op {last4} in internetbankieren.",
            "Kaartbetaling van {price} || Je kaart eindigend op {last4} is gebruikt bij {brand}.",
        ],
    },

    # =========================================================================
    # DEVELOPER — PRs, CI/CD, alerts, deploys, cloud quotas, issues
    # =========================================================================
    "devtools": {
        "en": [
            "[{brand}/{topic}] Fix bug in parser (#{order}) || {name} requested your review on #{order}. +42 -11 across {n} files. View pull request on GitHub.",
            "[{brand}/{topic}] Run failed: CI - main || Workflow CI failed on branch main. Job clippy exited with code 1. View logs.",
            "{name} assigned ENG-{order} to you: {topic} || Priority: High · Cycle {n}. Open issue in {brand} to view details.",
            "[ALERT] Production: High error rate in worker || Triggered rule: > 50 events in 5 minutes affecting {n} users. View issue in {brand}.",
            "Domain renewal reminder: {brand}.dev expires in {n} days || Auto-renew is disabled. Renew before {day} to prevent service interruption.",
            "Deployment succeeded for {topic} || Production build #{order} is live. View deployment logs in {brand}.",
            "Billing Alarm: Forecasted spend exceeded {price} || Your cloud billing alarm triggered. Review Cost Explorer in the console.",
            "New release v2.{n}.0 published || {brand} published a new release tag. View changelog and release assets on GitHub.",
            "Database storage reaching {pct}% of quota || Your project database is nearing its disk allocation limit. Prune old data or expand quota.",
            "Failed: {brand}/{topic} #{order} on main || Job test-linux failed in 3m. {n} tests failed. View build output and logs.",
            "[{brand}/{topic}] Pull request #{order} merged by {name} || {name} merged pull request #{order} into main.",
            "API rate limit warning on production || Your workspace exceeded {pct}% of its hourly API quota. Review usage in the dashboard.",
            "Repository transfer completed: {brand}/{topic} || Your GitHub repository transfer is complete. Update your git remote URL.",
            "SSL certificate renewed for {brand}.dev || Automated TLS certificate issuance succeeded via ACME. Expires in 90 days.",
        ],
        "de": [
            "Pull-Request #{order} auf main gemergt || {name} hat Änderungen für {topic} in {brand} zusammengeführt.",
            "Build fehlgeschlagen auf Branch main || Workflow CI wurde mit Fehler beendet. Protokoll in {brand} ansehen.",
        ],
        "fr": [
            "Pull request #{order} fusionnée dans main || {name} a fusionné les modifications pour {topic} dans {brand}.",
            "Échec du pipeline CI sur main || Le job de test a échoué pour le commit #{order}. Voir les logs.",
        ],
        "es": [
            "Pull request #{order} fusionado en main || {name} fusionó los cambios de {topic} en {brand}.",
            "Error en el flujo de CI en main || El trabajo de pruebas falló en la rama principal. Ver detalles.",
        ],
    },

    # =========================================================================
    # JOBS — alerts, applications, recruiting, interview portals
    # =========================================================================
    "jobs_extra": {
        "en": [
            "{n} new Senior Engineer jobs matching your alert || Software Engineer at {brand} (Remote), Backend Engineer in {city}. View job matches.",
            "Thank you for applying to {brand} || We received your application for Staff Product Engineer (Req #{order}). Our recruiting team will review your resume.",
            "Interview scheduled with {brand} || Your technical interview is confirmed for {day} at 11:00 AM via video call. View interview loop details.",
            "Update on your application at {brand} || Thank you for your interest in the {topic} role. Log in to the candidate portal for an update.",
            "Complete your take-home assessment for {brand} || Your coding assessment link is ready. Submit before {day} to continue in the hiring process.",
            "Your job alert: {n} new roles in {city} || Companies hiring now for {topic} positions. Apply with your saved resume.",
            "Recruiter invitation from {brand} || {name} viewed your profile and invited you to apply for a Senior role. View job description.",
            "Offer letter ready to review from {brand} || Sign in to the hiring portal to review and sign your employment offer documents.",
        ],
        "de": [
            "{n} neue Stellenangebote für Ihr Profil || Neue Jobs bei {brand} in {city}. Jetzt bewerben.",
            "Eingangsbestätigung Ihrer Bewerbung bei {brand} || Vielen Dank für Ihre Bewerbung. Unser Recruiting-Team meldet sich in Kürze.",
        ],
        "fr": [
            "{n} nouvelles offres d'emploi pour vous || Postes ouverts chez {brand} à {city}. Postulez maintenant.",
            "Candidature reçue chez {brand} || Merci d'avoir postulé. Notre équipe de recrutement étudie votre CV.",
        ],
        "es": [
            "{n} nuevas ofertas de empleo en {city} || Vacantes recientes en {brand}. Postúlate con tu currículum.",
            "Hemos recibido tu solicitud en {brand} || Gracias por postularte. El equipo de selección revisará tu candidatura.",
        ],
    },

    # =========================================================================
    # HEALTH — patient portals, lab results, prescriptions, clinic notices
    # =========================================================================
    "health_extra": {
        "en": [
            "You have a new test result in {brand} || Sign in to your patient portal to view your new lab result and message from your care team.",
            "Your prescription is ready for pickup || Rx #{order} is ready at your local {brand} pharmacy. Pick up before {day}.",
            "Appointment confirmed with Dr. {name} || Your medical visit at {brand} Clinic is scheduled for {day} at 9:30 AM. Complete pre-visit check-in.",
            "New message from your care team in {brand} || Dr. {name} sent a secure message regarding your recent visit. Log in to the patient portal to read it.",
            "Dental appointment reminder for {day} || Your cleaning and checkup at {brand} Dental is scheduled for {day} at 10:00 AM.",
            "After-visit summary available in {brand} || Review your clinical notes, medication list, and follow-up instructions in your health portal.",
            "Prescription refill request approved || Your refill for Rx #{order} has been authorized by your provider and sent to the pharmacy.",
            "Annual immunization and wellness reminder || You are due for a routine checkup. Schedule a visit through your {brand} patient portal.",
        ],
        "de": [
            "Neues Laborergebnis in Ihrem {brand}-Patientenportal || Melden Sie sich im Patientenportal an, um Ihren Befund einzusehen.",
            "Ihr Rezept ist abholbereit || Ihre Verordnung #{order} liegt in Ihrer Apotheke bereit.",
        ],
        "fr": [
            "Nouveau résultat d'analyse disponible || Connectez-vous à votre portail patient {brand} pour consulter votre compte rendu.",
            "Votre ordonnance est prête en pharmacie || Votre renouvellement #{order} est prêt à être retiré.",
        ],
        "es": [
            "Nuevo resultado de laboratorio en {brand} || Inicia sesión en el portal del paciente para ver tus resultados médicos.",
            "Tu receta médica está lista para recoger || Recoge tu prescripción #{order} en la farmacia antes del {day}.",
        ],
    },

    # =========================================================================
    # SUPPORT — helpdesk tickets, customer support cases, RMAs
    # =========================================================================
    "support_extra": {
        "en": [
            "[Request #{order}] Your support ticket has been updated || A support agent has replied to your ticket #{order}. Reply to this email or view online.",
            "Re: [Ticket #{order}] {topic} || Our support team updated your ticket #{order}. Log into the support portal to respond.",
            "Case #{order} resolved || Your support request with {brand} has been marked resolved. Reopen anytime if you still need help.",
            "Helpdesk ticket #{order} received || We received your support request about {topic} and will respond within 24 hours.",
            "RMA #{order} approved — return instructions || Your warranty replacement request has been approved. Ship the unit back using the attached RMA number.",
            "How did we do on ticket #{order}? || Your support case with {brand} was recently closed. Let us know if your issue was resolved.",
            "Escalation update for Support Case #{order} || A specialist has been assigned to investigate your issue with {brand}.",
            "Waiting on your reply — Request #{order} || We haven't heard back on your helpdesk ticket. Reply above this line to keep the case open.",
        ],
        "de": [
            "[Anfrage #{order}] Ihr Support-Ticket wurde aktualisiert || Unser Support-Team hat auf Ihre Anfrage geantwortet.",
            "Support-Fall #{order} gelöst || Ihr Ticket bei {brand} wurde geschlossen. Antworten Sie, falls Sie weitere Hilfe benötigen.",
        ],
        "es": [
            "[Solicitud #{order}] Actualización de tu ticket de soporte || Un agente respondió a tu consulta #{order}.",
            "Caso #{order} resuelto — Soporte de {brand} || Tu ticket ha sido cerrado. Puedes reabrirlo en cualquier momento.",
        ],
        "fr": [
            "[Demande #{order}] Mise à jour de votre ticket || Un agent du support a répondu à votre demande #{order}.",
            "Ticket #{order} résolu — Support {brand} || Votre demande d'assistance a été marquée comme résolue.",
        ],
    },

    # =========================================================================
    # UPDATES — workspace collaboration, storage quotas, grades, ToS, renewals
    # =========================================================================
    "app_updates": {
        "en": [
            "{name} commented on \"{topic}\" || \"Can we adjust the spacing on the header in dark mode?\" Reply in {brand}.",
            "{topic} — {name} shared a document with you || {name} invited you to edit \"{topic}\". Open in {brand}.",
            "Your {brand} storage is almost full (96% used) || You've used 1.92 TB of your 2 TB storage quota. Free up space to keep syncing files.",
            "Grade posted: {topic} — Assignment {n} || A new grade has been posted for Assignment {n}. Log in to view feedback.",
            "Course update: {topic} — Homework {n} graded || Your instructor posted feedback and scores in {brand}.",
            "Your {brand} data package is ready! || Your requested account archive and data export is ready to download before {day}.",
            "Your {brand} data export is ready to download || Download your archive of account data within 7 days.",
            "Your {brand} eSIM transfer is completed for your line ending in {last4} || Your mobile line has been activated on your new device.",
            "SIM activation complete on {brand} || Your wireless line ending in {last4} has finished transferring.",
            "Updates to our Terms of Service and Privacy Policy || We're updating our terms effective {day}. No action is required to continue using {brand}.",
            "Your {brand} plan will renew on {day} || Your Standard plan ({price}/month) will automatically renew on {day}. Manage membership anytime.",
            "{name} invited you to collaborate on \"{topic}\" || Open the shared board in {brand} to view comments and updates.",
            "Scheduled maintenance notice for {day} || {brand} will perform routine maintenance from 2:00 AM to 4:00 AM UTC.",
            "Your {brand} account archive is available || Click to download your personal data export before it expires.",
        ],
        "de": [
            "{name} hat ein Dokument mit Ihnen geteilt || \"{topic}\" wurde zur Bearbeitung freigegeben. In {brand} öffnen.",
            "Ihr {brand}-Speicherplatz ist fast voll || Sie nutzen {pct}% Ihres Kontingents. Speicher verwalten.",
        ],
        "fr": [
            "{name} a partagé un document avec vous || Vous êtes invité à modifier \"{topic}\" dans {brand}.",
            "Votre espace de stockage {brand} est presque plein || Vous utilisez {pct}% de votre quota.",
        ],
        "es": [
            "{name} compartió un documento contigo || Te invitaron a editar \"{topic}\". Abrir en {brand}.",
            "Tu almacenamiento en {brand} está casi lleno || Has usado el {pct}% de tu cuota disponible.",
        ],
    },

    # =========================================================================
    # SECURITY — cross-platform sign-in, password reset, 2FA/OTP, recovery
    # =========================================================================
    "security_cross": {
        "en": [
            "New login to {brand} from Chrome on Windows || We noticed a new login to your account. If this was you, you don't need to do anything. If not, secure your account.",
            "Your {brand} password was successfully reset || Your password was changed on {day}. If you did not make this change, contact support right away.",
            "Security alert: New sign-in on Linux || Your {brand} Account was just signed in to from a new Linux device. Check activity.",
            "Your {brand} ID was used to sign in on a MacBook Pro || Date and Time: {day}, 8:14 AM. If you didn't sign in, change your password immediately.",
            "Your {brand} verification code is {order} || Enter this one-time passcode to finish signing in. Never share this code with anyone.",
            "{brand} confirmation code: {order} || Enter this confirmation code to verify your sign-in. Expires in 10 minutes.",
            "Two-factor authentication enabled on {brand} || 2FA was turned on for your account. Save your recovery codes in a safe place.",
            "{brand} login code: {order} || Use this security code to confirm your account sign-in.",
            "Suspicious login attempt blocked on {brand} || We blocked an unrecognized sign-in from Safari in {city}. Review your active sessions.",
            "Your account recovery request for {brand} || Use the recovery link below to regain access and update your MFA settings.",
            "Account deletion scheduled for {brand} || Your account was flagged for deletion. Sign in before {day} if you want to cancel this request.",
            "New passkey added to your {brand} account || A new security key was registered on {day}. Remove it in security settings if this wasn't you.",
        ],
        "de": [
            "Sicherheitswarnung: Neue Anmeldung erkannt || Wir haben eine Anmeldung auf einem neuen Gerät bei {brand} festgestellt. Wenn Sie das nicht waren, ändern Sie Ihr Passwort.",
            "Ihr Passwort bei {brand} wurde geändert || Falls Sie diese Änderung nicht vorgenommen haben, sichern Sie Ihr Konto sofort.",
        ],
        "it": [
            "Avviso di sicurezza: modifica della password || La password del tuo account {brand} è stata modificata. Se non sei stato tu, proteggi subito l'account.",
            "Nuovo accesso al tuo account {brand} || Abbiamo rilevato un accesso da un nuovo dispositivo. Verifica l'attività.",
        ],
        "fr": [
            "Alerte de sécurité : nouvelle connexion sur {brand} || Une connexion depuis un nouvel appareil a été détectée. Si ce n'est pas vous, changez votre mot de passe.",
            "Votre mot de passe {brand} a été réinitialisé || Si vous n'êtes pas à l'origine de cette demande, sécurisez votre compte.",
        ],
        "es": [
            "Alerta de seguridad: nuevo inicio de sesión en {brand} || Detectamos un acceso desde un nuevo dispositivo. Si no fuiste tú, protege tu cuenta.",
            "Se restableció tu contraseña de {brand} || Si no solicitaste este cambio, contacta con soporte de inmediato.",
        ],
    },

    # =========================================================================
    # NEWSLETTERS — editorial briefings, writer essays, curated tech/culture
    # =========================================================================
    "editorial": {
        "en": [
            "{topic}: What changed this week || Read in browser. Good afternoon. Today in {brand}: why {topic} matters now and three stories worth your time.",
            "The {topic} playbook, five years later || In this weekly article: how {topic} reshaped the industry, plus links from around the web. Read online.",
            "How the best teams think about {topic} || Read in app. In today's post, I interviewed {n} leaders about {topic} and what actually works.",
            "{brand} Tech: {topic}, open-weight models, and new hardware || View Online. Big Tech & Startups: today's briefing in five minutes.",
            "☕ {topic}, plus markets and policy || View in browser. Good morning! Here's everything you need to know to start your {day}.",
            "Issue {order}: Designing calm {topic} || This week's curated issue: three indie projects, an essay on {topic}, and visual inspiration. Read online.",
            "The Morning: What's behind {topic} || Good morning. Today we're looking at {topic}, global markets, and a new exhibition in {city}.",
            "On keeping notes about {topic} || Welcome back to Sunday Letters. I've been thinking about {topic}. Forwarded this email? Subscribe here.",
            "{brand} #{n}00: {topic} || Favorite links from the community this week: deep dives, essays, and talks on {topic}.",
            "{brand} #{n}12: Distributed systems and {topic} || A reading club for software developers. This week's curated articles and talks.",
        ],
        "es": [
            "La newsletter de la mañana: claves sobre {topic} || Buenos días. En el boletín de hoy: {topic}, economía y tres reportajes recomendados.",
            "Edición #{n}: reflexiones sobre {topic} || Leer online. Esta semana analizamos {topic} y compartimos lecturas imprescindibles.",
        ],
        "de": [
            "Die Lage am Morgen: {topic} || Guten Morgen. Das Wichtigste zum Start in den {day} — online lesen.",
            "Ausgabe #{n}: Gedanken zu {topic} || Im Browser lesen. Drei Essays und kuratierte Links zu {topic}.",
        ],
        "fr": [
            "La matinale : tout comprendre à {topic} || Bonjour. L'essentiel de l'actualité de ce {day} en cinq minutes. Lire en ligne.",
            "Numéro #{n} : retour sur {topic} || Dans cette édition : un essai long format et nos meilleures lectures de la semaine.",
        ],
    },

    "digest_read": {
        "en": [
            "{topic} — essay || Read online: At an event last week someone gave a talk on {topic} that everyone in the room remembered.",
            "Monthly Changelog: Custom views, faster sync, and {topic} || Here's what we shipped this month at {brand}, including notes from our engineering team. Read the full post.",
            "Why did {topic} happen that way? || Top stories for you on {brand}: 14K upvotes · Read more answers in your daily digest.",
            "New podcast episode #{n}: Deep dive into {topic} || Listen now or read the transcript online. We sat down with {name} to unpack {topic}.",
            "Weekend Reading: {n} essays on {topic} || Curated long-form pieces for your Sunday morning coffee. Read in browser.",
            "Engineering Blog: How we scaled {topic} || Read the full technical post on the {brand} blog. Unsubscribe anytime.",
        ],
        "es": [
            "Resumen semanal: lo mejor sobre {topic} || Historias destacadas y lecturas recomendadas para el fin de semana.",
            "Novedades del mes en {brand} || Todo lo que lanzamos este mes, con notas del equipo de ingeniería. Leer artículo completo.",
        ],
        "de": [
            "Wochenrückblick: {topic} || Die meistgelesenen Beiträge und Essays dieser Woche im Überblick.",
            "Monats-Changelog von {brand} || Was wir diesen Monat veröffentlicht haben — den vollständigen Beitrag online lesen.",
        ],
    },

    # =========================================================================
    # PROMOTIONS — subtle lookbooks, abandoned cart/SaaS upsell, bank/airline promos
    # =========================================================================
    "subtle_promo": {
        "en": [
            "The Spring Linen Collection is here || View online. Effortless silhouettes crafted for warm days. Explore the new lookbook today.",
            "Back in stock: {item} in Natural White || Your favorite everyday {item} is finally back. Grab yours before it's gone again!",
            "Introducing the new {item} || Engineered for everyday comfort with lighter materials. Shop the launch now.",
            "This week's top deals + Holiday Gift Guide || Save on electronics, home essentials, and {item}. Free same-day pickup on orders over {price}.",
            "Handpicked for you: {item} & seasonal essentials || Refresh your wardrobe with our curated bestsellers. Explore the collection.",
            "Meet our latest drop from {brand} || Limited-run styles designed for {city} weekends. Discover what just landed.",
            "Your {day} style edit is ready || New textures, fresh colors, and everyday staples curated just for you.",
            "Early access starts now || Be the first to shop the new {brand} collection before it opens to everyone else.",
        ],
        "es": [
            "Nueva colección de primavera || Descubre los nuevos estilos de {brand}. Explora el catálogo online hoy.",
            "Vuelve a estar disponible: {item} || Tu favorito ha regresado. Consíguelo antes de que se agote de nuevo.",
        ],
        "de": [
            "Die neue Frühjahrskollektion ist da || Entdecken Sie zeitlose Klassiker und neue Favoriten im {brand} Lookbook.",
            "Wieder auf Lager: {item} || Ihr Favorit ist endlich zurück. Jetzt sichern, bevor er wieder vergriffen ist!",
        ],
        "fr": [
            "La nouvelle collection printemps est arrivée || Découvrez nos nouvelles pièces et explorez le lookbook {brand}.",
            "De retour en stock : {item} || Votre pièce préférée est de nouveau disponible. Découvrez-la avant rupture.",
        ],
    },

    "cart_upsell": {
        "en": [
            "You left something in your cart || Still thinking about the {item}? Complete your order before your size sells out.",
            "Save {pct}% when you switch to annual billing || Lock in two months free on your {brand} Plus workspace. Upgrade before {day}.",
            "Upgrade to {brand} Pro and get {pct}% off your first year || Unlock 2 TB of space and priority support. Claim this limited-time offer now.",
            "Come back to Premium — {n} months for $0 || We miss you! Enjoy ad-free listening and offline access. Offer ends {day}. Terms apply.",
            "Give {price}, Get {price} — Share {brand} with friends || Love {brand}? Refer a friend and you'll both get {price} off your next order.",
            "Try {brand} Premium free for 1 month || Unlock exclusive tools and insights. Redeem your free trial before {day}.",
            "Forgot something? Your cart is waiting || Your {item} is still saved in your bag. Checkout now and enjoy free delivery.",
            "Tell us how we did for {pct}% off || Take our 2-minute survey and get a voucher for your next {brand} purchase.",
        ],
        "de": [
            "Sie haben etwas im Warenkorb vergessen || Ihr {item} wartet noch auf Sie. Schließen Sie Ihre Bestellung ab, solange es verfügbar ist.",
            "Wechseln Sie zum Jahresabo und sparen Sie {pct}% || Sichern Sie sich zwei Monate gratis bei {brand} Plus.",
        ],
        "fr": [
            "Vous avez oublié quelque chose dans votre panier || Votre {item} vous attend toujours. Finalisez votre commande avant rupture.",
            "Essayez {brand} Premium gratuitement pendant 1 mois || Profitez de toutes les fonctionnalités sans engagement.",
        ],
        "es": [
            "Dejaste algo en tu carrito || ¿Sigues pensando en tu {item}? Completa tu compra antes de que se agote.",
            "Ahorra un {pct}% con el plan anual de {brand} || Disfruta dos meses gratis al actualizar antes del {day}.",
        ],
    },

    "brand_promo": {
        "en": [
            "Flash Sale: Fly to {city} from {price} round-trip ✈️ || Book by {day} for spring travel! Earn 2x bonus miles on qualifying routes. Limited seats available.",
            "Cozy mountain cabins picked just for you || Escape for the weekend. Explore top-rated cabins, villas, and lakeside stays near {city}.",
            "Unlock {pct}% off with Genius Deals this weekend || Save on top hotels in {city} and beyond. Book your next getaway today!",
            "Earn 75,000 bonus points with {brand} || Exclusive pre-selected offer! Spend $4,000 in your first 3 months to unlock your welcome bonus. Apply now.",
            "Spend $100, get $25 back at dining partners || Add this limited-time {brand} Offer to your card and earn statement credits through {day}.",
            "Ends tonight: Save up to {pct}% on winter gear 🔥 || View in browser. Our biggest seasonal clearance is almost over. Shop now!",
            "Fly to Europe from {price} — 48-hour fare sale || Grab low fares to {city} when you book by midnight. Terms apply.",
            "Exclusive cardmember offer: {pct}% cash back || Activate this reward in the {brand} app and earn cash back on travel and dining.",
            "Earn a {price} cash bonus with direct deposit || Open a {brand} Checking & Savings account and set up direct deposit to unlock your bonus. Terms apply.",
            "Open a new savings account and earn {price} bonus || Limited-time welcome bonus for new members. Apply online in minutes. Terms apply.",
            "3-Day Sale: One-way fares starting at {price}! || Book by {day} for spring getaways to {city}. Seats are limited — book now!",
            "Pre-approved offer: 0% intro APR for 15 months || Apply today for the {brand} card and earn {price} cash back after qualifying purchases.",
        ],
        "fr": [
            "Soldes d'hiver : envolez-vous dès {price} || Réservez avant dimanche pour profiter de nos meilleurs tarifs vers {city} et le monde.",
            "Offre exclusive : jusqu'à -{pct}% sur vos séjours || Profitez de nos ventes privées d'hôtels jusqu'à {day}.",
        ],
        "es": [
            "Hasta {pct}% de descuento en rebajas de invierno || Solo hasta el domingo. Envío gratis a partir de {price}. ¡Compra ahora!",
            "Vuela a {city} desde {price} || Reserva antes del {day} y acumula el doble de puntos.",
        ],
        "de": [
            "Nur heute: {pct}% Rabatt auf Winterjacken 🔥 || Jetzt shoppen und Code WINTER{pct} nutzen. Kostenloser Versand und Rückversand.",
            "Flüge nach {city} ab {price} || Nur für kurze Zeit: Sichern Sie sich günstige Tarife für den Frühling.",
        ],
        "nl": [
            "Tot {pct}% korting op {item} – alleen vandaag || Gratis verzending op alles. Bekijk alle aanbiedingen in de winkel.",
            "Weekenddeals naar {city} vanaf {price} || Boek voor zondag en profiteer van extra ledenkorting.",
        ],
        "ru": [
            "Скидки до {pct}% на технику — только {n} дня! || Успейте купить по лучшим ценам. Бесплатная доставка от {price}.",
            "Распродажа авиабилетов в {city} от {price} || Успейте забронировать до {day}.",
        ],
        "ja": [
            "期間限定セール 最大{pct}%OFF 本日最終日 || 冬物アイテムが特別価格。全品送料無料キャンペーン実施中！今すぐチェック。",
            "会員限定クーポン {pct}%OFF || {day}まで使える特別割引クーポンをお届けします。",
        ],
        "zh": [
            "年终大促全场低至5折，限时抢购！ || 满300减50优惠券等你领取，全场包邮，仅限今天。",
            "限时特惠：精选{item}直降{pct}% || 立即抢购，活动截止至{day}。",
        ],
        "ko": [
            "최대 {pct}% 할인 시즌 오프 세일 — 오늘 하루만 || 쿠폰 적용 시 추가 할인 + 전 상품 무료 배송! 지금 쇼핑하세요.",
            "회원 전용 특가 {pct}% 할인 || {day}까지 사용 가능한 특별 쿠폰을 받아가세요.",
        ],
        "ar": [
            "خصومات تصل إلى {pct}% – اليوم فقط || تسوّق الآن واحصل على شحن مجاني باستخدام رمز الخصم SAVE{pct}.",
            "عروض نهاية الموسم من {brand} || وفر حتى {pct}% على {item} لفترة محدودة.",
        ],
        "th": [
            "ลดสูงสุด {pct}% วันนี้วันเดียว พร้อมส่งฟรีทุกชิ้น || เก็บโค้ดส่วนลดพิเศษและช้อปเลยก่อนหมดเขตเที่ยงคืนนี้!",
            "โปรโมชันพิเศษจาก {brand} ลดแรง {pct}% || ช้อปเลยวันนี้รับส่วนลดเพิ่มทันที",
        ],
    },

    # =========================================================================
    # SOCIAL — LinkedIn, YouTube, Reddit, Discord, Strava, Twitch, Nextdoor, Duolingo
    # =========================================================================
    "social_rich": {
        "en": [
            "{name} wants to connect || Staff Engineer at {brand} · {n} mutual connections. Accept or ignore invitation on {app}.",
            "You have 1 new message from {name} || \"Hi! Great connecting with you! Wanted to share...\" Reply on {app}.",
            "u/{name} replied to your comment in r/{group} || \"Have you tried that approach? It worked well for us.\" View reply on {app}.",
            "{name} just uploaded a video || New video: \"Deep dive into {topic}\" Watch now on {app}.",
            "You have {n} unread messages in {group} || {name} mentioned you in #general: \"check out this pattern for {topic}.\"",
            "{name} mentioned you in a post || \"Huge shoutout for sharing this benchmark on {topic}!\" View post on {app}.",
            "{name} gave you kudos on Morning Run! || {name} and {n} others gave kudos on your 8 km run. View activity on {app}.",
            "{name} is live: Building {topic} || Watch live now on {app}. You're receiving this because you follow {name}.",
            "New post in Oakwood Neighborhood: {topic} || {n} neighbors replied to this post. Join the conversation on {app}.",
            "{name} nudged you to keep your Friend Streak alive! || Complete a lesson today so you and {name} don't lose your streak on {app}.",
            "{name} and {n} others liked your photo || See who liked your post and reply to {n} new comments on {app}.",
            "Congrats on your work anniversary! || {n} connections viewed your profile and endorsed you this week on {app}.",
        ],
        "es": [
            "{name} quiere conectar contigo || {n} contactos en común. Acepta o ignora la invitación en {app}.",
            "{name} acaba de subir un nuevo video || Mira el nuevo video sobre {topic} en {app}.",
        ],
        "de": [
            "{name} möchte sich mit Ihnen vernetzen || {n} gemeinsame Kontakte. Einladung auf {app} annehmen.",
            "{name} hat ein neues Video hochgeladen || Jetzt auf {app} ansehen: {topic}.",
        ],
        "fr": [
            "{name} souhaite rejoindre votre réseau || {n} relations en commun. Accepter l'invitation sur {app}.",
            "{name} vient de publier une vidéo || Regardez la nouvelle vidéo sur {topic} sur {app}.",
        ],
    },

    # =========================================================================
    # FORUMS — Google Groups, Mailman digests, [PATCH], Discourse, GitHub Discussions
    # =========================================================================
    "forums_rich": {
        "en": [
            "Re: [PATCH 2/{n}] {group}: avoid lock contention in {topic} || Looks clean overall, though the comment on line 412 is stale. On {day}, {name} wrote: > This patch splits...",
            "[{group} Forum] Summary || Popular topics this week: \"{topic}\" ({n}0 replies), \"Best practices\" (31 replies).",
            "{group} Digest, Vol 241, Issue {n} || Today's Topics: 1. Transition plan for {topic} ({name}) 2. Re: Build status.",
            "[{group}] {day} morning meetup route || Hi everyone, proposing we discuss {topic} this {day}. Reply to the list if you're in!",
            "[{group}] RFC draft discussion: {topic} || Opening a thread to gather feedback on the proposed design before finalizing.",
            "[{group}] [Support] Customizing email digest frequency || {name} posted in Support: \"You can change the default digest interval under Settings.\"",
            "Re: [{group}] {topic} (Discussion #{order}) || {name} replied to the discussion. You are receiving this because you are subscribed to this thread.",
            "Re: [{group}] {topic} || We got two quotes from local contractors. You received this message because you are subscribed to the Google Groups \"{group}\" group.",
            "{group} Digest, Vol 1042, Issue {n} || Topics in this digest: 1. {topic} ({name}) 2. Re: Configuration and setup notes.",
            "Re: Draft minutes from {group} session || Thanks for taking notes! One minor correction on the {topic} discussion.",
        ],
        "de": [
            "Re: [{group}] {topic} || Ich hatte das gleiche Problem. Am {day} schrieb {name}: > Hat jemand eine Lösung dafür?",
            "[{group}] Zusammenfassung der Woche || Beliebte Themen: {topic} ({n} Antworten). Antworten Sie auf die Liste.",
        ],
        "fr": [
            "Re: [{group}] {topic} || J'ai rencontré le même souci la semaine dernière. Le {day}, {name} a écrit : > Quelqu'un sait...",
            "[{group}] Résumé des discussions || Sujets populaires cette semaine : {topic} ({n} réponses).",
        ],
        "es": [
            "Re: [{group}] {topic} || Me pasó exactamente lo mismo. El {day}, {name} escribió: > ¿Alguien ha probado...?",
            "[{group}] Resumen de la semana || Temas populares: {topic} ({n} respuestas). Responde a la lista para participar.",
        ],
    },
}
