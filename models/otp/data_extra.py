"""Massive compositional generators for Veil OTP v3.

Every phrasing pool is split deterministically into disjoint train (half=0, 75%)
and held-out (half=1, 25%) slices, or combined (half=None) for the final model.
This lets us generate millions of distinct, realistic positive and adversarial
negative emails while keeping held-out evaluation strictly honest.
"""

import random
import string

import data_neg


def _slice(items, half):
    if half is None or len(items) < 4:
        return items
    cut = max(1, int(len(items) * 0.75))
    return items[:cut] if half == 0 else items[cut:]


def _pick(rng, items, half):
    pool = _slice(items, half)
    return pool[rng.randrange(len(pool))]


SERVICES_EXTRA = [
    "Google", "Microsoft", "Apple", "Amazon", "AWS", "GitHub", "GitLab",
    "Bitbucket", "Facebook", "Instagram", "X", "LinkedIn", "Slack", "Discord",
    "Dropbox", "PayPal", "Stripe", "Coinbase", "Binance", "Kraken", "Steam",
    "Epic Games", "Nintendo", "PlayStation", "Xbox", "Roblox", "Netflix",
    "Spotify", "Disney+", "Uber", "Lyft", "Airbnb", "Shopify", "Notion",
    "Figma", "Linear", "Loom", "Zoom", "Atlassian", "Okta", "Auth0", "Clerk",
    "Supabase", "Vercel", "Netlify", "Cloudflare", "DigitalOcean", "Heroku",
    "OpenAI", "Anthropic", "Claude", "ChatGPT", "Proton", "Fastmail", "Tuta",
    "1Password", "Bitwarden", "Tailscale", "Sentry", "Datadog", "Mercury",
    "Brex", "Ramp", "Revolut", "Wise", "N26", "Monzo", "Chase",
    "Bank of America", "Wells Fargo", "Citibank", "HSBC", "Barclays",
    "Capital One", "Amex", "Fidelity", "Schwab", "Vanguard", "Robinhood",
    "Venmo", "Cash App", "Zelle", "Payoneer", "Twitch", "Reddit", "Bluesky",
    "Adobe", "Canva", "DocuSign", "Duolingo", "eBay", "Etsy", "Walmart",
    "Walmart.com", "Target", "Best Buy", "Costco", "ID.me", "GOV.UK",
    "UPS", "USPS", "DHL On Demand Delivery", "FedEx", "Shop", "Buy Me a Coffee",
    "AliExpress", "GiftCash", "Nintendo Account", "Mojang", "HoYoverse",
    "Malwarebytes", "Ubiquiti", "Real-Debrid", "xAI", "Namecheap", "Twitch",
    "Acme", "Northwind", "Contoso", "Picacho", "Northstar", "Helios", "Cinder", "Kestrel",
]

NAMES_EXTRA = [
    "Alex", "Sam", "Jordan", "Taylor", "Morgan", "Chris", "Pat", "Robin",
    "Jamie", "Casey", "Ana", "Luis", "Mei", "Ravi", "Olga", "Kofi", "Yuki",
    "Julia", "Hannah", "Marcus", "Priya", "Elena", "David", "Sarah", "Ben",
    "Noah", "Liam", "Emma", "Sophia", "Mateo", "Lucas", "Chloe", "Zoe",
    "Aarav", "Kenji", "Sora", "Minji", "Nadia", "Tariq", "Freya", "Henrik",
]

HOTELS_TRAVEL = [
    "Airbnb", "Vrbo", "Booking.com", "Marriott", "Hilton", "Hyatt", "IHG",
    "Expedia", "Hotels.com", "Delta", "United", "American Airlines",
    "Southwest", "JetBlue", "Alaska Airlines", "Lufthansa", "Air France",
    "British Airways", "Iberia", "KLM", "Ryanair", "EasyJet", "Emirates",
    "Amtrak", "SNCF", "Deutsche Bahn", "Eurostar", "Hertz", "Avis",
    "Enterprise", "OpenTable", "Resy", "Eventbrite", "Ticketmaster", "StubHub",
]

STORES_BRANDS = [
    "Nike", "Adidas", "Uniqlo", "Zara", "Gap", "Sephora", "REI", "Patagonia",
    "IKEA", "Wayfair", "Best Buy", "Target", "Walmart", "Whole Foods",
    "Trader Joe's", "Starbucks", "Blue Bottle Coffee", "Chipotle", "Sweetgreen",
    "DoorDash", "Uber Eats", "Grubhub", "Instacart", "Deliveroo", "Glovo",
    "Amazon", "Etsy", "Shopify", "Nordstrom", "Macy's", "Apple Store",
    "Steam", "Bookshop", "Chewy", "Warby Parker", "Allbirds", "Everlane",
]

PROMO_WORDS = [
    "SAVE", "SPRING", "SUMMER", "FALL", "WINTER", "WELCOME", "VIP", "DEAL",
    "OFF", "SALE", "NEW", "PROMO", "FLASH", "BONUS", "FREE", "GIFT",
    "MEMBER", "EARLY", "EXTRA", "HELLO", "CHEERS", "SHOP", "TODAY", "LUCKY",
    "JULIA", "ALEX", "SAM", "FRIEND", "REFER", "SOMMER", "VERANO", "HIVER",
]

DEVICES = [
    "Chrome on macOS", "Firefox on Linux", "Safari on iOS", "Edge on Windows",
    "Chrome on Android", "Brave on Ubuntu", "Mobile App on iPhone",
    "Desktop Client on Windows 11", "Safari on iPadOS", "Web Browser",
]

CITIES_WORLD = [
    "San Francisco, CA", "New York, NY", "Austin, TX", "Seattle, WA",
    "Chicago, IL", "Boston, MA", "Denver, CO", "Phoenix, AZ", "Miami, FL",
    "London, UK", "Berlin, Germany", "Paris, France", "Madrid, Spain",
    "Tokyo, Japan", "Seoul, South Korea", "Singapore", "Toronto, Canada",
    "Sydney, Australia", "Amsterdam, Netherlands", "Dublin, Ireland",
    "Zürich, Switzerland", "Stockholm, Sweden", "Warsaw, Poland",
]

INTL_FOOTERS = [
    "Monzo Bank Ltd, Broadwalk House, 5 Appold Street, London EC2A 2AG, UK.",
    "Revolut Ltd, 7 Westferry Circus, Canary Wharf, London E14 4HD.",
    "Shopify Inc., 151 O'Connor Street, Ground Floor, Ottawa, ON K2P 2L8, Canada.",
    "Grab Holdings, 3 Media Close, Singapore 138498.",
    "Sea Limited, 1 Fusionopolis Place, Singapore 138522.",
    "Beispiel GmbH, Torstraße 120, 10119 Berlin, Germany. Abmelden.",
    "N26 Bank AG, Voltairestraße 8, 10179 Berlin.",
    "Mistral AI, 15 rue des Halles, 75001 Paris, France. Se désabonner.",
    "Qonto SAS, 18 rue de Navarin, 75009 Paris.",
    "Cabify España, Calle de Pradillo 42, 28002 Madrid, Spain.",
    "Adyen N.V., Simon Carmiggeltstraat 6-50, 1011 DJ Amsterdam, Netherlands.",
    "Klarna Bank AB, Sveavägen 46, 111 34 Stockholm, Sweden.",
    "Proton AG, Route de la Galaise 32, 1228 Plan-les-Ouates, Switzerland.",
    "Atlassian Pty Ltd, Level 6, 341 George Street, Sydney NSW 2000, Australia.",
    "Stripe Payments Europe, The One Building, 1 Grand Canal Street Lower, Dublin 2, D02 H210, Ireland.",
    "株式会社メルカリ 東京都港区六本木6-10-1 〒106-6118 配信停止",
    "楽天グループ株式会社 東京都世田谷区玉川1-14-1 郵便番号 158-0094",
    "北京字节跳动科技有限公司 北京市海淀区北三环西路43号 邮编 100086 退订",
    "네이버 주식회사 경기도 성남시 분당구 정자일로 95 우편번호 13561 구독 취소",
    "Nubank S.A., Rua Capote Valente 39, CEP 05409-000, São Paulo, Brazil.",
    "Allegro sp. z o.o., ul. Wierzbięcice 1B, 61-569 Poznań, Poland.",
]


def _digits(rng, n):
    return "".join(rng.choice(string.digits) for _ in range(n))


def _nonzero_num(rng, n):
    return rng.choice("123456789") + _digits(rng, n - 1)


def _alnum(rng, n):
    chars = string.ascii_uppercase + string.digits
    while True:
        s = "".join(rng.choice(chars) for _ in range(n))
        if any(c.isdigit() for c in s) and any(c.isalpha() for c in s):
            return s


_WORD_DIGIT_WORD_PROMOS = [
    "TIME2EAT", "EAT4FREE", "SAVE2DAY", "SHOP2WIN", "TRY4FREE",
    "FREE4YOU", "DEAL4ALL", "PLAY2WIN", "FOOD4YOU", "BACK2FUN",
    "GIFT4YOU", "CODE4YOU", "SHIP4FREE", "GET2SAVE", "LOVE2SHOP",
]


def _promo_code(rng):
    mode = rng.random()
    if mode < 0.40:
        w = rng.choice(PROMO_WORDS)
        suf = rng.choice([_digits(rng, 2), _digits(rng, 4), "2025", "2026", "10", "15", "20", "25", "30", "50"])
        cand = (w + suf)[:10]
        return cand
    if mode < 0.56:
        return rng.choice(_WORD_DIGIT_WORD_PROMOS)
    if mode < 0.74:
        return _digits(rng, rng.choice([5, 6, 6, 8]))
    if mode < 0.87:
        return _alnum(rng, rng.choice([6, 8]))
    return f"{_alnum(rng, 4)}-{_alnum(rng, 4)}"


def _dashed(rng, groups):
    chars = string.ascii_uppercase + string.digits
    while True:
        c = "-".join("".join(rng.choice(chars) for _ in range(n)) for n in groups)
        if any(ch.isdigit() for ch in c) and any(ch.isalpha() for ch in c):
            return c


def _any_footer(rng, svc):
    if rng.random() < 0.65:
        return data_neg.random_footer(rng, svc)
    return rng.choice(INTL_FOOTERS)


def _email_with_num(rng, domain):
    prefix = rng.choice(["noreply", "support", "verify", "security", "alerts", "reply", "hello", "no-reply", "auth"])
    sep = rng.choice(["-", "_", "."])
    return f"{prefix}{sep}{_digits(rng, rng.choice([4, 5, 6]))}@{domain}"


# =========================================================================
# 1. COMPOSITIONAL POSITIVE OTP GENERATOR (English + realistic providers)
# =========================================================================

_POS_SUBJ_NO_CODE = [
    "Your {svc} verification code",
    "{svc} security code",
    "Sign in to {svc}",
    "Your {svc} sign-in code",
    "Your {svc} login code",
    "Verify your {svc} email address",
    "Confirm your {svc} login",
    "One-time passcode for {svc}",
    "Two-factor authentication code",
    "[{svc}] Please verify your device",
    "{svc} — Verify your login",
    "Your {svc} Account Code",
    "{svc} account security code",
    "Login verification for {svc}",
    "Complete your {svc} sign-in",
    "Your temporary {svc} login code",
    "{svc} 2FA verification",
    "Your {svc} authentication code",
    "Confirm it's you on {svc}",
    "Password reset verification code",
    "3D Secure Verification",
    "Authorize your {svc} sign-in",
    "Verify Login Attempt",
    "{svc} Login Verification Code",
    "{svc} Account Security",
    "{svc} Delivery Account",
    "{svc} Shop Account",
    "Verification code",
    "Login code",
    "Sign-in code",
    "Security code",
    "{svc}",
    "",
    "Action required: verify your {svc} identity",
    "Your {svc} single-use code",
    "Verify your new {svc} login",
    "{svc} confirmation code",
    "One-time password for {svc}",
    "Check-in security code for {svc}",
    "[{svc}]Verification Code",
    "{svc} Login Request",
    "{svc} 2-Step Verification",
    "MFA Login Authentication",
    "{svc} Identity Verification",
    "DHL On Demand Delivery",
]

_POS_SUBJ_WITH_CODE = [
    "{code} is your {svc} verification code",
    "{code} is your {svc} login code",
    "{code} is your {svc} sign-in code",
    "{code} is your {svc} security code",
    "{code} is your {svc} authentication code",
    "Your {svc} code is {code}",
    "{svc} verification code: {code}",
    "{svc} confirmation code: {code}",
    "[{svc}] {code} is your verification code",
    "{svc}: {code} is your code",
    "Code: {code}",
    "{code} — {svc} login code",
    "{code} - Your {svc} verification code",
    "{code} – Your {svc} Verification Code",
    "{code}---Quick Login Verification Email",
    "{code} Your {svc} verification code",
    "{code} {svc} confirmation code",
    "{svc}: [{code}] is Your One-Time Passcode",
    "[{code}] {svc}: E-mail address verification",
    "[{code}] {svc}: Change of e-mail address",
    "{svc} email verification {code}",
    "Your authentication token is {code}",
    "Use {code} to set up recovery email",
    "Use {code} to get back into your account",
    "Use {code} to change your account",
    "{name}, here's your PIN {code}",
    "{name}, your pin is {code}. Please confirm your email address.",
    "Confirm Your Email. Code: {code}",
    "Confirm changes to your {svc} account with code: {code}",
    "Verify your {svc} account with code: {code}",
    "Verification code for deleting your {svc} account: {code}",
    "Sign in to {svc} with code: {code}",
    "{svc} password reset code {code}",
    "{svc} - Sign in attempt, is it you ? [{code}]",
    "{code} is your one-time passcode",
    "Your {svc} OTP is {code}",
    "{code}",
    "Verification code: {code}",
]

_POS_GREETINGS = [
    "Hi {name},\n\n",
    "Hello {name},\n\n",
    "Hey {name}!\n\n",
    "Dear {name},\n\n",
    "Hello,\n\n",
    "Hi there,\n\n",
    "Dear customer,\n\n",
    "Sign in to {svc}\n\n",
    "{svc} Account Security\n\n",
    "",
    "",
    "",
]

_POS_INTROS_INLINE = [
    "Your verification code is {wrapped}.",
    "Your {svc} sign-in code is {wrapped}.",
    "Use code {wrapped} to sign in to your {svc} account.",
    "Enter {wrapped} on the sign-in screen to continue.",
    "Your one-time passcode (OTP) is {wrapped}.",
    "Here is your login verification code: {wrapped}.",
    "Please enter the security code {wrapped} to verify your identity.",
    "Your two-factor authentication code is {wrapped}.",
    "To finish logging in to {svc}, enter {wrapped}.",
    "Your temporary {svc} login code is {wrapped}.",
    "Security code: {wrapped}",
    "Verification code: {wrapped}",
    "One-time code: {wrapped}",
    "Confirmation code: {wrapped} — enter it to finish signing in to {svc}.",
    "{wrapped} is your {svc} verification code.",
    "{wrapped} is the one-time code requested for your {svc} account.",
    "Use {wrapped} to confirm your email address for {svc}.",
    "To reset your {svc} password, enter verification code {wrapped}.",
    "To authorize your card payment of {amount} at {store}, enter one-time passcode {wrapped}.",
    "Use one-time security code {wrapped} to confirm your {svc} online banking login.",
    "Your single-use code for {svc} is: {wrapped}.",
    "Copy and paste this temporary code to log in: {wrapped}.",
    "Enter the following authentication code in your browser: {wrapped}.",
    "Here is the code you need to log in to {svc}: {wrapped}.",
    "Use {wrapped} to verify your {svc} delivery account email address.",
    "Utilice el código {wrapped} para verificar su correo electrónico de {svc}.",
    "Your authentication token is {wrapped}.",
    "Use {wrapped} to get back into your {svc} account.",
    "Use {wrapped} to set up your recovery email.",
    "Please use this passcode {wrapped} to verify your {svc} account email address.",
    "Por favor utilice el código {wrapped} para verificar su dirección de correo electrónico de la cuenta.",
    "You are strongly advised to change your password. 2-Step Verification Code: {wrapped} <p>Hello,</p><p>A 2-Step Verification code was requested for your {svc} account.</p>",
    "A code is required to complete your desired action. 2-Step Verification Code: {wrapped} Hello, a 2-Step Verification code was requested for your {svc} account.",
    "Personal Identification Number to use for verifying your identity. PIN: {wrapped}",
    "Use this code to authenticate your {svc} SSO login attempt: {wrapped}.",
    "Enter the verification code below to proceed with the identity verification process: {wrapped}.",
]

_POS_INTROS_OWNLINE = [
    "Enter this verification code to sign in to {svc}:",
    "Use the code below to finish signing in:",
    "Your {svc} verification code is:",
    "Copy and paste this temporary login code:",
    "We received a sign-in request for your {svc} account. Use the code below to sign in:",
    "To verify that this email address belongs to you, enter the code below on the verification page:",
    "Someone is trying to sign in to your {svc} account from a new device. If this is you, enter this code:",
    "Your one-time login code:",
    "Enter this code in the app to verify your identity:",
    "Here is the {svc} Guard code you need to login to your account:",
    "Your confirmation code is below — enter it in your open browser window to sign in:",
    "To complete two-step verification, type this code into the prompt:",
    "Use this one-time password (OTP) to authorize your {svc} transaction:",
    "Authentication code",
    "Verification code",
    "Your one-time code",
    "Security code",
    "Sign-in code",
    "Enter the following security code to continue to {svc}:",
    "Please enter the code below to reset your {svc} password:",
    "Enter the verification code below to proceed with the identity verification process.",
    "Use this code to authenticate your {svc} SSO login attempt.",
    "Your one-time passcode:",
    "2-Step Verification Code:",
]

_POS_EXPIRY = [
    "This code expires in {min} minutes.",
    "Valid for {min} minutes.",
    "It expires in {min} minutes and can only be used once.",
    "This code is only valid for the next {min} minutes.",
    "This code will stop working after {min} minutes.",
    "For your security, this code expires in {min} min.",
    "The code works once and expires soon.",
    "This code will expire three hours after this email was sent.",
    "Valid for 24 hours.",
    "",
    "",
]

_POS_WARNINGS = [
    "If you didn't request this code, you can safely ignore this email.",
    "Do not share this code with anyone.",
    "Never share this code with anyone, including {svc} staff.",
    "If this wasn't you, change your password right away.",
    "If you did not try to sign in, someone may have your password.",
    "For security, do not forward this message.",
    "Don't share this OTP with anyone.",
    "",
    "",
]

_POS_DUAL_LINK = [
    "Click the button below to sign in to {svc}:\nhttps://{domain}/auth/magic?token={url_id}\n\nOr enter this temporary login code:",
    "Sign in instantly with this link:\nhttps://{domain}/login/{url_id}\n\nOr copy and paste this one-time code:",
    "Click here to verify your email: https://{domain}/verify?uid={url_id}\n\nAlternatively, enter this verification code:",
    "You can click the sign-in button or type this verification code in your browser:",
]

_POS_META = [
    "Device: {device}\nLocation: {city_w}\nDate: {date}",
    "Request from {city_w} on {date}.\nIP address: 203.0.113.{ip}",
    "Account: {name}@{domain}\nDevice: {device}",
    "Card ending in {last4} · Amount: {amount} · Merchant: {store}",
    "Request ID: {req_id}\nDevice: {device}",
    "If you need help, call {phone}.",
    "Order #{ord_id} and other account details are unaffected.",
]


def _wrap_code(rng, c):
    if "\n" in c:
        return c
    r = rng.random()
    if r < 0.72:
        return c
    if r < 0.80:
        return f"[{c}]"
    if r < 0.86:
        return f"**{c}**"
    if r < 0.91:
        return f'"{c}"'
    if r < 0.96:
        return f"({c})"
    return f"<b>{c}</b>"


def gen_positive_compositional(rng, code_fn, half=None):
    """Generates a realistic compositional positive OTP email: (subject, body, code)."""
    svc = rng.choice(SERVICES_EXTRA)
    name = rng.choice(NAMES_EXTRA)
    domain = svc.lower().replace(" ", "").replace(".", "").replace("+", "plus") + ".example"
    store = rng.choice(STORES_BRANDS)
    mins = rng.choice(["5", "10", "15", "20", "30", "60"])
    amount = f"${rng.randint(10, 4999)}.{rng.randint(0, 99):02d}"
    date_s = f"{rng.choice([2024, 2025, 2026])}-{rng.randint(1, 12):02d}-{rng.randint(1, 28):02d}"
    phone_s = f"1-800-{_nonzero_num(rng, 3)}-{_nonzero_num(rng, 4)}"

    mode = rng.random()
    # 1. Terse/minimalist OTP (6%)
    if mode < 0.06:
        c = code_fn(rng, allow_newlines=False)
        if rng.random() < 0.5:
            subj = _pick(rng, ["Verification code", "Login code", "Sign-in code", "Security code", f"{svc} code", f"Your {svc} OTP"], half)
            body = c if rng.random() < 0.5 else f"{c}\n\nExpires in {mins} minutes."
        else:
            subj = c
            body = f"Enter this code to sign in to {svc}."
        return subj, body, c

    # 2. Dual magic-link + fallback OTP (14%)
    if mode < 0.20:
        c = code_fn(rng, allow_newlines=True)
        subj = _pick(rng, _POS_SUBJ_NO_CODE, half).format(svc=svc)
        greet = _pick(rng, _POS_GREETINGS, half).format(name=name, svc=svc)
        dual = _pick(rng, _POS_DUAL_LINK, half).format(svc=svc, domain=domain, url_id=_digits(rng, rng.choice([6, 7, 8])))
        exp = _pick(rng, _POS_EXPIRY, half).format(min=mins)
        warn = _pick(rng, _POS_WARNINGS, half).format(svc=svc)
        parts = [f"{greet}{dual}", c]
        tail = " ".join(p for p in (exp, warn) if p)
        if tail:
            parts.append(tail)
        if rng.random() < 0.75:
            parts.append(_any_footer(rng, svc))
        return subj, "\n\n".join(parts), c

    # 3. Own-line boxed/split OTP (45%)
    if mode < 0.65:
        put_in_subj = rng.random() < 0.22
        c = code_fn(rng, allow_newlines=(not put_in_subj))
        if put_in_subj:
            subj = _pick(rng, _POS_SUBJ_WITH_CODE, half).format(svc=svc, code=c, name=name)
        else:
            subj = _pick(rng, _POS_SUBJ_NO_CODE, half).format(svc=svc)
        greet = _pick(rng, _POS_GREETINGS, half).format(name=name, svc=svc)
        intro = _pick(rng, _POS_INTROS_OWNLINE, half).format(svc=svc)
        exp = _pick(rng, _POS_EXPIRY, half).format(min=mins)
        warn = _pick(rng, _POS_WARNINGS, half).format(svc=svc)
        sep = "\n\n" if rng.random() < 0.75 else "\n"
        body = f"{greet}{intro}{sep}{c}"
        tail = " ".join(p for p in (exp, warn) if p)
        if tail:
            body += "\n\n" + tail
        if rng.random() < 0.35:
            meta = _pick(rng, _POS_META, half).format(
                device=rng.choice(DEVICES), city_w=rng.choice(CITIES_WORLD),
                date=date_s, ip=rng.randint(1, 254), name=name.lower(),
                domain=domain, last4=_digits(rng, 4), amount=amount,
                store=store, req_id=_digits(rng, 6), phone=phone_s,
                ord_id=_digits(rng, 6),
            )
            body += "\n\n" + meta
        if rng.random() < 0.65:
            body += "\n\n" + _any_footer(rng, svc)
        if put_in_subj and rng.random() < 0.18:
            return subj, "", c
        return subj, body, c

    # 4. Inline OTP (35%)
    c = code_fn(rng, allow_newlines=False)
    put_in_subj = rng.random() < 0.28
    if put_in_subj:
        subj = _pick(rng, _POS_SUBJ_WITH_CODE, half).format(svc=svc, code=c, name=name)
    else:
        subj = _pick(rng, _POS_SUBJ_NO_CODE, half).format(svc=svc)
    greet = _pick(rng, _POS_GREETINGS, half).format(name=name, svc=svc)
    intro = _pick(rng, _POS_INTROS_INLINE, half).format(
        svc=svc, wrapped=_wrap_code(rng, c), amount=amount, store=store,
    )
    exp = _pick(rng, _POS_EXPIRY, half).format(min=mins)
    warn = _pick(rng, _POS_WARNINGS, half).format(svc=svc)
    mid = " ".join(p for p in (intro, exp, warn) if p)
    body = f"{greet}{mid}"
    if rng.random() < 0.35:
        meta = _pick(rng, _POS_META, half).format(
            device=rng.choice(DEVICES), city_w=rng.choice(CITIES_WORLD),
            date=date_s, ip=rng.randint(1, 254), name=name.lower(),
            domain=domain, last4=_digits(rng, 4), amount=amount,
            store=store, req_id=_digits(rng, 6), phone=phone_s,
            ord_id=_digits(rng, 6),
        )
        body += "\n\n" + meta
    if rng.random() < 0.60:
        body += "\n\n" + _any_footer(rng, svc)
    if put_in_subj and rng.random() < 0.22:
        return subj, "", c
    return subj, body, c


# =========================================================================
# 2. MASSIVE COMPOSITIONAL HARD-NEGATIVE GENERATORS
# =========================================================================

_TRAVEL_SUBJ = [
    "Reservation confirmed",
    "Your {brand} stay is confirmed!",
    "Booking confirmation — {brand}",
    "Your {brand} flight is confirmed",
    "Confirmation code {code} for your {brand} stay",
    "Confirmation code {code} for your hotel stay",
    "Flight {flight} confirmation",
    "Your {brand} itinerary",
    "Check-in is now open for {brand}",
    "Your {brand} ticket",
    "Restaurant reservation confirmed",
    "Appointment confirmation",
    "Verify your appointment",
    "Your {brand} car rental confirmation",
    "Ihre Buchungsbestätigung",
    "Votre billet {brand}",
    "Confirmation de réservation",
    "Confirmación de tu reserva",
    "ご予約確認",
    "예약 확인 안내",
]

_TRAVEL_BODY = [
    "Your {brand} stay in {city} is confirmed!\n\nConfirmation code\n{code}\n\nCheck-in: Friday, Mar {day}.",
    "Your {brand} reservation is confirmed!\n\nConfirmation code: {code}\nCheck-in: {date} at 3:00 PM.\nAddress: {addr}",
    "Confirmation code: {code}\nFlight {flight} from SFO to JFK on {date}.\nTerminal 2, Gate B{gate}.",
    "Confirmation number\n\n{code}\n\nFlight {flight} departs 8:15 AM. Seat 14C.",
    "Booking code: {code}\nHotel: {brand} Downtown, {addr}\n2 nights, Check-out: 11:00 AM.",
    "Party of 4 at Osteria Mozza on Friday.\nConfirmation #{code}\n{addr}",
    "Show this confirmation code at the door:\n\n{code}\n\nVenue: Civic Center, Hall {hall}.",
    "Please confirm your appointment on {date} at 10:00 AM.\nConfirmation code: {code}\nClinic Suite {suite}, {addr}",
    "Thank you for booking with {brand}. Reservation code: {code}. PNR: {pnr}.",
    "Buchungscode: {code}\nFlug {flight} am {date}.\n{footer}",
    "Code de confirmation : {code}\nTrain TGV {train} au départ de Paris.",
    "Code de réservation : {code}\nSéjour du {date}. {footer}",
    "Código de confirmación: {code}\nCheck-in: {day} de marzo. {footer}",
    "Código de reserva: {code}\nVuelo {flight}. {footer}",
    "予約確認コード：{code}\nチェックイン日：{date}",
    "예약번호: {code}\n체크인: {date}",
]


def gen_neg_travel_event(rng, half=None):
    brand = rng.choice(HOTELS_TRAVEL)
    city, st, z = data_neg.random_us_place(rng)
    addr = data_neg.random_us_addr(rng)
    code = rng.choice([
        _alnum(rng, 6), _alnum(rng, 8), _digits(rng, 6), _digits(rng, 7),
        f"{rng.choice(['IB', 'AF', 'LH', 'DL', 'UA', 'HM'])}{_digits(rng, 4)}",
    ])
    flight = f"{rng.choice(['DL', 'UA', 'AA', 'LH', 'AF', 'IB', 'BA', 'WN'])}{_nonzero_num(rng, 4)}"
    date_s = f"{rng.choice([2025, 2026])}-{rng.randint(1, 12):02d}-{rng.randint(1, 28):02d}"
    vals = dict(
        brand=brand, city=city, code=code, flight=flight, date=date_s,
        day=rng.randint(1, 28), addr=addr, gate=rng.randint(10, 99),
        hall=rng.randint(1, 9), suite=_nonzero_num(rng, 4),
        pnr=_alnum(rng, 6), train=_nonzero_num(rng, 4),
        footer=_any_footer(rng, brand),
    )
    subj = _pick(rng, _TRAVEL_SUBJ, half).format(**vals)
    if "{code}" in subj and rng.random() < 0.25:
        return subj, ""
    body = _pick(rng, _TRAVEL_BODY, half).format(**vals)
    if rng.random() < 0.4:
        body += "\n\n" + vals["footer"]
    return subj, body


_PROMO_SUBJ = [
    "Welcome! {pct}% off your first order",
    "Your exclusive code is ready",
    "Use code {code} for {pct}% off",
    "Your {pct}% off code",
    "Flash sale — {pct}% off!",
    "Get {pct}% off today",
    "Special offer from {store}",
    "You received a ${amt} gift card!",
    "Give ${amt}, get ${amt}",
    "You are invited to {svc}!",
    "Your {store} eGiftCard",
    "Your {store} Rewards",
    "{pct}% Rabatt für dich!",
    "Votre code promo -{pct}%",
    "Tu código de descuento",
    "限时优惠！",
    "クーポンをお届けします",
    "Скидка {pct}% по промокоду",
    "Free Delivery | Use Code: {code}",
    "Free Shipping | Use Code: {code}",
]

_PROMO_BODY = [
    "Enter code {code} at checkout to get {pct}% off your order. Valid for 24 hours!",
    "Free Delivery | Use Code: {code} on your next food order from {store}!",
    "Use the code below at checkout to save {pct}%:\n\n{code}\n\nValid through Friday.",
    "Use code {code} before midnight for {pct}% off everything.",
    "Apply code {code} at checkout. Offer valid for 24 hours.",
    "Use this code at checkout:\n\n{code}\n\nValid for the next 2 hours only!",
    "Use code {code} at checkout for ${amt} off your order!",
    "Share your personal code with friends:\n\n{code}\n\nWhen they sign up, you both earn ${amt}!",
    "Here is your invite code to join the waitlist:\n\n{code}\n\nShare it with a friend!",
    "You've been invited to {svc} beta! Invitation code: {code}.",
    "Redeem your code in the app:\n\n{code}\n\nEnjoy your ${amt} gift card!",
    "Card number: {card_num}\nAccess number: {code}\nRedeem in store or online at {store}.",
    "Scan your member code {card_num} at the register to earn stars!",
    "Loyalty code: {code}. Present at checkout for {pct}% savings.",
    "Nutze den Code {code} an der Kasse und spare {pct}% auf deine Bestellung.",
    "Utilisez le code {code} lors du paiement pour profiter de {pct}% de réduction.",
    "Usa el código {code} al pagar para ahorrar {pct}% en tu pedido.",
    "结账时输入优惠代码 {code} 立减{pct}%，24小时内有效。",
    "会計時にクーポンコード {code} を入力すると{pct}%オフになります。",
    "Введите промокод {code} при оформлении заказа для скидки {pct}%.",
]


def gen_neg_promo_invite(rng, half=None):
    store = rng.choice(STORES_BRANDS)
    svc = rng.choice(SERVICES_EXTRA)
    pct = rng.choice(["10", "15", "20", "25", "30", "40", "50"])
    amt = rng.choice(["10", "15", "20", "25", "50", "100"])
    code = rng.choice([
        _promo_code(rng), _promo_code(rng), _digits(rng, 6),
        _dashed(rng, (4, 4, 4)), f"BSKY-{_digits(rng, 4)}-{_digits(rng, 4)}",
    ])
    vals = dict(
        store=store, svc=svc, pct=pct, amt=amt, code=code,
        card_num=_digits(rng, 8),
    )
    subj = _pick(rng, _PROMO_SUBJ, half).format(**vals)
    if "{code}" in subj and rng.random() < 0.25:
        return subj, ""
    body = _pick(rng, _PROMO_BODY, half).format(**vals)
    if rng.random() < 0.55:
        body += "\n\n" + _any_footer(rng, store)
    return subj, body


_PHYS_SUBJ = [
    "Your Amazon Hub Locker pickup code",
    "Package ready for pickup",
    "DHL Packstation: Ihr Abholcode",
    "Check-in instructions for your stay",
    "Welcome to {hotel}",
    "Office Guest Wi-Fi",
    "Parking validation",
    "Your {delivery} delivery",
    "Join our weekly standup",
    "Microsoft Teams meeting invite",
    "Join {course} on Google Classroom",
    "Join our team trivia!",
    "Register your product",
    "Your {svc} license key",
    "Gate and building entry instructions",
    "Locker pickup ready",
]

_PHYS_BODY = [
    "Your package is ready for pickup at Locker Willow.\n\nPickup code: {code}\n\nPick up within 3 days.",
    "Your parcel arrived at the parcel locker. Enter pick-up code {code} on the locker screen.",
    "Ihr Paket liegt bereit.\n\nAbholcode: {code}\n\nPackstation 142, Berlin.",
    "Your room door code is {pin4}#. Building entry PIN: {pin4b}. Check-in starts at 3:00 PM.",
    "Airbnb keypad instructions: front gate code {pin4}, smart lock door code {code}.",
    "Your room is {room}. Wi-Fi passcode: {code}. Check-out is at 11:00 AM.",
    "Network: {svc}-Guest\nAccess code: {code}\nValid for 24 hours.",
    "Guest Wi-Fi password: {code}. Connect to SSID {svc}-Visitor.",
    "Enter validation code {code} at the exit kiosk. Valid for 3 hours.",
    "Garage parking code: {code}. Scan at the barrier when exiting.",
    "Give your driver PIN {pin4} when your food arrives from {delivery}.",
    "Zoom Meeting ID: {n3} {n4} {n4b}\n\nPasscode:\n{code}\n\nJoin at 10am.",
    "Meeting ID: {n3} {n3b} {n4}\nPasscode: {code}\nJoin on Microsoft Teams.",
    "Use class code {alnum6} to join {course} before Friday.",
    "Game PIN: {num7}\nStarts in 5 minutes on Kahoot!",
    "Use registration code {dashed8} on our website to activate your 2-year warranty.",
    "Product: {svc} Pro\nLicense key: {dashed12}\nOrder #{num8}.",
]


def gen_neg_physical_non_auth(rng, half=None):
    svc = rng.choice(SERVICES_EXTRA)
    hotel = rng.choice(["Marriott", "Hilton", "Hyatt", "Sheraton", "Westin", "Airbnb"])
    delivery = rng.choice(["Uber Eats", "DoorDash", "Grubhub", "Deliveroo"])
    course = f"{rng.choice(['CS', 'MATH', 'BIO', 'ECON', 'HIST'])}{rng.randint(101, 499)}"
    vals = dict(
        svc=svc, hotel=hotel, delivery=delivery, course=course,
        code=_digits(rng, rng.choice([4, 6, 6, 7])),
        pin4=_digits(rng, 4), pin4b=_digits(rng, 4),
        room=_nonzero_num(rng, 4), n3=_nonzero_num(rng, 3), n3b=_nonzero_num(rng, 3),
        n4=_nonzero_num(rng, 4), n4b=_nonzero_num(rng, 4),
        alnum6=_alnum(rng, 6), num7=_digits(rng, 7), num8=_digits(rng, 8),
        dashed8=_dashed(rng, (4, 4)), dashed12=_dashed(rng, (4, 4, 4)),
    )
    subj = _pick(rng, _PHYS_SUBJ, half).format(**vals)
    body = _pick(rng, _PHYS_BODY, half).format(**vals)
    if rng.random() < 0.45:
        body += "\n\n" + _any_footer(rng, svc)
    return subj, body


_AUTH_NO_CODE_SUBJ = [
    "Sign in to {svc}",
    "Your {svc} sign-in link",
    "Verify your email address",
    "Confirm your {svc} email address",
    "Reset your {svc} password",
    "New sign-in to your {svc} account",
    "New sign-in detected",
    "Two-factor authentication enabled",
    "Two-factor authentication updated",
    "Security alert: backup codes viewed",
    "Recovery codes saved",
    "Setting up 2FA on {svc}",
    "Verify your phone for 2FA",
    "Security alert: update required",
    "Two-factor authentication update {year}",
    "Sign-in alert for account {num6}",
    "Verify your text alerts",
    "[{svc}] New sign-in",
    "Your {svc} eSIM Activation Code for line ({area}) {p3}-{num4} is here",
    "CODE RED: {num5} needs you NOW.",
    "Reminder: Important changes to your PayPal account terms on 24 March, {year} Code: {num8} Votre Compte.",
    "Daily-Result: Statement from PayPal is available on 1 March {year} Code - {num8} Votre Compte.",
    "Anmelden bei {svc}",
    "Konto bestätigen",
    "Connexion à {svc}",
    "Inicia sesión en {svc}",
    "ログインリンクのお知らせ",
    "登录链接",
    "비밀번호 재설정 링크",
    "Сброс пароля {svc}",
]

_AUTH_NO_CODE_BODY = [
    "Click the button below to log in to {svc}. This link expires in {min} minutes.\n\nLog in to {svc}\n\nRequest ID: {num6}\n{footer}",
    "Click the magic link below to sign in to {svc}. Valid for {min} minutes.\n\nSign in: https://{domain}/magic?uid={num6}&t={year}\n\n{footer}",
    "Please click the link to verify your email.\n\nQuestions? Reply to {email_num}.\n\n{footer}",
    "Click the link below to verify your email address and activate your {svc} account.\n\nhttps://{domain}/verify/{num7}\n\n{footer}",
    "Click the button to verify your email address.\n\n{year}\n\n{footer}",
    "We noticed a new login to your {svc} account from {city_w} on {date}.\n\n{footer}",
    "Security alert: New login detected. Time: 03/14 10:22 EST Location: Arizona Device type: {dev_model} If this was you, you don't need to do anything.\n\n{footer}",
    "A new device has been used to sign in to this {svc} Account. Device: Android ({dev_model}) Browser: Chrome Date and time: {date} 8:13 a.m. Location: United States\n\n{footer}",
    "Your {svc} eSIM Activation Code for line ({area}) {p3}-{num4} is here. Open the app to install your eSIM.\n\n{footer}",
    "CODE RED: {num5} needs you NOW. DO NOT RESPOND. BLOCK THE NUMBER.",
    "Reminder: Important changes to your PayPal account terms on 24 March, {year} Code: {num8} Votre Compte.",
    "Daily-Result: Statement from PayPal is available on 1 March {year} Code - {num8} Votre Compte.",
    "We detected a new sign-in to your account from IP 2001:0db8:85a3:0000:0000:8a2e:0370:{hex4}.\n\n{footer}",
    "Your 2FA SMS number ending in {num4} was verified on your {svc} account.\n\n{footer}",
    "You downloaded 10 recovery codes on {date}. Account ID {num6}.\n\n{footer}",
    "Someone viewed your 2FA backup codes on {date}. Request ID: {num6}.\n\n{footer}",
    "Open your authenticator app and enter the 6-digit code shown on screen. Learn more: https://{domain}/articles/{num6}\n{footer}",
    "We sent a text message to +1 (415) 555-{num4}. Click here if you did not receive it.\n{footer}",
    "You are subscribed to SMS security alerts from short code {num5}. Reply STOP to cancel.",
    "CVE-{year}-{num5} affects authentication tokens. Upgrade immediately.",
    "Thanks, I clicked the link!\n\nOn Mar {day}, {year}, at 14:20, {svc} <{email_num}> wrote:\nClick here to sign in.",
    "Klicken Sie auf den Button, um sich anzumelden. Dieser Link ist {min} Minuten gültig.\n\nAnmelden\n\n{footer}",
    "Klicken Sie auf den Link, um Ihr Konto zu bestätigen.\n\n{footer}",
    "Cliquez sur le lien ci-dessous pour vous connecter. Valable {min} minutes.\n\nSe connecter\n\n{footer}",
    "Haz clic en el enlace para iniciar sesión. Caduca en {min} minutos.\n\n{footer}",
    "以下のボタンをクリックしてログインしてください。有効期限は{min}分です。\n\n{footer}",
    "请点击下方按钮登录您的账户，{min}分钟内有效。\n\n{footer}",
    "아래 버튼을 클릭하여 비밀번호를 재설정하세요 ({min}분 유효).\n\n{footer}",
    "Нажмите на кнопку ниже, чтобы войти в аккаунт {svc}. Ссылка действует {min} минут.\n\n{footer}",
]


def gen_neg_auth_no_code(rng, half=None):
    svc = rng.choice(SERVICES_EXTRA)
    domain = svc.lower().replace(" ", "").replace(".", "").replace("+", "plus") + ".example"
    year = str(rng.choice([2024, 2025, 2026]))
    date_s = f"{year}-{rng.randint(1, 12):02d}-{rng.randint(1, 28):02d}"
    vals = dict(
        svc=svc, domain=domain, year=year, date=date_s,
        min=rng.choice(["5", "10", "15", "30"]),
        area=rng.choice(["415", "212", "312", "206", "617", "303", "512"]),
        p3=_nonzero_num(rng, 3),
        num4=_digits(rng, 4), num5=_digits(rng, 5), num6=_digits(rng, 6), num7=_digits(rng, 7),
        num8=_digits(rng, 8),
        dev_model=rng.choice([f"SM-S{_digits(rng, 3)}B", f"SM-G{_digits(rng, 3)}U", f"SM-A{_digits(rng, 3)}W", f"XT{_digits(rng, 4)}-1"]),
        day=rng.randint(1, 28),
        hex4="".join(rng.choice("0123456789abcdef") for _ in range(4)),
        city_w=rng.choice(CITIES_WORLD),
        email_num=_email_with_num(rng, domain),
        footer=_any_footer(rng, svc),
    )
    subj = _pick(rng, _AUTH_NO_CODE_SUBJ, half).format(**vals)
    if rng.random() < 0.12 and any(c.isdigit() for c in subj):
        return subj, ""
    body = _pick(rng, _AUTH_NO_CODE_BODY, half).format(**vals)
    return subj, body


_FINANCE_POS_SUBJ = [
    "Receipt from {store}",
    "Payment approved at {store}",
    "Card payment declined",
    "Confirm your payment method",
    "Verify your bank transfer",
    "Wire transfer confirmed",
    "International wire instructions",
    "SEPA Transfer Receipt",
    "HMRC Tax Code Notice",
    "Claim confirmation",
    "Invoice ready",
    "Verify your invoice total",
    "Verify your deposit",
    "Thank you for your {store} purchase!",
    "Your receipt from {store} #{n4}-{n4b}",
    "Order confirmation",
    "USCIS Case Status Update",
    "Please DocuSign: NDA Agreement",
    "Подтверждение заказа",
    "ご注文確認",
]

_FINANCE_POS_BODY = [
    "Paid {amount} with Visa ending in {n4}.\nAuth code: {auth6}\nTerminal {n4b}.",
    "Amount: {amount}\nCard ending in {n4}\nApproval code: {auth6}\nDate: {date}",
    "Your card ending in {n4} was declined at {store} for {amount}. Error code: {err4}.",
    "We verified your Mastercard ending in {n4} for your account. No action needed.",
    "Please confirm the transfer details: Sort code {d2}-{d2b}-{d2c}, Account {n8}, Amount £{amt_int}.00.",
    "Your transfer of {amount} is complete.\nReference code: {n6}\nSWIFT: CHASUS33.",
    "Beneficiary account: {n8}\nRouting / ABA code: {n9}\nBranch code: {n4}\nVerify details before sending.",
    "Reference: {n6}\nBIC/SWIFT: DEUTDEFF\nAmount: {amt_int} EUR\nDate: {date}",
    "Your new tax code for 2026-27 is {tax_uk}. Please check your payslip.",
    "Your claim has been received.\nClaim code: {n6}\nPolicy #{n7}\nCall 1-800-555-0199 with questions.",
    "Amount due\n\n{amt_int}\n\nDue by March 31, {year}. Pay online.",
    "Please confirm the invoice amount of {amt_int} USD before we process your account.",
    "Your deposit of 0.5 ETH was confirmed at block {block}. Nonce {n4}.",
    "Confirmation Number: {n10}\nTotal: {amount}\n{footer}",
    "ORDER ID: {alnum8}\nDOCUMENT NO.: {n10}\nTotal: {amount}\n{footer}",
    "Amount paid: {amount}\nVisa - {n4}\nReceipt number: {n4}-{n4b}\n{footer}",
    "Thank you for your order!\n\nOrder number\n\n{n6}\n\nWe will email you when it ships.",
    "Receipt Number: IOE09{n5}\nWe verified your biometrics appointment for {date}.",
    "Sam sent you a document to review and sign. Envelope ID: {n8}.\n{footer}",
    "Код заказа: {n6}. Сумма: {amt_int} руб. Доставка завтра.",
    "確認番号：{n6}\n合計：¥{amt_int}\n発送予定日：{date}",
]


def gen_neg_finance_commerce(rng, half=None):
    store = rng.choice(STORES_BRANDS)
    year = str(rng.choice([2024, 2025, 2026]))
    date_s = f"{year}-{rng.randint(1, 12):02d}-{rng.randint(1, 28):02d}"
    amt_int = str(rng.randint(1000, 9999))
    vals = dict(
        store=store, year=year, date=date_s, amt_int=amt_int,
        amount=f"${rng.randint(5, 4999)}.{rng.randint(0, 99):02d}",
        n4=_digits(rng, 4), n4b=_digits(rng, 4), n5=_digits(rng, 5),
        n6=_digits(rng, 6), n7=_digits(rng, 7), n8=_digits(rng, 8),
        n9=_digits(rng, 9), n10=_digits(rng, 10),
        auth6="0" + _digits(rng, 5) if rng.random() < 0.5 else _digits(rng, 6),
        err4=str(rng.randint(1000, 9999)),
        d2=_digits(rng, 2), d2b=_digits(rng, 2), d2c=_digits(rng, 2),
        tax_uk=f"{rng.randint(1000, 1999)}L",
        block="19" + _digits(rng, 6),
        alnum8=_alnum(rng, 8),
        footer=_any_footer(rng, store),
    )
    subj = _pick(rng, _FINANCE_POS_SUBJ, half).format(**vals)
    body = _pick(rng, _FINANCE_POS_BODY, half).format(**vals)
    return subj, body


_DEV_TECH_SUBJ = [
    "[{org}/{repo}] Improve OTP model (#{n4})",
    "[{org}/{repo}] Verify login code expiry",
    "Verify 2FA flow (#{n4})",
    "Sign in failed on staging",
    "OAuth documentation",
    "Re: PR review",
    "Re: OTP test failure",
    "Security Weekly #{n4}",
    "How we rewrote our auth service in Rust",
    "CI Build #{n5} failed on {repo}",
    "Sentry Alert: AuthTimeoutError ({n4} events)",
    "Tracking code update for {repo}",
    "Re: [{tkt}] Deleting {svc} account",
    "[{tkt}] Deleting {svc} account",
    "[{repo}] [{task_id} Pin Groups] Task marked \"Closed\"",
    "[{repo}] [{task_id} Avatar Page features] Task marked \"Closed\"",
    "SanDisk Ultra {cap} microSDXC...",
    "Delivered: 2 \"SanDisk {cap} Extreme...\"",
    "Shipped: 2 \"SanDisk {cap} Extreme...\"",
    "Back In Stock! {cap} SanDisk Ultra microSD with SD Adapter",
    "\"Mating 10 pin power connector for {psu} PSU?\"",
    "USER123 Tweeted: new code {tweet_code}",
    "Codes on Game Wiki has been edited by {wiki_user}",
    "STREAMER is live: RTX {gpu} 4K Gaming",
    "7 Promising VS Code Extensions Introduced in {year}",
    "{name} posted: Roast my Lua code from {year}",
    "Your shipment is on the way {n12}",
]

_DEV_TECH_BODY = [
    "Updated verification code scoring and added 400000 training examples. All {n4} tests pass.",
    "Commit {hex8} fixes a race condition in OTP verification. Build {n5} passed.",
    "Login check failed against auth.internal:{port} after {ms}ms. PID {n5}.",
    "Exchange the authorization code for an access token on port {port}. Example: code={n6}.",
    "Hey {name}, can you check line {n4} in otp.rs? I think the verification code logic handles {n6} fine.",
    "The unit test failed on input {n6} because threshold was 0.50. Let us check build {n5}.",
    "How 6-digit verification codes work: TOTP rotates every 30 seconds across 1000000 possibilities.",
    "In {year} we migrated {n6} active sessions from JWT to opaque tokens with zero downtime. Read in app.\n{footer}",
    "Pipeline #{n5} failed on commit {hex8}. Job {n6} exited with status code {n4}. Test auth_otp_verify timed out after {ms} ms.",
    "Merged #{n4} into main. Verifies token expiry after {ms} seconds.\n{footer}",
    "Tracking code: {n8}\nEstimated delivery: Tuesday.\nConfirm your delivery address: {addr}.",
    "In the last hour, {n4} users hit error code {n4b} during login verification on {repo}.",
    "Re: [{tkt}] Deleting {svc} account. Your support ticket has been updated by our team.",
    "[{repo}] [{task_id} Pin Groups] Task marked \"Closed\" by {name}.",
    "Delivered: 2 \"SanDisk {cap} Extreme...\" Your Orders Your Account Buy Again Your package was delivered.",
    "Back In Stock! {cap} SanDisk Ultra microSD with SD Adapter | Shop now.",
    "Mating 10 pin power connector for {psu} PSU? Check the 24 pin motherboard cable.",
    "USER123 Tweeted: new code {tweet_code}. Reply or retweet on X.",
    "Codes on Game Wiki has been edited by {wiki_user}. View diff on Wiki.",
    "To {name} 548 Market St, Phoenix, AZ, US {zip} Ship date Mon 03/14/{year} Number of pieces 1 Total shipment weight 2 lbs.",
]


def gen_neg_dev_tech(rng, half=None):
    org = rng.choice(["pinaltech", "acme", "northwind", "vercel", "stripe", "octocat", "rust-lang"])
    repo = rng.choice(["picacho", "auth", "web", "api", "core", "mobile", "cli", "otp-service", "ProjectX"])
    svc = rng.choice(SERVICES_EXTRA)
    _, _, z = data_neg.random_us_place(rng)
    tkt = f"{rng.choice(['AB', 'CD', 'XY', 'NC'])}-{rng.choice(['ABC', 'DEF', 'XYZ', 'SUP'])}-{_digits(rng, 4)}"
    task_id = f"{rng.choice(['RU1', 'AB2', 'PR3', 'UI4'])}-T{rng.randint(10, 99)}"
    cap = rng.choice(["32GB", "64GB", "128GB", "256GB", "512GB", "16GB", "1080P", "512MB", "2400MHZ"])
    psu = f"{rng.choice(['COR', 'SEA', 'EVG', 'PSU'])}{_digits(rng, 2)}-{_digits(rng, 2)}{rng.choice(['AB', 'XY', 'ZX'])}"
    tweet_code = rng.choice([f"BONUS{_digits(rng, 4)}", f"UPDATE{_digits(rng, 4)}", f"FREE{_digits(rng, 4)}"])
    wiki_user = f"{rng.choice('ABCDEFGHJKLMNPQRSTUVWXYZ')}{_digits(rng, 5)}"
    vals = dict(
        org=org, repo=repo, svc=svc, name=rng.choice(NAMES_EXTRA),
        year=str(rng.choice([2024, 2025, 2026])),
        n4=_nonzero_num(rng, 4), n4b=_nonzero_num(rng, 4),
        n5=_nonzero_num(rng, 5), n6=_digits(rng, 6), n8=_digits(rng, 8), n12=_digits(rng, 12),
        port=rng.choice(["3000", "5432", "8080", "8443", "9090"]),
        ms=rng.choice(["1500", "3000", "3600", "5000"]),
        hex8="".join(rng.choice("0123456789abcdef") for _ in range(8)),
        addr=data_neg.random_us_addr(rng),
        zip=z, tkt=tkt, task_id=task_id, cap=cap, psu=psu,
        gpu=rng.choice(["3080", "3090", "4080", "4090", "5090"]),
        tweet_code=tweet_code, wiki_user=wiki_user,
        footer=_any_footer(rng, "GitHub"),
    )
    subj = _pick(rng, _DEV_TECH_SUBJ, half).format(**vals)
    if rng.random() < 0.25 and any(c.isdigit() for c in subj):
        return subj, ""
    body = _pick(rng, _DEV_TECH_BODY, half).format(**vals)
    return subj, body


_SPLIT_NEG_SUBJ = [
    "How did we do?",
    "Quick survey: rate your experience",
    "Your feedback matters",
    "Verify your sizes",
    "Weekly security quiz results",
    "Verify your schedule",
    "Monthly calendar",
    "Onboarding checklist",
    "Match results",
    "Lottery numbers",
    "Seat assignments",
]

_SPLIT_NEG_BODY = [
    "How likely are you to recommend {svc}?\n\n0 1 2 3 4 5 6 7 8 9 10\n\n0 = Not likely, 10 = Very likely\n\n{footer}",
    "How easy was it to sign in today? Pick a rating from 1 to 5:\n\n1 2 3 4 5\n\nThanks!\n\n{footer}",
    "Rate your experience (1 = poor, 7 = excellent):\n\n1 2 3 4 5 6 7\n\n{footer}",
    "Available slots:\n\n1 2 3 4 5 6\n\nReply to confirm.",
    "Select your shirt size:\n\n3 6 3 8 4 0\n\nReply with your pick.",
    "Your team scores across 6 rounds:\n\n{s6}\n\nGreat job!",
    "Team calendar:\nS M T W T F S\n1 2 3 4 5 6 7\n8 9 10 11 12 13 14",
    "Complete these steps to verify your account setup:\n\n1\n2\n3\n4\n5\n\nReach out to HR if you have questions.",
    "Final scores from today's quiz:\n\n9\n8\n7\n6\n5\n4\n\nCongrats!",
    "Quarter scores:\n\n{s6}\n\nNext match on {date}.",
    "Tonight's winning numbers were:\n\n{s6}\n\nCheck your ticket!",
    "Your group seats in Row A:\n\nA 1 B 2 C 3\n\nDoors open at 7:00 PM.",
]


def gen_neg_split_hard(rng, half=None):
    svc = rng.choice(SERVICES_EXTRA)
    s6 = " ".join(rng.choice(string.digits) for _ in range(6))
    date_s = f"2026-{rng.randint(1, 12):02d}-{rng.randint(1, 28):02d}"
    vals = dict(svc=svc, s6=s6, date=date_s, footer=_any_footer(rng, svc))
    subj = _pick(rng, _SPLIT_NEG_SUBJ, half).format(**vals)
    body = _pick(rng, _SPLIT_NEG_BODY, half).format(**vals)
    return subj, body


_SUBJ_ONLY_NEG = [
    "Update for zip code {zip}",
    "ZIP code {zip} service notice",
    "Confirmation code {alnum6} for your hotel stay",
    "Confirmation code {n6} for your flight",
    "Use code {promo} for {pct}% off",
    "Promo code {promo} for {pct}% off",
    "Sign-in alert for account {n6}",
    "Two-factor authentication update {year}",
    "Verify 2FA flow (#{n4})",
    "Your {year} security review is ready",
    "Verify your {year} tax return",
    "Quora Digest: {n4} ways to write better code",
    "Your order #{n6} has shipped",
    "Invoice #{n7} is ready",
    "Support ticket #{n6} updated",
    "Error code {n4} on server",
    "Flight {air}{n4} check-in open",
    "Statement for account ending in {n4}",
    "New homes in {city}, {state} {zip}",
    "Postal code {n5} delivery update",
    "Build #{n5} failed on {repo}",
    "Newsletter Issue #{n4}",
    "Meeting ID {n3} {n4} {n4b}",
    "CVE-{year}-{n5} security advisory",
    "Pickup code {n6} ready at locker",
    "Booking code {alnum6} confirmed",
    "Booking reference {alnum6}",
    "HMRC Tax Code {n4}L",
]


def gen_neg_subject_only(rng, half=None):
    city, st, z = data_neg.random_us_place(rng)
    vals = dict(
        zip=z, city=city, state=st,
        alnum6=_alnum(rng, 6), promo=_promo_code(rng),
        pct=rng.choice(["10", "15", "20", "25", "30"]),
        year=str(rng.choice([2024, 2025, 2026])),
        n3=_nonzero_num(rng, 3), n4=_nonzero_num(rng, 4), n4b=_nonzero_num(rng, 4),
        n5=_digits(rng, 5), n6=_digits(rng, 6), n7=_digits(rng, 7),
        air=rng.choice(["BA", "LH", "AF", "UA", "DL", "IB"]),
        repo=rng.choice(["app", "web", "auth", "api", "core"]),
    )
    return _pick(rng, _SUBJ_ONLY_NEG, half).format(**vals), ""


# Additional multilingual positive OTP templates (extra phrasings + 8 new languages:
# Estonian, Latvian, Lithuanian, Slovenian, Urdu, Tamil, Telugu, Marathi)
POSITIVE_EXTRA_LANGS = [
    # Estonian
    ("{svc} kinnituskood", "Sinu {svc} kinnituskood on {code}. Kood kehtib {min} minutit. Ära jaga seda koodi kellegagi.", ""),
    ("Sisselogimiskood", "Sisesta sisselogimiseks ühekordne kood: {code}", ""),
    # Latvian
    ("{svc} apstiprinājuma kods", "Tavs {svc} apstiprinājuma kods ir {code}. Kods ir derīgs {min} minūtes.", ""),
    ("Pieslēgšanās kods", "Lai pieslēgtos, ievadiet vienreizējo kodu: {code}", ""),
    # Lithuanian
    ("{svc} patvirtinimo kodas", "Jūsų {svc} patvirtinimo kodas yra {code}. Kodas galioja {min} min.", ""),
    ("Prisijungimo kodas", "Norėdami prisijungti, įveskite vienkartinį kodą: {code}", ""),
    # Slovenian
    ("{svc} potrditvena koda", "Vaša potrditvena koda za {svc} je {code}. Koda velja {min} minut.", ""),
    ("Koda za prijavo", "Za prijavo vnesite enkratno kodo: {code}", ""),
    # Urdu
    ("{svc} تصدیقی کوڈ", "آپ کا {svc} تصدیقی کوڈ {code} ہے۔ یہ کوڈ {min} منٹ تک کارآمد ہے۔", "persian"),
    ("لاگ ان کوڈ", "اپنے اکاؤنٹ میں لاگ ان کرنے کے لیے یہ کوڈ درج کریں: {code}", ""),
    # Tamil
    ("{svc} சரிபார்ப்பு குறியீடு", "உங்கள் {svc} சரிபார்ப்பு குறியீடு {code}. இது {min} நிமிடங்களுக்கு செல்லுபடியாகும்.", ""),
    ("உள்நுழைவு OTP", "உள்நுழைய உங்கள் ஒருமுறை கடவுச்சொல் {code} ஆகும்.", ""),
    # Telugu
    ("{svc} ధృవీకరణ కోడ్", "మీ {svc} ధృవీకరణ కోడ్ {code}. ఇది {min} నిమిషాల పాటు చెల్లుబాటు అవుతుంది.", ""),
    ("లాగిన్ OTP", "లాగిన్ అవ్వడానికి మీ వన్-టైమ్ కోడ్ {code} ను నమోదు చేయండి.", ""),
    # Marathi
    ("{svc} पडताळणी कोड", "तुमचा {svc} पडताळणी कोड {code} आहे. हा कोड {min} मिनिटांसाठी वैध आहे.", "deva"),
    ("लॉगिन ओटीपी", "लॉगिन करण्यासाठी हा एक-वेळचा कोड प्रविष्ट करा: {code}", "deva"),
    # More rich multilingual variants (own-line boxed codes with footers!)
    ("Votre code de connexion {svc}", "Bonjour {name},\n\nSaisissez le code ci-dessous pour vous connecter :\n\n{code}\n\nCe code expire dans {min} minutes.\n\n{footer}", ""),
    ("Ihr {svc}-Anmeldecode", "Hallo {name},\n\nGeben Sie diesen Code ein, um sich anzumelden:\n\n{code}\n\nDer Code ist {min} Minuten gültig.\n\n{footer}", ""),
    ("Tu código de verificación de {svc}", "Hola {name},\n\nIntroduce este código para continuar:\n\n{code}\n\nCaduca en {min} minutos.\n\n{footer}", ""),
    ("Código de verificação {svc}", "Olá {name},\n\nUse o código abaixo para entrar na sua conta:\n\n{code}\n\nVálido por {min} minutos.\n\n{footer}", ""),
    ("Il tuo codice di verifica {svc}", "Ciao {name},\n\nInserisci questo codice per accedere:\n\n{code}\n\nScade tra {min} minuti.\n\n{footer}", ""),
    ("Je inlogcode voor {svc}", "Hoi {name},\n\nVoer deze code in om in te loggen:\n\n{code}\n\nGeldig voor {min} minuten.\n\n{footer}", ""),
    ("{svc} 確認コード", "{name}様\n\n以下の確認コードを入力してログインを完了してください。\n\n{code}\n\n有効期限は{min}分です。\n\n{footer}", "fullwidth"),
    ("{svc} 登录验证码", "您好 {name}，\n\n请输入以下一次性验证码完成登录：\n\n{code}\n\n{min}分钟内有效，请勿泄露。\n\n{footer}", "fullwidth"),
    ("{svc} 로그인 인증코드", "안녕하세요 {name}님,\n\n아래 인증번호를 입력해 로그인을 완료하세요:\n\n{code}\n\n{min}분 후 만료됩니다.\n\n{footer}", ""),
    ("Код для входа в {svc}", "Здравствуйте, {name}!\n\nВведите одноразовый код для входа:\n\n{code}\n\nКод действителен {min} минут.\n\n{footer}", ""),
    ("رمز التحقق الخاص بك", "مرحباً {name}،\n\nأدخل هذا الرمز لتسجيل الدخول:\n\n{code}\n\nصالح لمدة {min} دقائق.", "arab"),
    ("{svc} giriş doğrulama kodu", "Merhaba {name},\n\nGiriş yapmak için aşağıdaki kodu girin:\n\n{code}\n\n{min} dakika geçerlidir.", ""),
    ("Twój kod logowania {svc}", "Cześć {name},\n\nWpisz ten kod, aby się zalogować:\n\n{code}\n\nWażny przez {min} minut.", ""),
    ("Din inloggningskod för {svc}", "Hej {name},\n\nAnge koden nedan för att logga in:\n\n{code}\n\nGiltig i {min} minuter.", ""),
]
