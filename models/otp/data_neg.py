"""Expanded negative mail generators and templates for Veil OTP v2.

Covers the real-world non-OTP mail that trips up naive detectors:
- Quora Digest and Q&A digests (questions mentioning code/security/passwords,
  views, upvotes, years, and US ZIP code footers)
- Newsletters, Substack, Medium, Reddit, Hacker News, LinkedIn digests
- Auth and security emails WITHOUT a code (magic links, verify-email links,
  password-reset links, 2FA-enabled notices, login alerts with footer ZIPs,
  copyright years, URL IDs, and IP addresses)
- Explicit ZIP / postal / area / error / status / promo / reference codes
- Developer / GitHub / CI / monitoring mail mentioning auth/login/code
- Surveys / NPS ratings / calendars / numbered lists (hard negatives for the
  single-character split-code scanner)
- Multilingual non-OTP digests, footers, addresses, and transactional mail
"""

import string

US_PLACES = [
    ("Mountain View", "CA", "94041"), ("Mountain View", "CA", "94043"),
    ("San Francisco", "CA", "94104"), ("San Francisco", "CA", "94105"),
    ("San Francisco", "CA", "94107"), ("San Francisco", "CA", "94110"),
    ("Palo Alto", "CA", "94301"), ("Menlo Park", "CA", "94025"),
    ("Cupertino", "CA", "95014"), ("San Jose", "CA", "95113"),
    ("Sunnyvale", "CA", "94085"), ("Redwood City", "CA", "94063"),
    ("Los Angeles", "CA", "90012"), ("Beverly Hills", "CA", "90210"),
    ("San Diego", "CA", "92101"), ("Oakland", "CA", "94612"),
    ("New York", "NY", "10001"), ("New York", "NY", "10010"),
    ("New York", "NY", "10017"), ("New York", "NY", "10271"),
    ("Brooklyn", "NY", "11201"), ("Buffalo", "NY", "14202"),
    ("Phoenix", "AZ", "85001"), ("Phoenix", "AZ", "85004"),
    ("Queen Creek", "AZ", "85140"), ("Mesa", "AZ", "85201"),
    ("Tucson", "AZ", "85701"), ("Scottsdale", "AZ", "85251"),
    ("Austin", "TX", "78701"), ("Dallas", "TX", "75201"),
    ("Houston", "TX", "77002"), ("San Antonio", "TX", "78205"),
    ("Seattle", "WA", "98101"), ("Seattle", "WA", "98109"),
    ("Redmond", "WA", "98052"), ("Bellevue", "WA", "98004"),
    ("Chicago", "IL", "60601"), ("Springfield", "IL", "62701"),
    ("Boston", "MA", "02110"), ("Cambridge", "MA", "02139"),
    ("Miami", "FL", "33101"), ("Orlando", "FL", "32801"),
    ("Tampa", "FL", "33602"), ("Jacksonville", "FL", "32202"),
    ("Denver", "CO", "80202"), ("Boulder", "CO", "80302"),
    ("Atlanta", "GA", "30303"), ("Charlotte", "NC", "28202"),
    ("Raleigh", "NC", "27601"), ("Philadelphia", "PA", "19102"),
    ("Pittsburgh", "PA", "15222"), ("Detroit", "MI", "48226"),
    ("Minneapolis", "MN", "55401"), ("Columbus", "OH", "43215"),
    ("Cleveland", "OH", "44114"), ("Portland", "OR", "97201"),
    ("Las Vegas", "NV", "89101"), ("Salt Lake City", "UT", "84101"),
    ("Nashville", "TN", "37201"), ("Indianapolis", "IN", "46204"),
    ("Newark", "NJ", "07102"), ("Jersey City", "NJ", "07302"),
    ("Arlington", "VA", "22201"), ("Richmond", "VA", "23219"),
    ("Baltimore", "MD", "21201"), ("Washington", "DC", "20001"),
    ("Hartford", "CT", "06103"), ("New Haven", "CT", "06511"),
    ("New Orleans", "LA", "70112"), ("Kansas City", "MO", "64106"),
    ("St. Louis", "MO", "63101"), ("Milwaukee", "WI", "53202"),
    ("Oklahoma City", "OK", "73102"), ("Omaha", "NE", "68102"),
    ("Albuquerque", "NM", "87102"), ("Boise", "ID", "83702"),
    ("Honolulu", "HI", "96813"), ("Anchorage", "AK", "99501"),
    ("Portland", "ME", "04101"), ("Burlington", "VT", "05401"),
    ("Wilmington", "DE", "19801"), ("Birmingham", "AL", "35203"),
    ("Little Rock", "AR", "72201"), ("Des Moines", "IA", "50309"),
    ("Wichita", "KS", "67202"), ("Louisville", "KY", "40202"),
    ("Jackson", "MS", "39201"), ("Billings", "MT", "59101"),
    ("Fargo", "ND", "58102"), ("Manchester", "NH", "03101"),
    ("Providence", "RI", "02903"), ("Charleston", "SC", "29401"),
    ("Sioux Falls", "SD", "57104"), ("Charleston", "WV", "25301"),
    ("Cheyenne", "WY", "82001"), ("San Juan", "PR", "00901"),
]

US_STREETS = [
    "605 Castro Street", "605 Castro St", "548 Market Street", "548 Market St, PMB 72296",
    "1600 Amphitheatre Parkway", "1 Infinite Loop", "88 Colin P Kelly Jr St",
    "2300 Harrison Street", "303 2nd Street, South Tower, 5th Floor",
    "444 De Haro Street", "101 Townsend St", "410 Terry Ave N",
    "120 Broadway", "450 Lexington Ave", "22 W 21st St", "1355 Market Street, Suite 900",
    "100 Main St", "742 Evergreen Terrace", "500 Oracle Pkwy", "3500 Deer Creek Road",
    "1 Hacker Way", "1950 University Ave", "200 Park Ave, Floor 14",
    "700 N Clark St, Ste 1200", "400 Congress Ave", "1100 Peachtree St NE",
    "PO Box 48291", "P.O. Box 12045", "Suite 4200, 1500 Blake St",
    "2800 Sand Hill Rd", "10500 N De Anza Blvd", "1400 Mission St",
]

INTL_ADDRESSES = [
    "Friedrichstraße 120, 10117 Berlin, Germany",
    "Alexanderplatz 4, PLZ 10178 Berlin",
    "25 Rue de la Paix, 75002 Paris, France",
    "10 Avenue des Champs-Élysées, 75008 Paris",
    "Calle Gran Vía 42, 28013 Madrid, Spain",
    "Via Monte Napoleone 8, 20121 Milano, Italy",
    "Herengracht 420, 1017 BZ Amsterdam, Netherlands",
    "10 Finsbury Square, London EC2A 1AF, UK",
    "Dublin 2, D02 X285, Ireland",
    "200 Bay Street, Toronto, ON M5J 2J1, Canada",
    "東京都渋谷区道玄坂1-2-3 〒150-0043",
    "東京都千代田区丸の内1-1-1 郵便番号 1000005",
    "北京市海淀区中关村大街1号 邮编 100080",
    "서울특별시 강남구 테헤란로 152 (우편번호 06236)",
    "Av. Paulista 1578, CEP 01310-200, São Paulo",
    "Connaught Place, New Delhi 110001, India",
    "200 George St, Sydney NSW 2000, Australia",
    "ul. Marszałkowska 84, 00-514 Warszawa, Poland",
    "Kungsgatan 44, 111 35 Stockholm, Sweden",
    "Bahnhofstrasse 42, 8001 Zürich, Switzerland",
    "ул. Тверская 12, Москва, 125009",
]


def random_us_place(rng):
    city, st, base_zip = rng.choice(US_PLACES)
    if rng.random() < 0.5:
        # Perturb ZIP within the same leading digit so the model sees all 5-digit ZIPs
        z = base_zip[0] + "".join(rng.choice(string.digits) for _ in range(4))
    else:
        z = base_zip
    return city, st, z


def random_us_addr(rng):
    city, st, z = random_us_place(rng)
    street = rng.choice(US_STREETS)
    return rng.choice([
        f"{street}, {city}, {st} {z}",
        f"{street}\n{city}, {st} {z}",
        f"{city}, {st} {z}",
        f"{street}, {city}, {st} {z}, USA",
        f"{street}, {city} {st} {z}",
    ])


def random_footer(rng, svc):
    year = rng.choice([2023, 2024, 2025, 2026])
    addr = random_us_addr(rng) if rng.random() < 0.8 else rng.choice(INTL_ADDRESSES)
    return rng.choice([
        f"This email was sent by {svc} ({addr}). If you don't want to receive this type of email in the future, please unsubscribe.",
        f"Sent by {svc}, {addr}\nUnsubscribe | Manage preferences | Privacy Policy",
        f"© {year} {svc}, Inc.\n{addr}\nUnsubscribe",
        f"© {year} {svc}. All rights reserved. {addr}",
        f"{svc}, Inc. · {addr}\nYou are receiving this email because you signed up for {svc}. Unsubscribe.",
        f"{svc}\n{addr}\nUpdate email preferences · Privacy · Terms",
    ])


QUORA_QUESTIONS = [
    ("Why do programmers write so much boilerplate code?",
     "In modern software design, sharing code across teams requires careful verification and clean access patterns. Most codebases grow past {count} lines within {year_span}."),
    ("What is the best way to secure your online accounts?",
     "Use a password manager and enable two-factor authentication whenever possible. Never share your master password or recovery code with anyone, even if they ask to verify your identity."),
    ("Can someone hack a 2FA verification code sent by email or SMS?",
     "Security researchers found that SIM swapping and phishing attacks target one-time passcodes. Using a hardware security key or authenticator app protects your login much better."),
    ("Why do some websites require an 8-digit passcode instead of 6 digits?",
     "Longer verification codes reduce brute-force attacks. A 6-digit code has 1000000 combinations, whereas 8 digits offers 100x more security during a 10 minute expiry window."),
    ("Why is zip code {zip} so famous in pop culture?",
     "The postal code {zip} became iconic in the 1990s television era. Today homes in zip code {zip} average over ${price} and attract thousands of visitors every year."),
    ("Should I learn Python or Rust in {year}?",
     "Both languages have thriving ecosystems in {year}. Rust crossed {count} crates and Python remains dominant for data science and scripting."),
    ("How did the {hist_year} financial crisis really start?",
     "Economists still debate the triggers of the {hist_year} downturn. Over {count} institutions had to verify their balance sheets and cut lending."),
    ("Can you live comfortably on ${salary} a year in {city}?",
     "If you share rent and follow a disciplined budget in {city}, ${salary} is workable in {year}, though housing in zip code {zip} has climbed rapidly."),
    ("What is something most people don't know about {year}?",
     "Here is a quick breakdown of what changed globally in {year}, with {count} verified data points from public records."),
    ("How do banks verify international wire transfers?",
     "Banks use a SWIFT code, routing number, and multi-step security verification to confirm transfers above ${price}."),
    ("What is the cleanest piece of source code you have ever read?",
     "Good source code reads like prose. In a {count}-line C compiler written in {hist_year}, every function fits on one screen."),
    ("How do I get my verification badge on social media?",
     "Platforms check account authenticity and require you to confirm your identity and enable two-factor login before approving a badge."),
    ("Why did the Roman Empire last until {hist_year} in the East?",
     "In {count} words or less: strong administration, trade routes, and fortified walls kept Constantinople standing for over 1000 years."),
    ("What happened at {street} in {hist_year}?",
     "Historical archives from {hist_year} show that the building at {street} hosted over {count} guests during its opening week."),
    ("Is a {count}-calorie diet safe for weight loss?",
     "Nutritionists generally recommend consulting a doctor before dropping below {count} calories per day, especially if you exercise regularly."),
    ("What are the best open-source tools released in {year}?",
     "Developers shared thousands of repositories this year. These {small} projects earned over {count} stars on GitHub in just a few weeks."),
    ("How do postal codes and ZIP codes actually work?",
     "In the US, a 5-digit ZIP code like {zip} identifies a regional post office. The first digit denotes a group of states, and the last two digits pinpoint the local delivery area."),
    ("Why do software builds fail with error code {err}?",
     "Error code {err} usually means a timeout or invalid configuration token during authentication. Check port {port} and verify your environment variables."),
    ("What is it like moving to {city}, {state} {zip}?",
     "Living in {city} ({state} {zip}) offers great weather and lower taxes, though summer temperatures often stay above 100 degrees."),
    ("How much does it cost to build a {count} sq ft house in {year}?",
     "Construction costs in {year} average $200 per square foot, putting a {count} sq ft build around ${salary} before land and permits."),
]

QUORA_AUTHORS = [
    "Alex Chen", "Maria Lopez", "David Kim", "Sarah Jenkins", "Raj Patel",
    "Hannah Brooks", "Tomás Rivera", "Emily Zhang", "Marcus Grant", "Elena Novak",
    "Chris Walker", "Priya Nair", "Ben Taylor", "Claire Martin", "Samira Ali",
]


def quora_digest(rng):
    """Compositional Quora Digest email with realistic Q&As, counts, years, and ZIP footer."""
    n_items = rng.randint(2, 4)
    chosen = rng.sample(QUORA_QUESTIONS, n_items)
    first_q = ""
    blocks = []
    for idx, (q_tmpl, a_tmpl) in enumerate(chosen):
        city, state, z = random_us_place(rng)
        year = rng.choice([2022, 2023, 2024, 2025, 2026])
        hist_year = rng.choice([1969, 1984, 1995, 1998, 2001, 2008, 2012, 2016, 2019, 1453])
        count = rng.choice([
            str(rng.randint(10, 99) * 100),
            str(rng.randint(10, 99) * 1000),
            str(rng.randint(1050, 98500)),
        ])
        views = rng.choice([
            str(rng.randint(12, 950) * 100),
            str(rng.randint(1100, 89000)),
        ])
        upvotes = rng.choice([
            str(rng.randint(10, 95) * 100),
            str(rng.randint(1050, 9800)),
        ])
        salary = str(rng.randint(45, 250) * 1000)
        price = str(rng.randint(12, 95) * 100)
        err = str(rng.randint(1000, 9999))
        port = rng.choice(["3000", "5432", "8080", "8443", "9090"])
        vals = dict(
            zip=z, year=year, hist_year=hist_year, count=count, salary=salary,
            price=price, city=city, state=state, street=rng.choice(US_STREETS),
            err=err, port=port, small=rng.choice(["5", "7", "10", "12"]),
            year_span=rng.choice(["2 years", "3 years", "5 years"]),
        )
        q = q_tmpl.format(**vals)
        a = a_tmpl.format(**vals)
        if idx == 0:
            first_q = q
        author = rng.choice(QUORA_AUTHORS)
        meta = rng.choice([
            f"Answered by {author} · {year}",
            f"Answered by {author} · Updated {year}",
            f"{author} · {rng.choice([3, 5, 8])} min read",
            f"Answered by {author}",
        ])
        stats = rng.choice([
            f"{views} views · {upvotes} upvotes · Share",
            f"{views} views · {upvotes} upvotes",
            f"{upvotes} upvotes · Share · Read more on Quora",
            f"{views} views · Read more in Quora",
            f"{upvotes} upvotes",
        ])
        blocks.append(f"{q}\n{meta}\n{a}\n{stats}")

    name = rng.choice(["Sam", "Alex", "Julia", "Jordan", "Chris", "Taylor", "Morgan"])
    subject = rng.choice([
        f"Quora Digest: {first_q}",
        f"{first_q} - Quora Digest",
        f"{name}'s Digest: {first_q}",
        f"10+ answers to \"{first_q}\" - Quora Digest",
        "Quora Digest",
        f"Quora Digest · Top stories for you",
        f"Your Daily Digest: {first_q}",
    ])
    header = rng.choice(["Quora Digest\n\nTop stories for you\n\n", "Quora Digest\n\n", "Your Daily Digest\n\n", ""])
    quora_footer = rng.choice([
        "This email was sent by Quora (605 Castro Street, Mountain View, CA 94041). If you don't want to receive this type of email in the future, please unsubscribe.",
        "Quora, Inc. 605 Castro St, Mountain View, CA 94041\nUnsubscribe | Manage preferences",
        "Sent by Quora, 605 Castro Street, Mountain View, CA 94041.\nUnsubscribe",
        random_footer(rng, "Quora"),
    ])
    body = header + "\n\n".join(blocks) + "\n\n" + quora_footer
    return subject, body


NEWSLETTER_PUBS = [
    "Morning Brew", "TLDR Tech", "Substack", "Medium Daily Digest", "The Hustle",
    "Hacker News Digest", "Reddit Digest", "Stack Overflow Digest", "LinkedIn Newsletter",
    "Pragmatic Engineer", "Stratechery", "Product Hunt Daily", "GitHub Explore",
    "ByteByteGo", "The Vergecast", "Ars Technica", "MIT Technology Review",
]


def newsletter_digest(rng):
    """Compositional newsletter/Substack/Medium/Reddit digest with stats, years, code talk, and ZIP footer."""
    pub = rng.choice(NEWSLETTER_PUBS)
    year = rng.choice([2024, 2025, 2026])
    n1 = rng.choice([str(rng.randint(10, 99) * 100), str(rng.randint(10, 95) * 1000), str(rng.randint(1024, 98765))])
    n2 = rng.choice([str(rng.randint(10, 99) * 100), str(rng.randint(1200, 48000))])
    n3 = str(rng.randint(1000, 9999))
    city, state, z = random_us_place(rng)
    snippets = [
        f"In {year}, over {n1} developers switched to open-source code editors and verified builds in under 5 minutes.",
        f"Stocks climbed {n2} points while startups raised ${n1} in early-stage funding. Read more ({rng.choice([4, 5, 7])} min read).",
        f"Security teams reviewed {n1} login events and urged users to enable passkeys and two-factor authentication.",
        f"A {n2}-line patch fixed a critical verification bug. {n1} upvotes · {n3} comments · Share.",
        f"Top discussion: How to write maintainable code without password leaks ({n1} views · {n2} likes).",
        f"Trending in {city}, {state} {z}: Housing prices shifted {rng.choice([4, 8, 12])}% since {year - 2}.",
        f"Episode #{n3}: Deep dive into cryptographic tokens, 2FA design, and zero-trust security ({rng.choice([35, 48, 62])} min listen).",
        f"Over {n1} subscribers joined this publication in {year}. Share this issue with a friend.",
    ]
    chosen = rng.sample(snippets, rng.randint(2, 4))
    subject = rng.choice([
        f"{pub}: Top stories for {year}",
        f"{pub} · Issue #{n3}",
        f"Your {pub} roundup",
        f"{pub}: Why software security is changing in {year}",
        f"Weekly digest from {pub}",
        f"{n1} developers read this today — {pub}",
    ])
    body = f"{pub}\n\n" + "\n\n".join(chosen) + "\n\n" + random_footer(rng, pub)
    return subject, body


# Hardest negatives: auth, verification, password reset, security alerts WITHOUT a code!
# Every one has realistic footer ZIP codes, years, street numbers, or URL numeric IDs.
AUTH_NO_CODE = [
    ("Sign in to {svc}",
     "Hi {name},\n\nClick the link below to sign in to your {svc} account. This magic link is valid for {min} minutes and can only be used once.\n\nSign in to {svc}: https://{domain}/auth/magic?uid={num6}&t={year}\n\nIf you didn't request this link, you can safely ignore this email.\n\n{footer}"),
    ("Your {svc} sign-in link",
     "Use the button below to log in to {svc}. For your security, this link expires in {min} minutes.\n\nLog in: https://{domain}/login/{num8}\n\n{footer}"),
    ("Verify your email address",
     "Thanks for signing up for {svc}! Click the button below to verify your email address and activate your account.\n\nVerify Email: https://{domain}/verify?account={num6}\n\nThis link expires in 24 hours.\n\n{footer}"),
    ("Confirm your email address",
     "Hello {name},\n\nPlease confirm your email address for {svc} by clicking the link below.\n\nConfirm Email: https://{domain}/confirm/{num7}\n\n{footer}"),
    ("Confirm your newsletter subscription",
     "Please click the link below to verify your email address and confirm your subscription to {svc}.\n\nConfirm subscription\n\n{footer}"),
    ("Reset your {svc} password",
     "Hi {name},\n\nWe received a request to reset the password for your {svc} account. Click the link below to choose a new password. This link expires in {min} minutes.\n\nReset Password: https://{domain}/reset?id={num6}\n\nIf you didn't ask to reset your password, ignore this message.\n\n{footer}"),
    ("Password reset request",
     "Someone requested a password reset for your account on {date}. Click here to continue: https://{domain}/pw/{num8}\n\n{footer}"),
    ("New sign-in to your {svc} account",
     "Hi {name},\n\nWe noticed a new sign-in to your {svc} account on Chrome (macOS) near {city_short} on {date}.\nIP address: 198.51.100.{ip}\nAccount ID: {num7}\n\nIf this was you, no action is needed. If not, change your password right away.\n\n{footer}"),
    ("Two-factor authentication enabled",
     "Hi {name},\n\nTwo-factor authentication (2FA) has been enabled on your {svc} account on {date}. Your account is now protected with an extra layer of security.\n\nIf you didn't make this change, contact support immediately.\n\n{footer}"),
    ("Two-factor authentication was disabled",
     "Security notice: Two-factor authentication was turned off for your {svc} account (ID {num7}). Review your security settings.\n\n{footer}"),
    ("New passkey added to your account",
     "A new passkey was registered on your {svc} account on {date}. No further action is required if you added it.\n\n{footer}"),
    ("Security alert: password changed",
     "The password for your {svc} account was changed on {date}. If you did not make this change, visit our help center or call {phone}.\n\n{footer}"),
    ("Your {svc} recovery email was updated",
     "We updated the recovery email on your {svc} account. Reference #{num6}.\n\n{footer}"),
    ("Security update for your account",
     "Starting in {year}, all {svc} accounts must enable two-factor authentication before signing in. Visit your security settings to turn on 2FA.\n\n{footer}"),
    ("Action required: review your {year} security settings",
     "Keep your account safe in {year}. Review connected devices, active sessions, and recovery options in {svc}.\n\n{footer}"),
    ("OAuth application authorized",
     "A third-party application was granted access to your {svc} account on {date}. Application ID: {num6}.\n\n{footer}"),
    ("New API key created",
     "A new personal access token was created for your {svc} account on {date}. It expires in 90 days.\n\n{footer}"),
    ("Sign in help",
     "Need help signing in to your {svc} account? Visit our help center for troubleshooting steps.\n\n{footer}"),
    ("Welcome to {svc}",
     "Thanks for signing up! You now have access to your {svc} workspace. Log in anytime to get started.\n\n{footer}"),
    ("Your {svc} account is ready",
     "Welcome aboard, {name}! Your email has been verified and your account is active.\n\n{footer}"),
]

# Explicit ZIP / postal / address / non-OTP "X code" emails
ZIP_AND_NON_OTP_CODE = [
    ("Update your shipping address",
     "Please confirm your zip code {zip} for your account. Enter your postal code to continue.\n\n{footer}"),
    ("Verify your billing address",
     "Hi {name},\nTo verify your billing address, please confirm your ZIP code: {zip}.\nThanks,\n{svc}"),
    ("Confirm your ZIP code",
     "Enter your ZIP code:\n{zip}\nTo find stores and delivery options near you."),
    ("Update for zip code {zip}",
     "Service availability update for residents in zip code {zip} ({city}, {state})."),
    ("Complete your profile",
     "Welcome! Your city is {city}, {state} {zip}. Sign in to update your profile.\n\n{footer}"),
    ("Verify your location",
     "Confirm your identity by checking your mailing address:\n{street}\n{city}, {state} {zip}"),
    ("Office move update",
     "Hi team,\n\nOur new office is at {street}, {city}, {state} {zip}. Please use the main entrance and sign in at the front desk.\n\nBest,\nHR"),
    ("My new address",
     "Hey {name}! Here is my new address: {street}, {city}, {state} {zip}. Let me know when you're in town!"),
    ("Account updated",
     "Your profile was updated. City: {city}, State: {state}, ZIP: {zip}. Sign in to review changes."),
    ("Shipping ZIP confirmation",
     "Your package will ship to {city}, {state} {zip}. Billing ZIP code: {zip2}."),
    ("Update your postal code",
     "Please verify your postal code: 10115 Berlin or 75008 Paris to confirm your delivery address."),
    ("Store hours near {zip}",
     "Find locations near postal code {zip}. Open daily 9 AM to 9 PM.\n\n{footer}"),
    ("Property alert in {zip}",
     "3 new homes listed in ZIP code {zip} starting at ${salary}. 2400 sq ft, built in {hist_year}.\n\n{footer}"),
    ("Weather alert for {zip}",
     "Heat advisory in effect for {city}, {state} {zip} through {date}."),
    ("Alert: login service error",
     "Sign-in verification failed with error code {num4} on port {port}. Check the server logs immediately."),
    ("API monitoring alert",
     "Endpoint /v2/auth/verify returned HTTP status code {num4} (exit code {num4b}) at {date}."),
    ("Dev server setup",
     "To sign in locally, open http://localhost:{port} and enter your test credentials. Error code {num4} means the database isn't running."),
    ("Call us to verify",
     "To verify your account over the phone, call our support line in area code {num4} or dial ext {num4b}."),
    ("International dialing info",
     "Use country code {num4} when calling our London desk. Extension {num4b}."),
    ("Wire transfer details",
     "Please verify the bank details: SWIFT code {ref}, routing code {num9}, sort code {num6}, account {num8}."),
    ("Use your promo code today",
     "Enter promo code {promo} or coupon code {num6} at checkout to save {pct}% on your next order. Valid for {min} hours!"),
    ("Special discount code inside",
     "Your exclusive discount code is {promo}. Apply voucher code {ref} before {date}.\n\n{footer}"),
    ("Redeem your gift code",
     "Enter gift code {key} or offer code {promo} in the store to claim your {amount} credit.\n\n{footer}"),
    ("Share your referral code",
     "Invite friends with your referral code {promo} or partner code {num6}. You both get {amount}!"),
    ("Product catalog update",
     "Item code {ref} and product code {num6} are back in stock. Barcode: {num10}."),
    ("QR code for check-in",
     "Show this QR code {num6} at the entrance. Building code {num4}, Suite {num4b}."),
    ("Course registration confirmed",
     "You are enrolled in course code CS{num4} for Fall {year}. Classroom: Hall {num4b}."),
    ("Tax notice",
     "Your tax code {num4} for tax year {year} has been updated. Form 1099-NEC attached."),
    ("Dress code reminder",
     "Reminder: business casual dress code for the {year} annual summit at {street}, {city}, {state} {zip}."),
    ("Color palette update",
     "Updated brand color code #482913 and accent #94041F in the design system. Please verify in Figma."),
]

# Developer / GitHub / CI / Jira / Linear emails (often mention login/auth/OTP/verify!)
TECH_AND_DEV = [
    ("[{org}/{repo}] Fix OAuth login verification flow (#{num4})",
     "Merged pull request #{num4} into main. Verifies token expiry after {num4b} seconds and fixes 2FA login redirect.\n—\nReply to this email directly or view it on GitHub.\n{footer}"),
    ("Re: [{org}/{repo}] Two-factor authentication bug (#{num4})",
     "{name} commented on issue #{num4}:\nI verified the sign-in flow on commit {hex7} and issue #{num4} is fixed. Session expires in {min} minutes.\n\nView it on GitHub: https://github.com/{org}/{repo}/issues/{num4}\n{footer}"),
    ("[{org}/{repo}] Security advisory CVE-{year}-{num5}",
     "A vulnerability (CVE-{year}-{num5}) affects versions before 2.{num4}. Please update your dependency and verify your build.\n\n{footer}"),
    ("CI Build #{num5} failed on {repo}",
     "Pipeline #{num5} failed on commit {hex7}. Job {num6} exited with status code {num4}. Test auth_otp_verify timed out after 3000 ms."),
    ("Deployment #{num5} succeeded",
     "Deployed {repo} release v{year}.{num4} to production on port {port}. All {num4b} tests passed."),
    ("[JIRA] PROJ-{num4}: Sign-in verification screen layout",
     "{name} updated PROJ-{num4}: Fixed CSS margin on the 6-digit OTP input boxes. Sprint {num4b}.\n\n{footer}"),
    ("Sentry Alert: AuthTimeoutError ({num4} events)",
     "In the last hour, {num4} users hit error code {num4b} during login verification on {repo}. View trace: https://sentry.io/issues/{num7}"),
    ("Your {svc} invoice and usage summary",
     "Monthly usage: {num6} API requests, {num4} MB storage, {num5} auth verifications. Total due: {amount}.\n\n{footer}"),
]

# Hard negatives for the split-code scanner (NPS ratings, calendars, lists, grids, sports)
SPLIT_HARD_NEGATIVES = [
    ("How did we do?",
     "Hi {name},\n\nHow likely are you to recommend {svc} to a friend or colleague?\n\n0 1 2 3 4 5 6 7 8 9 10\n\n0 = Not at all likely, 10 = Extremely likely\n\n{footer}"),
    ("Quick survey: rate your experience",
     "Thanks for contacting {svc} support! How would you rate our help today?\n\n1 2 3 4 5\n\nClick a number above to submit your rating.\n\n{footer}"),
    ("Rate your recent order",
     "How satisfied were you with your delivery?\n\n1  2  3  4  5\n\nYour feedback helps us improve.\n\n{footer}"),
    ("Your feedback matters",
     "Please rate how easy it was to sign in and use {svc} today (1 = poor, 7 = excellent):\n\n1 2 3 4 5 6 7\n\n{footer}"),
    ("Monthly calendar",
     "Upcoming schedule for {svc}:\n\nS M T W T F S\n1 2 3 4 5 6 7\n8 9 10 11 12 13 14\n\nLet me know which day works!\n\n{footer}"),
    ("Team schedule",
     "Here are the sprint days:\n\nM T W T F\n3 4 5 6 7\n\nMeeting in Room {num4}."),
    ("Onboarding checklist",
     "Complete these steps to verify your account setup:\n\n1\n2\n3\n4\n5\n\nReach out to HR if you have questions.\n\n{footer}"),
    ("Ranking results",
     "Final scores from today's quiz:\n\n9\n8\n7\n6\n5\n4\n\nCongrats to the winners!"),
    ("Match results",
     "Quarter scores:\n\n2 4 1 3 0 2\n\nGreat game everyone! Next match on {date}."),
    ("Table of sizes",
     "Available widths (inches):\n\n4 6 8 9 2 5\n\nOrder online at {svc}."),
    ("Lottery numbers",
     "Tonight's winning numbers were:\n\n4 8 2 9 1 3\n\nCheck your ticket!"),
    ("Seat assignments",
     "Your group seats in Row A:\n\nA 1 B 2 C 3\n\nDoors open at 7:00 PM. Ticket #{num6}."),
]

# General social, forum, calendar, finance, real estate, job, and personal mail
SOCIAL_AND_GENERAL = [
    ("New comment on your post",
     "Hi {name},\n\nAlex replied to your thread: \"Looks good, let's verify the code and ship it!\"\n\nView reply\n\n{footer}"),
    ("Your weekly summary is ready",
     "Here is what happened in your {svc} workspace this week.\n{num4} messages sent, {num4b} tasks completed.\n\n{footer}"),
    ("You have {num4} new notifications",
     "See what you missed on {svc} since {date}. Over {num5} people viewed your profile.\n\n{footer}"),
    ("New jobs near {city}, {state} {zip}",
     "Senior Software Engineer — ${salary}/yr — {city}, {state} {zip}\nReq ID: {num6}\nApply now on {svc}.\n\n{footer}"),
    ("Invitation: Product Sync @ {date}",
     "You have been invited to Product Sync.\nWhen: {date} 14:00 - 15:00\nWhere: Conference Room {num4}\nZoom ID: {num3} {num4} {num4b}\nPasscode: {num6}"),
    ("Verify your {year} tax return",
     "Your {year} federal tax summary (Form 1040) is ready to download. Confirmation ID: {num8}.\n\n{footer}"),
    ("Your {year} Year in Review",
     "In {year}, you listened to {num5} minutes of music and discovered {num4} new artists!\n\n{footer}"),
    ("Monthly bank statement",
     "Account ending in {num4}. Statement date: {date}. Ending balance: {amount}. Routing: {num9}.\n\n{footer}"),
    ("Credit card alert",
     "A charge of {amount} was authorized on your card ending in {num4} at {svc} in {city}, {state}.\n\n{footer}"),
    ("Direct deposit received",
     "Your payroll deposit of {amount} was posted to account ending in {num4} on {date}."),
    ("Flight check-in open",
     "Check in for flight {air}{num4} departing {date}. Booking code: {ref}. Terminal 2, Gate B{num3}."),
    ("Hotel reservation confirmed",
     "We look forward to welcoming you to Grand Hotel, {street}, {city}, {state} {zip}. Confirmation #{num8}."),
    ("Prescription ready for pickup",
     "Your prescription Rx #{num7} is ready at Pharmacy #{num4}, {city}, {state} {zip}."),
    ("Lab results available",
     "Your recent lab results from {date} are now available in the patient portal. Patient ID: {num7}. Sign in to view.\n\n{footer}"),
    ("Library book due soon",
     "Reminder: ISBN {num10} is due back on {date}. Card number: {num8}."),
    ("Utility bill ready",
     "Your water bill for service address {street}, {city}, {state} {zip} is {amount}. Account #{num8}."),
    ("Gym membership renewal",
     "Your membership #{num6} renews on {date} for {amount}. Club location: {city}, {state} {zip}."),
    ("Donation receipt",
     "Thank you for your generous {year} donation of {amount}. Tax ID (EIN): 94-{num7}. Receipt #{num6}.\n\n{footer}"),
    ("Warranty registration confirmed",
     "Model {ref}, Serial #{num8} is registered through {year}. Keep this email for your records."),
    ("Shipping label created",
     "Label created for order #{num7} going to {city}, {state} {zip}. Tracking: {ref}."),
    ("Package out for delivery",
     "Your order #{num6} is out for delivery to {city}, {state} {zip}. Estimated arrival: today by 8:00 PM."),
    ("Re: Dinner on Friday?",
     "Sounds great! Let's meet at 7:30 PM at {street}, {city}, {state} {zip}. Text me at {phone} when you're outside."),
    ("Re: Project budget",
     "I updated the spreadsheet: Q1 is {num5} USD, Q2 is {num6} USD, total {amount}. Let's verify tomorrow."),
    ("Subject: Your {year} security review",
     "Annual security review for {year} is now published. Over {num5} endpoints audited."),
]

# Additional multilingual non-OTP templates (digests, postal codes, magic links, security alerts, stats)
NEGATIVE_MORE_V2 = [
    # German
    ("Passwort zurücksetzen", "Klicken Sie auf den Link, um Ihr Passwort zurückzusetzen: https://{domain}/reset/{num6}\n\n{svc} GmbH, Friedrichstraße 120, PLZ 10117 Berlin. Abmelden."),
    ("Wöchentlicher Digest", "Die beliebtesten Antworten {year}: Warum schreiben Entwickler so viel Code? {num5} Aufrufe · {num4} Bewertungen.\n\n{svc}, 10115 Berlin."),
    ("Adresse bestätigen", "Bitte bestätigen Sie Ihre Postleitzahl: {num5} München für Ihre Lieferung."),
    ("Neue Anmeldung erkannt", "Wir haben am {date} eine neue Anmeldung bei Ihrem {svc}-Konto festgestellt. Falls Sie das waren, ist keine Aktion nötig. © {year} {svc}, 10115 Berlin."),
    # French
    ("Réinitialisez votre mot de passe", "Cliquez sur le lien ci-dessous pour réinitialiser votre mot de passe (valable {min} minutes) : https://{domain}/reset/{num6}\n\n{svc}, 75008 Paris. Se désabonner."),
    ("Résumé quotidien", "Quora Digest : Les meilleures réponses de {year}. {num5} vues · {num4} votes positifs · Partager.\n\n25 Rue de la Paix, 75002 Paris."),
    ("Confirmez votre code postal", "Veuillez vérifier votre code postal : {num5} Lyon pour finaliser votre adresse."),
    ("Nouvelle connexion", "Une nouvelle connexion à votre compte {svc} a été détectée le {date}. Identifiant : {num7}."),
    # Spanish
    ("Restablece tu contraseña", "Haz clic en el enlace para restablecer tu contraseña (caduca en {min} minutos): https://{domain}/reset/{num6}\n\n{svc}, Calle Gran Vía 42, 28013 Madrid."),
    ("Resumen diario de Quora", "Las respuestas más populares de {year}: ¿Cómo proteger tus contraseñas? {num5} vistas · {num4} votos positivos.\n\nCódigo postal 28013 Madrid. Cancelar suscripción."),
    ("Confirma tu código postal", "Por favor confirma tu código postal: {num5} Barcelona para actualizar tu dirección."),
    ("Alerta de seguridad", "Detectamos un nuevo inicio de sesión en tu cuenta {svc} el {date}. Si fuiste tú, ignora este mensaje. © {year} {svc}."),
    # Italian
    ("Reimposta la password", "Clicca sul link per reimpostare la password: https://{domain}/reset/{num6}\n\n{svc}, Via Roma 10, 20121 Milano."),
    ("Conferma il codice postale", "Verifica il tuo codice postale (CAP): {num5} Roma."),
    # Portuguese
    ("Redefinir sua senha", "Clique no link para redefinir sua senha: https://{domain}/reset/{num6}\n\n{svc}, Av. Paulista 1578, CEP 01310-200, São Paulo."),
    ("Confirme seu CEP", "Por favor confirme seu código postal (CEP): {num5} para atualizar seu endereço."),
    # Dutch
    ("Wachtwoord opnieuw instellen", "Klik op de link om je wachtwoord opnieuw in te stellen: https://{domain}/reset/{num6}\n\n{svc}, Herengracht 420, 1017 Amsterdam."),
    # Japanese
    ("パスワードのリセット", "以下のリンクをクリックしてパスワードをリセットしてください：https://{domain}/reset/{num6}\n有効期限：{min}分\n\n東京都渋谷区 〒150-0043 配信停止"),
    ("Quoraダイジェスト", "{year}年の人気回答：プログラミングコードの書き方。{num5}回閲覧・{num4}高評価。\n\n郵便番号 1000005 東京都千代田区"),
    ("住所の確認", "ご登録の郵便番号：{num7} をご確認ください。"),
    ("新しいログインの通知", "{date}にあなたの{svc}アカウントで新しいログインが検出されました。心当たりがある場合は操作不要です。© {year} {svc}"),
    # Chinese (Simplified & Traditional)
    ("重置密码", "请点击以下链接重置您的密码（{min}分钟内有效）：https://{domain}/reset/{num6}\n\n北京市海淀区 邮编 100080 退订"),
    ("每周精选摘要", "{year}年热门问答：如何写出高质量代码？{num5}次浏览 · {num4}个赞同。\n\n邮编：100080"),
    ("确认您的邮编", "请核对您的邮政编码：{num6}，以便顺利派送。"),
    ("重設密碼", "請點擊下方連結重設您的密碼：https://{domain}/reset/{num6}\n\n郵遞區號 10048 台北市"),
    # Korean
    ("비밀번호 재설정", "아래 링크를 클릭하여 비밀번호를 재설정하세요: https://{domain}/reset/{num6}\n\n서울특별시 강남구 우편번호 06236 구독 취소"),
    ("주간 요약 다이제스트", "{year}년 인기 질문: 보안 비밀번호 관리 방법. 조회수 {num5} · 추천 {num4}."),
    ("우편번호 확인", "배송지 우편번호: {num5} 이(가) 맞는지 확인해 주세요."),
    # Russian
    ("Сброс пароля", "Нажмите на ссылку, чтобы сбросить пароль: https://{domain}/reset/{num6}\n\nМосква, почтовый индекс 125009. Отписаться."),
    ("Еженедельный дайджест", "Лучшие ответы {year} года: как защитить аккаунт. {num5} просмотров · {num4} голосов."),
    ("Код ошибки {num4}", "Сервис авторизации вернул код ошибки {num4} на порту {port}."),
    # Turkish
    ("Şifre sıfırlama", "Şifrenizi sıfırlamak için bağlantıya tıklayın: https://{domain}/reset/{num6}\n\nPosta kodu: 34000 İstanbul."),
    # Arabic
    ("إعادة تعيين كلمة المرور", "انقر على الرابط لإعادة تعيين كلمة المرور: https://{domain}/reset/{num6}\nالرمز البريدي: 11564 الرياض."),
    # Polish
    ("Resetowanie hasła", "Kliknij link, aby zresetować hasło: https://{domain}/reset/{num6}\n\nKod pocztowy: 00-514 Warszawa."),
    # Swedish
    ("Återställ ditt lösenord", "Klicka på länken för att återställa ditt lösenord: https://{domain}/reset/{num6}\n\nPostnummer: 11135 Stockholm."),
    # Indonesian
    ("Atur ulang kata sandi", "Klik tautan berikut untuk mengatur ulang kata sandi Anda: https://{domain}/reset/{num6}\nKode pos: 12190 Jakarta."),
    # Vietnamese
    ("Đặt lại mật khẩu", "Nhấp vào liên kết sau để đặt lại mật khẩu: https://{domain}/reset/{num6}\nMã bưu chính: 700000."),
    # Thai
    ("รีเซ็ตรหัสผ่าน", "คลิกลิงก์เพื่อรีเซ็ตรหัสผ่านของคุณ: https://{domain}/reset/{num6}\nรหัสไปรษณีย์ 10110 กรุงเทพฯ"),
    # Hindi
    ("पासवर्ड रीसेट करें", "अपना पासवर्ड रीसेट करने के लिए इस लिंक पर क्लिक करें: https://{domain}/reset/{num6}\nपिन कोड: 110001 नई दिल्ली।"),
]

SUBJECT_ONLY_NEGATIVES = [
    ("Update for zip code {zip}", ""),
    ("ZIP code {zip} service notice", ""),
    ("Quora Digest: {num4} ways to write better code", ""),
    ("Quora Digest: Why did {hist_year} happen?", ""),
    ("Your {year} security review is ready", ""),
    ("Verify your {year} tax return", ""),
    ("Your order #{num6} has shipped", ""),
    ("Invoice #{num7} is ready", ""),
    ("Support ticket #{num6} updated", ""),
    ("[{org}/{repo}] Fix login auth (#{num4})", ""),
    ("Error code {num4} on server", ""),
    ("Promo code {promo} for {pct}% off", ""),
    ("Flight {air}{num4} check-in open", ""),
    ("Statement for account ending in {num4}", ""),
    ("New homes in {city}, {state} {zip}", ""),
    ("Postal code {num5} delivery update", ""),
    ("Build #{num5} failed on {repo}", ""),
    ("Newsletter Issue #{num4}", ""),
    ("Weekly Digest · {year}", ""),
    ("Meeting ID {num3} {num4} {num4b}", ""),
]
