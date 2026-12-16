"""Hard human near-misses, realistic contextual preambles, situation subjects,
quoted threads, and realistic compound pairs for Echo Replies v2.

Disjoint from eval_real.py. Every list splits cleanly by even/odd index for
`half=0` vs `half=1`.
"""

# Hard human emails containing automated/transactional vocabulary (order,
# tracking, invoice, receipt, password, login, unsubscribe, newsletter, flight,
# PR, CI, Jira, survey, refund, statement) that MUST get human replies, not "none".
# Each entry: (subject, body, situation)
HARD_HUMAN_EN = [
    # Humans asking about orders / shipping / tracking -> question
    ("Did the office supply order arrive?", "Hey {name}, did our order #{num} of printer paper arrive at the front desk yet?", "question"),
    ("Tracking number for booth boxes", "Do you happen to have the DHL tracking number for the boxes we shipped to Chicago?", "question"),
    ("Re: Laptop shipment", "Do you know when the replacement laptop delivery is supposed to show up?", "question"),
    ("Order status?", "Hey, which vendor did we place the monitor order with last week?", "question"),
    # Humans sending receipts / invoices -> invoice or attachment
    ("Invoice #{num} - Consulting", "Hi {name},\n\nAttached is my invoice #{num} for ${amt} covering last month's engineering work. Let me know if you need anything else!\n\nBest,\nAlex", "invoice"),
    ("My freelance bill for April", "Hey {name}, enclosed is my monthly bill (${amt}) for the design sprint. Bank details are on page 2.", "invoice"),
    ("Lunch receipt for expenses", "Here is the receipt from today's team lunch (${amt}) so finance can reimburse it.", "attachment"),
    ("Flight receipt attached", "Attached is my airline e-ticket receipt (${amt}) for the Berlin conference trip.", "attachment"),
    # Humans asking about passwords / login / security alerts -> question or confirm or request
    ("Weird login alert?", "Hey {name}, I got a security alert about a new login on our shared staging account — was that you?", "question"),
    ("Password reset email", "Did you trigger a password reset on the admin portal? Just checking before I ignore it.", "confirm"),
    ("Staging login credentials", "Do you still have the login details for the QA test environment?", "question"),
    ("2FA backup codes", "Could you share the shared 2FA recovery code for the team Apple developer account?", "request"),
    # Humans working on newsletters / promos / unsubscribe links -> review / urgent / request
    ("Re: Monthly newsletter draft", "Could you review this month's customer newsletter draft before we hit send at {time}?", "review"),
    ("Promo code bug", "Hey {name}, the 20% discount code isn't working at checkout — can you look into this ASAP?", "urgent"),
    ("Unsubscribe footer typo", "Someone flagged a broken unsubscribe link in our welcome email template. Could you fix it today?", "urgent"),
    ("Review the flash sale copy", "Can you take a look at the promotional email copy we wrote for Friday's launch?", "review"),
    # Humans talking about GitHub PRs / Jira / CI -> review / done / request / urgent
    ("PR #{last4} ready for review", "Hey {name}, could you review PR #{last4} on the payment retry logic when you get a minute?", "review"),
    ("Re: CI build failure", "Good news, I tracked down why the CI pipeline was failing and pushed a fix — all green now!", "done"),
    ("Jira ticket ENG-{last4}", "Could you assign Jira ticket ENG-{last4} to {name} and update the sprint board?", "request"),
    ("Production alert on checkout", "The billing alert just fired and checkouts are failing — need all hands on this ASAP!", "urgent"),
    # Humans discussing cancelled flights / bookings / refunds -> move / cancel / bad_news / confirm
    ("Flight delayed!", "My flight into Boston got delayed 3 hours, can we push our {day} meeting to {time}?", "move"),
    ("Hotel cancelled our block", "Ugh, the hotel cancelled our group reservation so we have to call off the {day} offsite.", "cancel"),
    ("Refund received?", "Can you confirm that the ${amt} vendor refund landed back in our account?", "confirm"),
    ("Re: Bank transfer", "Just letting you know I sent the ${amt} wire transfer for the deposit this morning.", "fyi"),
    # Humans discussing surveys / feedback / statements -> opinion / attachment / review
    ("Customer survey questions", "What do you think of these five questions for our quarterly user survey?", "opinion"),
    ("Bank statement for audit", "Attached is the Q1 bank statement PDF the accountants asked for.", "attachment"),
    ("Terms of service edits", "Could you proofread legal's edits to the Terms of Service before we publish them?", "review"),
    ("Re: Substack article", "I forwarded you that Substack essay on local-first apps — curious what you think!", "opinion"),
    # Humans mentioning automated/order words in done / thanks / yes_no / followup
    ("Order arrived!", "The hardware order just arrived at reception and everything looks intact!", "done"),
    ("Re: Order approval", "Should we go ahead and submit the ${amt} purchase order to the supplier?", "yes_no"),
    ("Thanks for the receipt!", "Thanks so much for sending over the conference receipt so quickly!", "thanks"),
    ("Following up on invoice #{num}", "Just circling back on invoice #{num} from last month — any update from accounting?", "followup"),
]

# Situation-specific realistic subjects (English), split by even/odd index for half.
SUBJECTS_EN = {
    "thanks": ["Thanks!", "Re: Yesterday", "Thank you so much", "Appreciate your help"],
    "availability": ["Free {day}?", "Quick chat?", "Availability next week", "Coffee?"],
    "meeting": ["Meeting {day} at {time}", "Sync on {day}", "Project kickoff", "1:1 on {day}"],
    "invite": ["Dinner on {day}?", "Party on {day}!", "Drinks after work?", "Join us on {day}!"],
    "request": ["Quick favor", "Need a file", "Access request", "Re: Update"],
    "review": ["Review needed", "Feedback on draft", "Quick sanity check", "PR review"],
    "attachment": ["Attached: Report", "Signed contract", "Photos!", "Updated slides"],
    "fyi": ["FYI", "Heads up", "Quick update", "WFH {day}"],
    "good_news": ["Great news!", "Exciting update!", "Big news!!", "We did it!"],
    "bad_news": ["Sad news", "Tough update", "Bad news", "Personal update"],
    "sick": ["Out sick today", "Sick day", "Not feeling well", "Taking a sick day"],
    "late": ["Running late", "Running 10 mins behind", "Stuck in traffic", "Delayed"],
    "apology": ["Sorry!", "Apologies for the delay", "My bad", "Re: Mix-up"],
    "yes_no": ["Quick question", "Go ahead?", "Okay to bring a guest?", "Borrowing something"],
    "opinion": ["Thoughts?", "What do you think?", "New idea", "Proposal feedback"],
    "confirm": ["Please confirm", "Confirmation needed", "Did you get this?", "Confirming {day}"],
    "call": ["Quick call?", "Call me when free", "Phone chat today?", "Ring me?"],
    "urgent": ["URGENT", "ASAP: Action needed", "Deadline today", "High priority"],
    "checkin": ["Long time no talk!", "Checking in", "How have you been?", "Hey stranger!"],
    "birthday": ["Happy Birthday!", "Happy bday!", "Birthday wishes", "Have a great birthday!"],
    "holiday": ["Happy Holidays!", "Merry Christmas!", "Happy New Year!", "Season's greetings"],
    "offer_help": ["Here to help", "Need a hand?", "Let me know if you need anything", "Happy to pitch in"],
    "choice": ["Which works better?", "Option A or B?", "{day} or Friday?", "Preference?"],
    "invoice": ["Invoice #{num}", "Monthly invoice", "Freelance bill", "Invoice attached"],
    "intro": ["Intro: {name} <> Sam", "Connecting you with {name}", "Meet {name}", "Quick introduction"],
    "interview": ["Interview invitation", "Next steps - Interview", "Your application", "Interview on {day}"],
    "praise": ["Great job!", "Bravo!", "Awesome presentation!", "Well done!"],
    "cancel": ["Cancelling {day}", "Meeting cancelled", "Have to cancel", "Call off {day}"],
    "move": ["Reschedule {day}?", "Move our meeting?", "Push back our call?", "New time for {day}?"],
    "followup": ["Following up", "Gentle reminder", "Circling back", "Any update?"],
    "question": ["Quick question", "Question about logistics", "Do you know?", "Details needed"],
    "done": ["All done!", "Ready to go", "Completed", "All set"],
    "met": ["Great meeting you!", "Nice meeting you today", "Good to meet in person!", "Pleasure meeting you"],
}

# Neutral contextual preambles (English) prepended to ~20% of messages so the
# model learns to focus on the actionable ask in multi-sentence emails.
CONTEXT_PREAMBLES_EN = [
    "We wrapped up the vendor calls earlier this afternoon and updated the tracker.",
    "I just got back from the customer workshop in Chicago and sorted through my notes.",
    "The team finished migrating the reporting dashboard overnight and everything looks stable.",
    "I've been going through the Q3 planning documents from last month's offsite.",
    "We spent the morning reviewing the user research recordings from the beta group.",
    "I finally caught up on all the emails from while I was traveling last week.",
    "We just finished setting up the new studio space down the hall.",
    "I talked with the operations team this morning about the upcoming trade show.",
]

# Realistic quoted reply tails (to train with real thread shapes; clean() strips
# the quoted part, while bare signatures stay in the cleaned text).
QUOTES_EN = [
    "\n\nOn Mon, May 4, 2026 at 10:15 AM {name} wrote:\n> Sounds good, let me check the details.\n> Talk soon!",
    "\n\n-----Original Message-----\nFrom: {name}\nSent: Tuesday, May 5, 2026 2:30 PM\nSubject: Re: Update\n\nHere are the notes from earlier.",
    "\n\n--\n{name}\nSenior Product Manager\nNorthwind Labs | +1 555-0148",
    "\n\nSent from my iPhone",
]

# Bare signatures (NOT stripped by clean(), so training on them teaches the
# model to ignore trailing name/title/company/phone noise).
BARE_SIGS_EN = [
    "\n\n{name}\nProduct Lead, Meridian Corp",
    "\n\n{name} | Staff Engineer",
    "\n\n{name}\nDesign Studio • +1 (555) 234-5678",
    "\n\nBest,\n{name}\nOperations Director",
]

# Realistic compound situation pairs (much more natural than purely random pairs).
NATURAL_PAIRS = [
    ("apology", "attachment"),
    ("apology", "late"),
    ("apology", "cancel"),
    ("apology", "move"),
    ("thanks", "question"),
    ("thanks", "followup"),
    ("thanks", "request"),
    ("thanks", "attachment"),
    ("fyi", "move"),
    ("fyi", "cancel"),
    ("sick", "cancel"),
    ("sick", "move"),
    ("praise", "thanks"),
    ("praise", "question"),
    ("good_news", "invite"),
    ("intro", "meeting"),
    ("attachment", "review"),
    ("attachment", "confirm"),
    ("attachment", "opinion"),
    ("done", "review"),
    ("done", "fyi"),
    ("bad_news", "cancel"),
    ("late", "call"),
    ("checkin", "availability"),
    ("met", "attachment"),
    ("followup", "review"),
    ("urgent", "request"),
    ("urgent", "review"),
]

EXTRA_NAMES = [
    "Alex", "Sam", "Jordan", "Taylor", "Morgan", "Chris", "Robin", "Ana", "Luis",
    "Mei", "Ravi", "Olga", "Kofi", "Yuki", "Fatima", "Noor", "Elif", "Lars",
    "Ingrid", "Marta", "Tomás", "Priya", "Elena", "Marcus", "Devon", "Claire",
    "Maya", "Noah", "Liam", "Sofia", "Mateo", "Hanna", "Sven", "Kenji", "Sora",
    "Minji", "Arjun", "Zainab", "Tariq", "Lukas", "Amélie", "Matteo", "Bram",
    "Klara", "Nadia", "Dario", "Ibrahim", "Yael", "Tessa", "Caleb", "Owen",
]

EXTRA_TIMES = [
    "8:30", "9:00", "9:30", "10:00", "10:30", "11:00", "11:30", "12:30",
    "13:00", "13:30", "14:00", "14:30", "15:00", "15:30", "16:00", "16:30",
    "17:00", "17:30", "18:00", "9am", "10am", "2pm", "3pm", "4:30pm",
]


def hard_human(rng, day_names, half):
    """Generates one hard English human near-miss: (subject, body, sit, None)."""
    pool = HARD_HUMAN_EN
    if half is not None:
        sub = [x for i, x in enumerate(pool) if i % 2 == half]
        if sub:
            pool = sub
    subj, body, sit = rng.choice(pool)
    name = rng.choice(EXTRA_NAMES)
    day = rng.choice(day_names)
    time = rng.choice(EXTRA_TIMES)
    num = str(rng.randint(1000, 99999))
    last4 = str(rng.randint(100, 9999))
    amt = f"{rng.randint(25, 2900)}.{rng.choice(['00', '50', '90'])}"
    fill = lambda s: (
        s.replace("{name}", name)
        .replace("{day}", day)
        .replace("{time}", time)
        .replace("{num}", num)
        .replace("{last4}", last4)
        .replace("{amt}", amt)
    )
    return fill(subj), fill(body), sit, None
