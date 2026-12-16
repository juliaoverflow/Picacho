"""Synthetic automated / no-reply email for Echo Replies v2.

Every message generated here should get class "none" (no reply suggested).
Covers 14 real-world automated categories in English plus multilingual
automated mail across all 37 other languages. Templates split cleanly by
`half` (even/odd) for honest held-out evaluation. Disjoint from eval_real.py.
"""

BRANDS = [
    "Northwind", "Kestrel", "Bramble", "Verve", "Solstice", "Looma", "Cinder",
    "Harbor", "Quarry", "Meridian", "Oakhaven", "Peakline", "Stratos", "Velo",
    "Trellis", "Canopy", "Saffron", "Cobalt", "Aurelia", "Prism", "Beacon",
    "Drift", "Evergreen", "Foundry", "Grove", "Horizon", "Indigo", "Juniper",
]
CARRIERS = [
    "CourierPlus", "SwiftPost", "ParcelLink", "MetroExpress", "NordPost",
    "EuroParcel", "RapidShip", "SkyFreight", "CityCourier", "PostDirect",
]
ITEMS = [
    "wireless keyboard", "running shoes", "ceramic mug set", "USB-C hub",
    "backpack", "desk lamp", "coffee beans", "winter jacket", "notebook pack",
    "water bottle", "headphones", "standing mat", "cast iron skillet",
]
CITIES = [
    "Portland, OR", "Austin, TX", "Boston, MA", "Toronto, ON", "Dublin",
    "Munich", "Lyon", "Madrid", "Zurich", "Osaka", "Melbourne", "Singapore",
]
REPOS = [
    "acme/core", "northwind/api", "cobalt/web-app", "kestrel/mobile",
    "foundry/worker", "beacon/cli", "prism/engine", "grove/docs",
]
DOMAINS = [
    "northwind.example", "kestrel.test", "bramble.app", "meridian.io",
    "stratos.dev", "oakhaven.co", "foundry.org", "canopy.shop",
]

# English automated templates: list of (subject, body) tuples per category.
# Even indices -> half=0, odd indices -> half=1.
AUTO_EN = {
    "order": [
        ("Order #{num} confirmed - {brand}",
         "Thank you for shopping with {brand}! We've received your order #{num} for {item} (${amt}). You'll receive another email once it ships."),
        ("Thanks for your order #{num}",
         "Hi {name}, your order #{num} totaling ${amt} has been confirmed. View order status at https://{dom}/orders/{num}."),
        ("{brand} Order Confirmation #{num}",
         "We're getting your items ready! Order #{num} ({item}) — Total paid: ${amt} via card ending in {last4}."),
        ("We received your order #{num}",
         "Order summary for {brand}: 1x {item}, subtotal ${amt}. Estimated arrival: {day}. Manage your order online."),
        ("Your {brand} purchase #{num}",
         "This email confirms your purchase of {item} for ${amt}. Receipt number #{num}. Do not reply to this message."),
        ("Order placed: #{num} ({brand})",
         "Thanks for ordering from {brand}. Your total charge is ${amt}. Track status anytime at https://{dom}/track/{num}."),
    ],
    "shipping": [
        ("Your {brand} package has shipped!",
         "Good news — your order #{num} is on its way via {carrier} (Tracking #{track}). Expected delivery: {day}."),
        ("{carrier} Delivery Update: Arriving {day}",
         "Your shipment from {brand} (Tracking #{track}) is scheduled for delivery on {day} between 10:00 AM and 2:00 PM."),
        ("Out for delivery: Order #{num}",
         "Your {brand} parcel ({item}) is out for delivery with {carrier} today. Follow live tracking at https://{dom}/t/{track}."),
        ("Delivered: Your {brand} order #{num}",
         "Your package from {brand} was delivered at 3:42 PM and left in the mailroom. View delivery photo at https://{dom}/d/{num}."),
        ("Shipment #{track} is in transit",
         "{carrier} picked up your package from {brand}. Estimated arrival is {day}. Manage delivery options online."),
        ("Your parcel is ready for pickup at Locker #{last4}",
         "Your {brand} order #{num} has arrived at the parcel locker. Use pickup code {code} before {day}."),
    ],
    "refund": [
        ("Refund issued for Order #{num}",
         "We have processed a refund of ${amt} for your return of {item} to your card ending in {last4}. Allow 3-5 business days."),
        ("Your {brand} return has been received",
         "We received your returned item from order #{num}. A credit of ${amt} has been issued back to your original payment method."),
        ("Credit memo #{num} - ${amt}",
         "A refund of ${amt} from {brand} has been sent to your account. Reference #{num}. This is an automated notice."),
        ("Return label ready for order #{num}",
         "Your prepaid return shipping label for {item} is ready. Print it at https://{dom}/returns/{num} within 14 days."),
    ],
    "receipt": [
        ("Your receipt from {brand} (${amt})",
         "Thanks for choosing {brand}. Total charged: ${amt} on card ending in {last4}. View full receipt at https://{dom}/r/{num}."),
        ("Payment received - {brand} Pro Plan",
         "Date: {day}. Subscription: {brand} Pro Monthly. Amount paid: ${amt}. This is an automated billing receipt, please do not reply."),
        ("Your {brand} trip receipt",
         "Thanks for riding with {brand}! Trip fare: ${amt}. Charged to Visa ending in {last4}. Download PDF receipt online."),
        ("Invoice #{num} paid - {brand} Cloud",
         "Your automatic payment of ${amt} for {brand} Cloud succeeded. Next billing date: next month. Manage billing at https://{dom}/billing."),
        ("Apple-style Digital Receipt #{num}",
         "Item: {brand} Annual Pass. Price: ${amt}. Billed to account ending in {last4}. Manage subscriptions in Account Settings."),
        ("Your food delivery receipt from {brand}",
         "Order #{num} delivered! Total including tip: ${amt}. Rate your delivery at https://{dom}/rate/{num}."),
    ],
    "auth": [
        ("Your {brand} verification code is {code}",
         "Enter {code} to complete your sign-in to {brand}. This code expires in 10 minutes. If you did not request this, ignore this email."),
        ("{code} is your one-time login code",
         "Use the one-time security code {code} to verify your identity on {brand}. Never share this code with anyone."),
        ("Reset your {brand} password",
         "We received a request to reset the password for your {brand} account. Use this link within 20 minutes: https://{dom}/reset?k={num}."),
        ("Verify your email address for {brand}",
         "Welcome to {brand}! Confirm your email address by clicking https://{dom}/verify/{num} to activate your account."),
        ("Security alert: New sign-in to {brand}",
         "We noticed a new login to your {brand} account from {city} on a Linux browser. If this wasn't you, secure your account at https://{dom}/security."),
        ("Two-factor authentication enabled on {brand}",
         "Two-step verification was turned on for your account on {day}. Review account activity at https://{dom}/activity."),
        ("Password changed for your {brand} account",
         "Your {brand} password was successfully updated. If you did not make this change, contact support immediately."),
        ("Sign-in link for {brand}",
         "Click here to sign in to {brand}: https://{dom}/magic/{num}. This link is valid for 15 minutes and can only be used once."),
    ],
    "newsletter": [
        ("Issue #{last4}: Notes on distributed systems",
         "View in browser. In this week's edition: consensus protocols, tail latency, and 4 essays worth reading. Read online at https://{dom}/p/{num}. Unsubscribe."),
        ("{brand} Weekly Digest - Top picks for you",
         "Here are the most popular stories this week on {brand}. 1. Designing resilient caches. 2. Modern SQL tricks. Manage email preferences."),
        ("Your Daily Briefing from {brand}",
         "Morning roundup: global markets, tech headlines, and climate policy updates. Read the full briefing at https://{dom}/daily. Unsubscribe anytime."),
        ("{brand} Changelog - May Release Notes",
         "What's new in {brand} v4.2: faster cold starts, dark mode polish, and webhook retries. Read full release notes at https://{dom}/changelog."),
        ("Top questions for you on {brand}",
         "Trending discussions this week: How do compilers optimize loops? Why do bridges sway? Unsubscribe from digest emails."),
        ("The {brand} Dispatch #{last4}",
         "Welcome back to our weekly newsletter! Dive into our feature interview and curated link list at https://{dom}/issue/{last4}."),
    ],
    "promo": [
        ("Weekend Flash Sale: {pct}% Off Everything!",
         "Save {pct}% sitewide with code SAVE{pct} at checkout. Free shipping on orders over $50. Offer ends Sunday at midnight. Unsubscribe here."),
        ("You left {item} in your cart!",
         "Still thinking about it? Your {item} is waiting in your cart. Complete your purchase today for {pct}% off! Manage email preferences."),
        ("New arrivals just dropped at {brand}",
         "Explore our latest seasonal collection — fresh styles starting at ${amt}. Shop now at https://{dom}/new. View in browser | Unsubscribe."),
        ("Exclusive member offer: ${amt} off your next order",
         "As a {brand} Rewards member, enjoy ${amt} off orders above $75 through {day}. Redeem online. Privacy Policy | Unsubscribe."),
        ("Final hours for {pct}% off {brand} Pro",
         "Upgrade to {brand} Pro annual today and save {pct}%. Offer expires at midnight! Click here to upgrade. Unsubscribe."),
        ("We miss you! Here's {pct}% off to come back",
         "It's been a while since your last visit to {brand}. Use promo code BACK{pct} before {day}. Manage subscription preferences."),
    ],
    "dev_notif": [
        ("[{repo}] Run failed: Build & Test - main (#{last4})",
         "Workflow Build & Test failed on branch main (commit 9f4c2a1). View job logs at https://{dom}/{repo}/actions/runs/{num}."),
        ("[{repo}] Pull request #{last4} merged",
         "{name} merged pull request #{last4}: Refactor cache invalidation. View diff at https://{dom}/{repo}/pull/{last4}."),
        ("[ISSUE] (CORE-{last4}) Memory spike in worker pool",
         "{name} assigned CORE-{last4} to you. Status changed from Open to In Progress. View issue: https://{dom}/browse/CORE-{last4}."),
        ("[{brand}] Alert: High CPU usage on prod-db-02",
         "Automated monitoring alert triggered at {time}: CPU utilization exceeded 92% for 5 minutes. View dashboard: https://{dom}/alerts/{num}."),
        ("Reminder: Weekly Planning @ {day} {time}",
         "Automated calendar reminder for Weekly Planning. Join video meeting: https://{dom}/meet/{num}. You are receiving this notification because you subscribed to reminders."),
        ("{brand}: {name} mentioned you in Q3 Spec",
         "{name} left a comment on Q3 Spec: \"Updated the latency table.\" Open document at https://{dom}/doc/{num}. Notification settings."),
    ],
    "social": [
        ("{brand}: {name} started following you",
         "{name} is now following your profile on {brand}. See their latest posts and 3 new notifications in the app. Unsubscribe."),
        ("You have 5 new notifications on {brand}",
         "{name} liked your photo and 2 others commented on your post. Open {brand} to view activity. Manage notification settings."),
        ("{brand}: Wish {name} a happy work anniversary",
         "{name} is celebrating 4 years at {brand}. Send a quick note in the app! Unsubscribe | Help Center."),
        ("{name} invited you to connect on {brand}",
         "Accept {name}'s invitation to join your network on {brand}: https://{dom}/in/{num}. This email was intended for you."),
    ],
    "ooo": [
        ("Automatic reply: Project Update",
         "Thank you for your email. I am currently out of the office until {day} with limited access to email. For urgent matters, please contact help@{dom}."),
        ("Out of Office Re: Quarterly Review",
         "I am away on annual leave and will not be checking email until next week. I will respond to your message upon my return."),
        ("Auto-Reply: Away on vacation",
         "Hello! I'm out of the office on vacation through {day}. If your request is time-sensitive, please reach out to {name} at team@{dom}."),
        ("Automatic reply: Out of office",
         "Thanks for reaching out. I am currently attending an offsite conference with intermittent email access and will reply when I return."),
        ("Out of Office: Parental Leave",
         "I am currently on parental leave and away from my inbox. Please direct all inquiries to ops@{dom}."),
        ("Auto-reply: On medical leave",
         "Thank you for your message. I am out of the office until {day} and unable to respond right away."),
    ],
    "ticket": [
        ("[Ticket #{num}] We received your support request",
         "Thank you for contacting {brand} Support. Your request (#{num}) has been received and is being reviewed by our team. Do not reply above this line."),
        ("Support Case #{num} created",
         "This is an automated confirmation that we logged your support ticket #{num}. Typical response time is within 1 business day."),
        ("[Request #{num}] Your ticket has been closed",
         "Your {brand} support request #{num} has been marked resolved. View history at https://{dom}/tickets/{num}."),
        ("Re: [Case #{num}] Automated status update",
         "Your case #{num} is currently in our queue. No further action is needed right now. Reply in the portal at https://{dom}/help."),
    ],
    "bounce": [
        ("Delivery Status Notification (Failure)",
         "Address not found. Your message wasn't delivered to nobody@{dom} because the remote server returned 550 5.1.1 User unknown."),
        ("Undeliverable: Quarterly report",
         "Mail Delivery Subsystem: Delivery to old.alias@{dom} failed permanently. The recipient mailbox is unavailable or full."),
        ("Returned mail: see transcript for details",
         "This is the mail system at host mail.{dom}. I'm sorry to inform you that your message could not be delivered to one or more recipients."),
        ("Delivery incomplete - temporary failure",
         "There was a temporary problem delivering your message to team@{dom}. Gmail will retry for 46 more hours."),
    ],
    "survey_legal_fin_travel": [
        ("How did we do? Rate your recent {brand} order",
         "We value your feedback! Take our quick 2-minute survey about your experience with {brand}. Start survey: https://{dom}/survey/{num}."),
        ("Your {brand} monthly statement is ready",
         "Your statement for account ending in {last4} is now available online. Minimum payment due: ${amt} by {day}. Log in at https://{dom}."),
        ("Updates to our Terms of Service and Privacy Policy",
         "We are updating our Privacy Policy and Terms of Service effective next month. No action is required on your part. Read the updated terms at https://{dom}/legal."),
        ("Check in now for your flight to {city}",
         "Online check-in is open for flight NW {last4} departing {day} at {time}. Confirmation code: AB{last4}. Get your boarding pass at https://{dom}/checkin."),
        ("Your hotel reservation #{num} is confirmed",
         "Thank you for booking with {brand} Hotels in {city}. Check-in: {day}. Confirmation #{num}. Manage booking at https://{dom}/stay/{num}."),
        ("Autopay scheduled for your {brand} bill",
         "An automatic payment of ${amt} will be drafted from account ending in {last4} on {day}. This is an automated reminder, do not reply."),
        ("Tell us about your recent support experience",
         "How satisfied were you with {brand} Support? Click a rating below to share your feedback. Unsubscribe from surveys."),
        ("Direct deposit alert: ${amt} posted",
         "A deposit of ${amt} has been credited to your {brand} checking account ending in {last4}. View activity at https://{dom}."),
    ],
}

# Multilingual automated templates across all 37 non-English languages.
# Each language has 8 paired templates interleaved by type:
#   [order0, order1, auth0, auth1, ooo0, ooo1, promo/receipt0, promo/receipt1]
# so even (half=0) and odd (half=1) splits BOTH cover all 4 automated types.
AUTO_MULTI = {
    "es": [
        ("Confirmación de tu pedido #{num}", "Gracias por tu compra en {brand}. Total cobrado: €{amt}. Te avisaremos cuando se envíe. No respondas a este correo automático."),
        ("Tu paquete de {brand} ha sido entregado", "El pedido #{num} fue entregado por {carrier}. Consulta el seguimiento en https://{dom}/track/{num}."),
        ("Tu código de verificación es {code}", "Introduce el código {code} para iniciar sesión en {brand}. Caduca en 10 minutos. Si no lo solicitaste, ignora este mensaje."),
        ("Alerta de seguridad: nuevo inicio de sesión", "Detectamos un nuevo acceso a tu cuenta {brand} desde {city}. Revisa la actividad en https://{dom}/sec."),
        ("Respuesta automática: Fuera de la oficina", "Gracias por tu correo. Estaré fuera de la oficina hasta el {day} con acceso limitado al correo electrónico."),
        ("Respuesta automática: De vacaciones", "Actualmente estoy de vacaciones y no revisaré mi buzón hasta {day}. Responderé a mi regreso."),
        ("Oferta flash: {pct}% de descuento hoy", "Usa el código DESC{pct} al pagar en {brand}. Envío gratis. Darse de baja de la newsletter en cualquier momento."),
        ("Tu extracto mensual está disponible", "Ya puedes consultar el extracto de tu cuenta terminada en {last4} en https://{dom}. Mensaje automático."),
    ],
    "de": [
        ("Ihre {brand}-Bestellung #{num} wurde versandt", "Ihr Paket ist mit {carrier} unterwegs und trifft voraussichtlich am {day} ein. Sendungsverfolgung: https://{dom}/t/{num}."),
        ("Zugestellt: Ihr {brand}-Paket #{num}", "Ihre Bestellung wurde heute von {carrier} zugestellt. Bestellübersicht: https://{dom}/orders/{num}."),
        ("Ihr Bestätigungscode lautet {code}", "Verwenden Sie {code}, um sich bei {brand} anzumelden. Der Code ist 10 Minuten gültig. Bitte nicht auf diese automatische E-Mail antworten."),
        ("Sicherheitswarnung: Neue Anmeldung", "Es wurde eine neue Anmeldung bei Ihrem {brand}-Konto aus {city} festgestellt. Aktivität prüfen: https://{dom}/sec."),
        ("Automatische Antwort: Abwesenheitsnotiz", "Vielen Dank für Ihre Nachricht. Ich bin bis {day} nicht im Büro und habe keinen Zugriff auf meine E-Mails."),
        ("Automatische Antwort: Im Urlaub", "Ich bin derzeit im Urlaub und beantworte Ihre E-Mail nach meiner Rückkehr am {day}."),
        ("Wochenend-Sale: {pct}% Rabatt auf alles!", "Nur bis Sonntag bei {brand} mit Code SALE{pct}. Jetzt shoppen: https://{dom}. Newsletter abmelden."),
        ("Zahlungsbeleg #{num} von {brand}", "Vielen Dank für Ihre Zahlung über €{amt} für Ihr Abo. Diese Nachricht wurde automatisch erstellt."),
    ],
    "fr": [
        ("Votre commande {brand} n° {num} a été expédiée", "Votre colis est en route avec {carrier}. Suivez votre livraison sur https://{dom}/suivi/{num}. Ne pas répondre à cet e-mail."),
        ("Votre colis {brand} a été livré", "La commande n° {num} a été déposée par {carrier}. Voir le récapitulatif sur https://{dom}/orders/{num}."),
        ("Votre code de vérification {brand} : {code}", "Saisissez le code {code} pour vous connecter. Ce code expire dans 10 minutes. Si vous n'êtes pas à l'origine de cette demande, ignorez ce message."),
        ("Réinitialisation de votre mot de passe", "Cliquez sur le lien suivant dans les 30 minutes pour réinitialiser votre mot de passe : https://{dom}/reset/{num}."),
        ("Réponse automatique : Absent du bureau", "Merci pour votre message. Je suis actuellement absent du bureau jusqu'au {day} et consulterai mes e-mails à mon retour."),
        ("Réponse automatique : En congés", "Je suis actuellement en congés avec un accès limité à ma messagerie jusqu'au {day}."),
        ("Vente flash : -{pct}% sur tout le site !", "Profitez de -{pct}% avec le code PROMO{pct} chez {brand}. Se désabonner de la newsletter à tout moment."),
        ("Votre reçu de paiement {brand} (€{amt})", "Votre paiement automatique de €{amt} a bien été effectué. Consultez votre facture en ligne sur https://{dom}."),
    ],
    "pt": [
        ("Seu pedido #{num} da {brand} saiu para entrega", "Sua encomenda com {carrier} deve chegar hoje. Rastreie em https://{dom}/r/{num}. Não responda a este e-mail automático."),
        ("Confirmação do pedido #{num} - {brand}", "Recebemos seu pedido de {item} (R${amt}). Acompanhe o status em https://{dom}/orders/{num}."),
        ("Seu código de verificação é {code}", "Use o código {code} para entrar na sua conta {brand}. Expira em 10 minutos. Mensagem automática."),
        ("Alerta de segurança: Novo acesso à sua conta", "Detectamos um novo login na sua conta {brand} em {city}. Verifique a atividade em https://{dom}/security."),
        ("Resposta automática: Fora do escritório", "Obrigado pelo contato. Estou fora do escritório até {day} e responderei assim que retornar."),
        ("Resposta automática: Em férias", "Estou em período de férias até {day}, sem acesso regular ao e-mail."),
        ("Promoção relâmpago: {pct}% OFF em todo o site!", "Aproveite {pct}% de desconto na {brand} usando o cupom OFF{pct}. Cancelar inscrição na newsletter."),
        ("Recibo de pagamento #{num} - {brand}", "Recebemos seu pagamento de R${amt} no cartão final {last4}. Este é um aviso automático."),
    ],
    "it": [
        ("Conferma del tuo ordine #{num} - {brand}", "Grazie per il tuo acquisto! Totale addebitato: €{amt}. Ti avviseremo alla spedizione. Non rispondere a questa email automatica."),
        ("Il tuo pacco {brand} è stato consegnato", "L'ordine #{num} è stato consegnato da {carrier}. Dettagli su https://{dom}/track/{num}."),
        ("Il tuo codice di verifica è {code}", "Inserisci {code} per accedere al tuo account {brand}. Il codice scade tra 10 minuti."),
        ("Avviso di sicurezza: nuovo accesso", "Rilevato un nuovo accesso al tuo account {brand} da {city}. Verifica su https://{dom}/sec."),
        ("Risposta automatica: Fuori ufficio", "Grazie per il messaggio. Sono attualmente fuori ufficio fino a {day} con accesso limitato alla posta elettronica."),
        ("Risposta automatica: In ferie", "Sono in ferie fino a {day} e risponderò al mio rientro."),
        ("Saldi lampo: {pct}% di sconto su tutto!", "Usa il codice SALDI{pct} su {brand}. Spedizione gratuita. Annulla iscrizione dalla newsletter."),
        ("La tua ricevuta {brand} (€{amt})", "Pagamento automatico di €{amt} registrato sulla carta che termina con {last4}."),
    ],
    "nl": [
        ("Je bestelling #{num} bij {brand} is verzonden", "Je pakket is onderweg met {carrier}. Volg je zending op https://{dom}/track/{num}. Niet beantwoorden."),
        ("Je {brand}-pakket #{num} is bezorgd", "Bestelling #{num} is afgeleverd door {carrier}. Bekijk je bestelling op https://{dom}/orders/{num}."),
        ("Je verificatiecode is {code}", "Gebruik code {code} om in te loggen bij {brand}. Geldig voor 10 minuten. Automatisch bericht."),
        ("Beveiligingsmelding: nieuwe aanmelding", "Er is ingelogd op je {brand}-account vanuit {city}. Controleer op https://{dom}/sec."),
        ("Automatisch antwoord: Afwezig", "Bedankt voor je bericht. Ik ben tot {day} niet op kantoor en lees mijn e-mail beperkt."),
        ("Automatisch antwoord: Met vakantie", "Ik ben op vakantie tot {day} en beantwoord je bericht na mijn terugkomst."),
        ("Flash sale: {pct}% korting op alles!", "Gebruik code KORTING{pct} bij {brand}. Afmelden voor de nieuwsbrief kan op elk moment."),
        ("Betalingsbewijs #{num} van {brand}", "Je automatische betaling van €{amt} is gelukt. Dit is een automatisch bericht."),
    ],
    "sv": [
        ("Din beställning #{num} från {brand} har skickats", "Ditt paket är på väg med {carrier}. Spåra leveransen på https://{dom}/track/{num}. Svara inte på detta automatiska meddelande."),
        ("Orderbekräftelse #{num} - {brand}", "Tack för din beställning hos {brand}! Totalt debiterat: ${amt}. Se status på https://{dom}."),
        ("Din verifieringskod är {code}", "Ange koden {code} för att logga in på {brand}. Koden gäller i 10 minuter."),
        ("Säkerhetsvarning: ny inloggning", "En ny inloggning på ditt {brand}-konto upptäcktes från {city}. Kontrollera på https://{dom}/sec."),
        ("Autosvar: Inte på kontoret", "Tack för ditt mejl. Jag är bortrest till {day} och svarar så snart jag är tillbaka."),
        ("Autosvar: På semester", "Jag har semester fram till {day} med begränsad tillgång till mejl."),
        ("Veckans nyhetsbrev från {brand} - {pct}% rabatt", "Läs nyheterna online på https://{dom}. Avregistrera dig från utskicket här."),
        ("Kvitto på din betalning #{num}", "Automatisk betalning på ${amt} till {brand} är genomförd. Svara inte på detta meddelande."),
    ],
    "da": [
        ("Din ordre #{num} fra {brand} er afsendt", "Din pakke er på vej med {carrier}. Spor pakken på https://{dom}/track/{num}. Svar ikke på denne automatiske mail."),
        ("Ordrebekræftelse #{num} - {brand}", "Tak for din bestilling hos {brand}. Beløb: ${amt}. Følg din ordre på https://{dom}."),
        ("Din bekræftelseskode er {code}", "Brug koden {code} til at logge ind på {brand}. Koden udløber om 10 minutter."),
        ("Sikkerhedsadvarsel: nyt login", "Der blev registreret et nyt login på din {brand}-konto fra {city}. Tjek aktivitet på https://{dom}/sec."),
        ("Automatisk svar: Ikke på kontoret", "Tak for din besked. Jeg er på ferie indtil {day} med begrænset adgang til e-mail."),
        ("Automatisk svar: Ferie", "Jeg er ude af kontoret frem til {day} og vender tilbage ved hjemkomst."),
        ("Flash-udsalg: Spar {pct}% hos {brand}", "Brug rabatkode SPAR{pct} ved kassen. Afmeld nyhedsbrevet når som helst."),
        ("Kvittering for betaling #{num}", "Din automatiske betaling på ${amt} til {brand} er registreret. Denne mail kan ikke besvares."),
    ],
    "no": [
        ("Bestillingen din #{num} fra {brand} er sendt", "Pakken din er på vei med {carrier}. Spor leveringen på https://{dom}/track/{num}. Ikke svar på denne automatiske meldingen."),
        ("Ordrebekreftelse #{num} - {brand}", "Takk for bestillingen hos {brand}. Totalt belastet: ${amt}. Se detaljer på https://{dom}."),
        ("Din bekreftelseskode er {code}", "Skriv inn {code} for å logge inn på {brand}. Koden er gyldig i 10 minutter."),
        ("Sikkerhetsvarsel: ny pålogging", "Vi oppdaget en ny innlogging på {brand}-kontoen din fra {city}. Se https://{dom}/sec."),
        ("Automatisk svar: Ute av kontoret", "Takk for e-posten. Jeg er borte fra kontoret frem til {day} og svarer når jeg er tilbake."),
        ("Automatisk svar: På ferie", "Jeg er på ferie til {day} med begrenset tilgang til e-post."),
        ("Helgetilbud: {pct}% rabatt hos {brand}", "Bruk kode TILBUD{pct} i kassen. Avmeld nyhetsbrevet når som helst."),
        ("Kvittering #{num} fra {brand}", "Automatisk trekk på ${amt} er fullført. Ikke svar på denne e-posten."),
    ],
    "ca": [
        ("La teva comanda #{num} de {brand} s'ha enviat", "El teu paquet està en camí amb {carrier}. Segueix l'enviament a https://{dom}/track/{num}. No responguis aquest correu automàtic."),
        ("Confirmació de comanda #{num} - {brand}", "Gràcies per la teva compra a {brand}. Import: €{amt}. Consulta l'estat a https://{dom}."),
        ("El teu codi de verificació és {code}", "Introdueix {code} per iniciar sessió a {brand}. Caduca en 10 minuts."),
        ("Alerta de seguretat: nou inici de sessió", "Hem detectat un nou accés al teu compte {brand} des de {city}. Revisa-ho a https://{dom}/sec."),
        ("Resposta automàtica: Fora de l'oficina", "Gràcies pel teu missatge. Estaré fora de l'oficina fins {day}."),
        ("Resposta automàtica: De vacances", "Estic de vacances fins {day} amb accés limitat al correu."),
        ("Rebaixes: {pct}% de descompte a {brand}", "Aprofita l'oferta fins diumenge. Donar-se de baixa del butlletí."),
        ("Rebut de pagament #{num} - {brand}", "Pagament automàtic de €{amt} completat. Correu automàtic, no responguis."),
    ],
    "pl": [
        ("Twoje zamówienie #{num} z {brand} zostało wysłane", "Paczka jest w drodze z {carrier}. Śledź przesyłkę: https://{dom}/track/{num}. Wiadomość automatyczna, nie odpowiadaj."),
        ("Potwierdzenie zamówienia #{num} - {brand}", "Dziękujemy za zakupy w {brand}! Kwota: ${amt}. Szczegóły na https://{dom}."),
        ("Twój kod weryfikacyjny to {code}", "Wpisz kod {code}, aby zalogować się do {brand}. Kod wygasa za 10 minut."),
        ("Alert bezpieczeństwa: nowe logowanie", "Wykryto nowe logowanie na Twoje konto {brand} z {city}. Sprawdź: https://{dom}/sec."),
        ("Odpowiedź automatyczna: Poza biurem", "Dziękuję za wiadomość. Jestem na urlopie do {day} i mam ograniczony dostęp do poczty."),
        ("Odpowiedź automatyczna: Urlop", "Jestem nieobecny w biurze do {day}. Odpowiem po powrocie."),
        ("Wyprzedaż: -{pct}% w {brand}!", "Skorzystaj z kodu RABAT{pct} na https://{dom}. Wypisz się z newslettera w dowolnym momencie."),
        ("Potwierdzenie płatności #{num} - {brand}", "Automatyczna płatność ${amt} została zaksięgowana. Nie odpowiadaj na tę wiadomość."),
    ],
    "ru": [
        ("Ваш заказ #{num} в {brand} передан в доставку", "Посылка в пути с {carrier}. Отследить доставку: https://{dom}/track/{num}. Это автоматическое уведомление, отвечать на него не нужно."),
        ("Заказ #{num} доставлен - {brand}", "Посылка от {brand} доставлена курьером {carrier}. Подробности: https://{dom}/orders/{num}."),
        ("Ваш код подтверждения: {code}", "Введите код {code} для входа в {brand}. Код действителен 10 минут. Если это были не вы, проигнорируйте письмо."),
        ("Оповещение безопасности: новый вход", "Выполнен вход в ваш аккаунт {brand} из {city}. Проверить активность: https://{dom}/sec."),
        ("Автоматический ответ: В отпуске", "Спасибо за письмо. Я нахожусь в отпуске до {day} и не имею доступа к почте."),
        ("Автоответ: Вне офиса", "В настоящее время я вне офиса до {day} и отвечу после возвращения."),
        ("Скидка {pct}% на всё в {brand}!", "Только сегодня по промокоду SALE{pct}. Отписаться от рассылки можно по ссылке внизу."),
        ("Чек об оплате #{num} от {brand}", "Списано ${amt} с карты, оканчивающейся на {last4}. Автоматическое сообщение, не отвечайте."),
    ],
    "uk": [
        ("Ваше замовлення #{num} від {brand} відправлено", "Посилка в дорозі з {carrier}. Відстеження: https://{dom}/track/{num}. Автоматичне повідомлення, не відповідайте."),
        ("Підтвердження замовлення #{num} - {brand}", "Дякуємо за покупку в {brand}! Сума: ${amt}. Деталі: https://{dom}."),
        ("Ваш код підтвердження: {code}", "Введіть {code} для входу в {brand}. Дійсний 10 хвилин."),
        ("Сповіщення безпеки: новий вхід", "Зафіксовано новий вхід у ваш обліковий запис {brand} з {city}. Перевірити: https://{dom}/sec."),
        ("Автовідповідь: Поза офісом", "Дякую за лист. Я у відпустці до {day} і відповім після повернення."),
        ("Автоматична відповідь: У відпустці", "Зараз я поза офісом до {day} без регулярного доступу до пошти."),
        ("Знижка {pct}% у {brand} тільки сьогодні!", "Детальніше на https://{dom}. Відписатися від розсилки."),
        ("Квитанція про оплату #{num} - {brand}", "Автоматичний платіж ${amt} успішно виконано. Не відповідайте на цей лист."),
    ],
    "cs": [
        ("Vaše objednávka #{num} z {brand} byla odeslána", "Zásilka je na cestě s {carrier}. Sledování: https://{dom}/track/{num}. Automatická zpráva, neodpovídejte."),
        ("Potvrzení objednávky #{num} - {brand}", "Děkujeme za nákup v {brand}. Částka: ${amt}. Stav na https://{dom}."),
        ("Váš ověřovací kód je {code}", "Zadejte kód {code} pro přihlášení do {brand}. Platnost 10 minut."),
        ("Bezpečnostní upozornění: nové přihlášení", "Zaznamenali jsme přihlášení k účtu {brand} z {city}. Zkontrolujte na https://{dom}/sec."),
        ("Automatická odpověď: Mimo kancelář", "Děkuji za zprávu. Do {day} jsem mimo kancelář s omezeným přístupem k e-mailu."),
        ("Automatická odpověď: Dovolená", "Jsem na dovolené do {day} a odpovím po návratu."),
        ("Sleva {pct}% v {brand} jen dnes!", "Nakupujte na https://{dom}. Odhlásit odběr newsletteru."),
        ("Potvrzení platby #{num} - {brand}", "Automatická platba ${amt} proběhla úspěšně. Neodpovídejte na tento e-mail."),
    ],
    "sk": [
        ("Vaša objednávka #{num} z {brand} bola odoslaná", "Balík je na ceste s {carrier}. Sledovanie: https://{dom}/track/{num}. Automatická správa, neodpovedajte."),
        ("Potvrdenie objednávky #{num} - {brand}", "Ďakujeme za nákup v {brand}. Suma: ${amt}. Detaily na https://{dom}."),
        ("Váš overovací kód je {code}", "Zadajte {code} pre prihlásenie do {brand}. Platí 10 minút."),
        ("Bezpečnostné upozornenie: nové prihlásenie", "Nové prihlásenie do účtu {brand} z {city}. Skontrolujte na https://{dom}/sec."),
        ("Automatická odpoveď: Mimo kancelárie", "Ďakujem za správu. Som na dovolenke do {day}."),
        ("Automatická odpoveď: Dovolenka", "Do {day} som mimo kancelárie s obmedzeným prístupom k e-mailu."),
        ("Zľava {pct}% v {brand}!", "Pozrite ponuku na https://{dom}. Odhlásiť sa z odberu."),
        ("Potvrdenie platby #{num} - {brand}", "Automatická platba ${amt} bola prijatá. Neodpovedajte na túto správu."),
    ],
    "hr": [
        ("Vaša narudžba #{num} iz {brand} je poslana", "Paket je na putu putem {carrier}. Praćenje: https://{dom}/track/{num}. Automatska poruka, ne odgovarajte."),
        ("Potvrda narudžbe #{num} - {brand}", "Hvala na kupnji u {brand}! Ukupno: ${amt}. Pratite na https://{dom}."),
        ("Vaš verifikacijski kod je {code}", "Unesite kod {code} za prijavu na {brand}. Vrijedi 10 minuta."),
        ("Sigurnosno upozorenje: nova prijava", "Zabilježena je nova prijava na vaš {brand} račun iz {city}. Provjerite: https://{dom}/sec."),
        ("Automatski odgovor: Izvan ureda", "Hvala na poruci. Izvan ureda sam do {day}."),
        ("Automatski odgovor: Godišnji odmor", "Na godišnjem sam odmoru do {day} bez pristupa e-pošti."),
        ("Popust {pct}% u {brand}!", "Iskoristite kod SALE{pct} na https://{dom}. Odjavi se s newslettera."),
        ("Potvrda plaćanja #{num} - {brand}", "Automatsko plaćanje od ${amt} je uspješno. Ne odgovarajte na ovu poruku."),
    ],
    "bg": [
        ("Вашата поръчка #{num} от {brand} е изпратена", "Пратката пътува с {carrier}. Проследяване: https://{dom}/track/{num}. Автоматично съобщение, не отговаряйте."),
        ("Потвърждение на поръчка #{num} - {brand}", "Благодарим за поръчката от {brand}. Сума: ${amt}. Детайли: https://{dom}."),
        ("Вашият код за потвърждение е {code}", "Въведете {code}, за да влезете в {brand}. Валиден е 10 минути."),
        ("Сигнал за сигурност: ново влизане", "Засечено е ново влизане във вашия профил {brand} от {city}. Проверете: https://{dom}/sec."),
        ("Автоматичен отговор: Извън офиса", "Благодаря за писмото. Извън офиса съм до {day}."),
        ("Автоматичен отговор: В отпуск", "В отпуск съм до {day} с ограничен достъп до електронната поща."),
        ("Намаление {pct}% в {brand}!", "Вижте офертите на https://{dom}. Отпишете се от бюлетина."),
        ("Разписка за плащане #{num} - {brand}", "Автоматичното плащане от ${amt} е прието. Не отговаряйте на това писмо."),
    ],
    "ro": [
        ("Comanda ta #{num} de la {brand} a fost expediată", "Coletul este în drum prin {carrier}. Urmărește livrarea: https://{dom}/track/{num}. Mesaj automat, nu răspundeți."),
        ("Confirmare comandă #{num} - {brand}", "Îți mulțumim pentru comanda {brand}! Total: ${amt}. Detalii pe https://{dom}."),
        ("Codul tău de verificare este {code}", "Folosește codul {code} pentru autentificare în {brand}. Expiră în 10 minute."),
        ("Alertă de securitate: conectare nouă", "Am detectat o autentificare nouă în contul {brand} din {city}. Verifică: https://{dom}/sec."),
        ("Răspuns automat: În afara biroului", "Mulțumesc pentru mesaj. Sunt plecat din birou până {day}."),
        ("Răspuns automat: În concediu", "Sunt în concediu până {day} și voi răspunde la întoarcere."),
        ("Reducere {pct}% la {brand}!", "Profită de ofertă pe https://{dom}. Dezabonare de la newsletter."),
        ("Chitanță plată #{num} - {brand}", "Plata automată de ${amt} a fost procesată. Mesaj automat, nu răspundeți."),
    ],
    "hu": [
        ("A(z) {brand} #{num} rendelését feladtuk", "A csomag úton van a {carrier} futárral. Követés: https://{dom}/track/{num}. Automatikus üzenet, ne válaszolj."),
        ("Rendelés visszaigazolás #{num} - {brand}", "Köszönjük a vásárlást a {brand} áruházban! Összeg: ${amt}. Részletek: https://{dom}."),
        ("Az ellenőrző kódod: {code}", "Add meg a(z) {code} kódot a {brand} bejelentkezéshez. 10 percig érvényes."),
        ("Biztonsági riasztás: új bejelentkezés", "Új bejelentkezést észleltünk a {brand} fiókodba innen: {city}. Ellenőrzés: https://{dom}/sec."),
        ("Automatikus válasz: Házon kívül", "Köszönöm az üzenetet. {day} napig szabadságon vagyok."),
        ("Automatikus válasz: Szabadságon", "Jelenleg szabadságon vagyok {day} napig, korlátozott e-mail hozzáféréssel."),
        ("{pct}% kedvezmény a {brand} oldalán!", "Használd a SALE{pct} kupont. Leiratkozás a hírlevélről."),
        ("Fizetési nyugta #{num} - {brand}", "A ${amt} összegű automatikus fizetés sikeres volt. Ne válaszolj erre az üzenetre."),
    ],
    "fi": [
        ("{brand}-tilauksesi #{num} on lähetetty", "Pakettisi on matkalla ({carrier}). Seuranta: https://{dom}/track/{num}. Automaattinen viesti, älä vastaa."),
        ("Tilausvahvistus #{num} - {brand}", "Kiitos tilauksestasi {brand}-kaupassa! Summa: ${amt}. Lisätiedot: https://{dom}."),
        ("Vahvistuskoodisi on {code}", "Syötä koodi {code} kirjautuaksesi {brand}-tilillesi. Voimassa 10 minuuttia."),
        ("Suojausvaroitus: uusi kirjautuminen", "Havaitsimme uuden kirjautumisen {brand}-tilillesi paikasta {city}. Tarkista: https://{dom}/sec."),
        ("Automaattinen vastaus: Poissa toimistolta", "Kiitos viestistäsi. Olen lomalla {day} asti."),
        ("Automaattinen vastaus: Lomalla", "Olen poissa toimistolta {day} saakka ja vastaan palattuani."),
        ("{pct}% alennus kaikesta {brand}-kaupassa!", "Osta nyt osoitteessa https://{dom}. Peruuta uutiskirjeen tilaus."),
        ("Kuitti maksustasi #{num} - {brand}", "Automaattinen maksu ${amt} on vastaanotettu. Automaattinen viesti, älä vastaa."),
    ],
    "el": [
        ("Η παραγγελία σας #{num} από {brand} απεστάλη", "Το δέμα σας είναι καθ' οδόν με {carrier}. Παρακολούθηση: https://{dom}/track/{num}. Αυτόματο μήνυμα, μην απαντήσετε."),
        ("Επιβεβαίωση παραγγελίας #{num} - {brand}", "Ευχαριστούμε για την αγορά σας από {brand}. Σύνολο: €{amt}. Λεπτομέρειες: https://{dom}."),
        ("Ο κωδικός επαλήθευσής σας είναι {code}", "Χρησιμοποιήστε το {code} για είσοδο στο {brand}. Ισχύει για 10 λεπτά."),
        ("Ειδοποίηση ασφαλείας: νέα σύνδεση", "Εντοπίστηκε νέα σύνδεση στον λογαριασμό {brand} από {city}. Ελέγξτε: https://{dom}/sec."),
        ("Αυτόματη απάντηση: Εκτός γραφείου", "Ευχαριστώ για το μήνυμά σας. Βρίσκομαι εκτός γραφείου έως {day}."),
        ("Αυτόματη απάντηση: Σε άδεια", "Βρίσκομαι σε άδεια μέχρι {day} χωρίς τακτική πρόσβαση στο email."),
        ("Έκπτωση {pct}% στο {brand}!", "Δείτε τις προσφορές στο https://{dom}. Κατάργηση εγγραφής."),
        ("Απόδειξη πληρωμής #{num} - {brand}", "Η αυτόματη πληρωμή των €{amt} ολοκληρώθηκε. Μην απαντήσετε σε αυτό το μήνυμα."),
    ],
    "tr": [
        ("{brand} #{num} numaralı siparişiniz kargoya verildi", "Paketiniz {carrier} ile yola çıktı. Takip: https://{dom}/track/{num}. Otomatik e-postadır, yanıtlamayın."),
        ("Sipariş onayı #{num} - {brand}", "{brand} alışverişiniz için teşekkürler! Toplam: ${amt}. Detaylar: https://{dom}."),
        ("Doğrulama kodunuz: {code}", "{brand} hesabınıza giriş için {code} kodunu girin. 10 dakika geçerlidir."),
        ("Güvenlik uyarısı: yeni oturum açma", "{city} konumundan {brand} hesabınıza yeni bir giriş yapıldı. İncele: https://{dom}/sec."),
        ("Otomatik yanıt: Ofis dışındayım", "Mesajınız için teşekkürler. {day} gününe kadar izinliyim ve e-postalarıma erişimim kısıtlı."),
        ("Otomatik yanıt: Tatildeyim", "{day} tarihine kadar ofis dışındayım, döndüğümde yanıt vereceğim."),
        ("{brand}'da %{pct} indirim fırsatı!", "Kod: INDIRIM{pct}. https://{dom} adresinden inceleyin. Abonelikten çık."),
        ("Ödeme makbuzu #{num} - {brand}", "${amt} tutarındaki otomatik ödemeniz alındı. Bu e-postayı yanıtlamayın."),
    ],
    "ar": [
        ("تم شحن طلبك #{num} من {brand}", "شحنتك في الطريق عبر {carrier}. تتبع الشحنة: https://{dom}/track/{num}. هذه رسالة تلقائية لا ترد عليها."),
        ("تأكيد الطلب #{num} من {brand}", "شكراً لتسوقك من {brand}. الإجمالي: ${amt}. عرض الطلب: https://{dom}."),
        ("رمز التحقق الخاص بك من {brand} هو {code}", "استخدم الرمز {code} لتسجيل الدخول. تنتهي صلاحية الرمز خلال 10 دقائق."),
        ("تنبيه أمني: تسجيل دخول جديد", "تم تسجيل دخول جديد إلى حسابك في {brand} من {city}. تحقق: https://{dom}/sec."),
        ("رد تلقائي: خارج المكتب", "شكراً لرسالتك. أنا حالياً خارج المكتب حتى يوم {day} وسأرد عند عودتي."),
        ("رد تلقائي: في إجازة", "أنا في إجازة سنوية حتى يوم {day} ولن أتمكن من قراءة البريد الإلكتروني."),
        ("خصم {pct}% لفترة محدودة في {brand}!", "تسوق الآن عبر https://{dom}. لإلغاء الاشتراك اضغط هنا."),
        ("إيصال الدفع #{num} من {brand}", "تم خصم ${amt} تلقائياً من بطاقتك المنتهية بـ {last4}. رسالة تلقائية."),
    ],
    "fa": [
        ("سفارش #{num} شما از {brand} ارسال شد", "بسته شما توسط {carrier} در راه است. پیگیری: https://{dom}/track/{num}. پیام خودکار است، پاسخ ندهید."),
        ("تأیید سفارش #{num} - {brand}", "از خرید شما از {brand} متشکریم. مبلغ کل: ${amt}. مشاهده: https://{dom}."),
        ("کد تأیید شما در {brand}: {code}", "برای ورود کد {code} را وارد کنید. تا ۱۰ دقیقه معتبر است."),
        ("هشدار امنیتی: ورود جدید به حساب", "ورود جدیدی به حساب {brand} شما از {city} ثبت شد. بررسی: https://{dom}/sec."),
        ("پاسخ خودکار: خارج از دفتر", "ممنون از ایمیل شما. تا {day} در مرخصی هستم و دسترسی محدودی به ایمیل دارم."),
        ("پاسخ خودکار: در مرخصی", "تا {day} در سفر هستم و پس از بازگشت پاسخ خواهم داد."),
        ("تخفیف {pct}% در {brand}!", "همین حالا خرید کنید: https://{dom}. لغو اشتراک خبرنامه."),
        ("رسید پرداخت #{num} - {brand}", "پرداخت خودکار ${amt} با موفقیت انجام شد. پیام خودکار است."),
    ],
    "he": [
        ("הזמנתך #{num} מ-{brand} נשלחה", "החבילה בדרך עם {carrier}. מעקב משלוח: https://{dom}/track/{num}. הודעה אוטומטית, אין להשיב."),
        ("אישור הזמנה #{num} - {brand}", "תודה שקנית ב-{brand}! סך הכול: ${amt}. פרטים ב-https://{dom}."),
        ("קוד האימות שלך ל-{brand} הוא {code}", "הזן את הקוד {code} להתחברות. הקוד תקף ל-10 דקות."),
        ("התראת אבטחה: התחברות חדשה", "זוהתה התחברות חדשה לחשבון {brand} שלך מ-{city}. בדוק ב-https://{dom}/sec."),
        ("מענה אוטומטי: מחוץ למשרד", "תודה על פנייתך. אני נמצא בחופשה עד {day}."),
        ("מענה אוטומטי: בחופשה", "אני מחוץ למשרד עד {day} עם גישה מוגבלת למייל."),
        ("מבצע בזק: {pct}% הנחה ב-{brand}!", "הזמן עכשיו ב-https://{dom}. להסרה מרשימת התפוצה."),
        ("קבלה על תשלום #{num} - {brand}", "תשלום אוטומטי בסך ${amt} בוצע בהצלחה. אין להשיב להודעה זו."),
    ],
    "hi": [
        ("आपका {brand} ऑर्डर #{num} भेज दिया गया है", "आपका पैकेज {carrier} के माध्यम से रास्ते में है। ट्रैक करें: https://{dom}/track/{num}। यह स्वचालित संदेश है, उत्तर न दें।"),
        ("ऑर्डर पुष्टिकरण #{num} - {brand}", "{brand} से खरीदारी के लिए धन्यवाद। कुल राशि: ${amt}। देखें: https://{dom}।"),
        ("आपका सत्यापन कोड {code} है", "{brand} में साइन इन करने के लिए {code} दर्ज करें। यह 10 मिनट में समाप्त हो जाएगा।"),
        ("सुरक्षा चेतावनी: नया साइन-इन", "{city} से आपके {brand} खाते में नया लॉगिन हुआ है। जाँच करें: https://{dom}/sec।"),
        ("स्वचालित उत्तर: कार्यालय से बाहर", "आपके ईमेल के लिए धन्यवाद। मैं {day} तक छुट्टी पर हूँ।"),
        ("स्वचालित उत्तर: अवकाश पर", "मैं {day} तक कार्यालय से बाहर हूँ और लौटने पर उत्तर दूँगा।"),
        ("{brand} सेल: {pct}% की छूट!", "अभी खरीदें https://{dom}। सदस्यता रद्द करें।"),
        ("भुगतान रसीद #{num} - {brand}", "${amt} का स्वचालित भुगतान प्राप्त हुआ। कृपया उत्तर न दें।"),
    ],
    "bn": [
        ("আপনার {brand} অর্ডার #{num} পাঠানো হয়েছে", "আপনার পার্সেল {carrier}-এর মাধ্যমে পথে আছে। ট্র্যাক করুন: https://{dom}/track/{num}। স্বয়ংক্রিয় বার্তা, উত্তর দেবেন না।"),
        ("অর্ডার নিশ্চিতকরণ #{num} - {brand}", "{brand}-এ কেনাকাটার জন্য ধন্যবাদ। মোট: ${amt}। বিস্তারিত: https://{dom}।"),
        ("আপনার যাচাইকরণ কোড {code}", "{brand}-এ লগ ইন করতে {code} ব্যবহার করুন। ১০ মিনিট মেয়াদ।"),
        ("নিরাপত্তা সতর্কতা: নতুন লগইন", "{city} থেকে আপনার {brand} অ্যাকাউন্টে নতুন লগইন হয়েছে। দেখুন: https://{dom}/sec।"),
        ("স্বয়ংক্রিয় উত্তর: অফিসের বাইরে", "আপনার ইমেলের জন্য ধন্যবাদ। আমি {day} পর্যন্ত ছুটিতে আছি।"),
        ("স্বয়ংক্রিয় উত্তর: ছুটিতে আছি", "আমি {day} পর্যন্ত অফিসের বাইরে আছি এবং ফিরে উত্তর দেব।"),
        ("{brand}-এ {pct}% ছাড়!", "এখনই কিনুন https://{dom}। আনসাবস্ক্রাইব করুন।"),
        ("পেমেন্ট রসিদ #{num} - {brand}", "${amt} স্বয়ংক্রিয় পেমেন্ট সম্পন্ন হয়েছে। উত্তর দেবেন না।"),
    ],
    "id": [
        ("Pesanan #{num} Anda dari {brand} telah dikirim", "Paket dalam perjalanan via {carrier}. Lacak di https://{dom}/track/{num}. Pesan otomatis, jangan membalas."),
        ("Konfirmasi pesanan #{num} - {brand}", "Terima kasih telah berbelanja di {brand}. Total: ${amt}. Lihat di https://{dom}."),
        ("Kode verifikasi {brand} Anda: {code}", "Masukkan kode {code} untuk masuk. Berlaku selama 10 menit."),
        ("Peringatan keamanan: login baru", "Login baru ke akun {brand} Anda terdeteksi dari {city}. Periksa: https://{dom}/sec."),
        ("Balasan otomatis: Di luar kantor", "Terima kasih atas email Anda. Saya sedang cuti hingga {day}."),
        ("Balasan otomatis: Sedang cuti", "Saya di luar kantor sampai {day} dengan akses email terbatas."),
        ("Flash Sale {brand}: Diskon {pct}%!", "Belanja sekarang di https://{dom}. Berhenti berlangganan newsletter."),
        ("Bukti pembayaran #{num} - {brand}", "Pembayaran otomatis sebesar ${amt} berhasil. Jangan membalas email ini."),
    ],
    "ms": [
        ("Pesanan #{num} anda dari {brand} telah dihantar", "Bungkusan sedang dihantar melalui {carrier}. Jejak di https://{dom}/track/{num}. E-mel automatik, jangan balas."),
        ("Pengesahan pesanan #{num} - {brand}", "Terima kasih kerana membeli-belah di {brand}. Jumlah: ${amt}. Lihat di https://{dom}."),
        ("Kod pengesahan {brand} anda ialah {code}", "Masukkan {code} untuk log masuk. Sah selama 10 minit."),
        ("Amaran keselamatan: log masuk baharu", "Log masuk baharu ke akaun {brand} anda dikesan dari {city}. Semak: https://{dom}/sec."),
        ("Balasan automatik: Di luar pejabat", "Terima kasih atas e-mel anda. Saya sedang bercuti sehingga {day}."),
        ("Balasan automatik: Bercuti", "Saya di luar pejabat sehingga {day} dan akan membalas sekembalinya."),
        ("Jualan Kilat {brand}: Diskaun {pct}%!", "Beli sekarang di https://{dom}. Berhenti melanggan."),
        ("Resit bayaran #{num} - {brand}", "Bayaran automatik ${amt} telah berjaya. Ini ialah e-mel automatik."),
    ],
    "vi": [
        ("Đơn hàng #{num} từ {brand} đã được gửi đi", "Kiện hàng đang trên đường giao qua {carrier}. Theo dõi tại https://{dom}/track/{num}. Email tự động, vui lòng không trả lời."),
        ("Xác nhận đơn hàng #{num} - {brand}", "Cảm ơn bạn đã mua hàng tại {brand}. Tổng cộng: ${amt}. Xem tại https://{dom}."),
        ("Mã xác minh {brand} của bạn là {code}", "Nhập mã {code} để đăng nhập. Mã có hiệu lực trong 10 phút."),
        ("Cảnh báo bảo mật: đăng nhập mới", "Phát hiện đăng nhập mới vào tài khoản {brand} từ {city}. Kiểm tra: https://{dom}/sec."),
        ("Trả lời tự động: Đang nghỉ phép", "Cảm ơn email của bạn. Tôi đang nghỉ phép đến {day}."),
        ("Trả lời tự động: Vắng mặt tại văn phòng", "Tôi không có mặt ở văn phòng đến {day} và sẽ phản hồi khi trở lại."),
        ("Giảm giá {pct}% tại {brand}!", "Mua ngay tại https://{dom}. Hủy đăng ký nhận bản tin."),
        ("Biên lai thanh toán #{num} - {brand}", "Thanh toán tự động ${amt} đã thành công. Vui lòng không trả lời email này."),
    ],
    "th": [
        ("คำสั่งซื้อ #{num} จาก {brand} จัดส่งแล้ว", "พัสดุของคุณอยู่ระหว่างการจัดส่งโดย {carrier} ติดตามได้ที่ https://{dom}/track/{num} อีเมลอัตโนมัติ ไม่ต้องตอบกลับ"),
        ("ยืนยันคำสั่งซื้อ #{num} - {brand}", "ขอบคุณที่สั่งซื้อสินค้าจาก {brand} ยอดรวม ${amt} ดูรายละเอียดที่ https://{dom}"),
        ("รหัสยืนยันตัวตน {brand} ของคุณคือ {code}", "กรอกรหัส {code} เพื่อเข้าสู่ระบบ หมดอายุภายใน 10 นาที"),
        ("แจ้งเตือนความปลอดภัย: การเข้าสู่ระบบใหม่", "พบการเข้าสู่ระบบบัญชี {brand} ของคุณจาก {city} ตรวจสอบที่ https://{dom}/sec"),
        ("ตอบกลับอัตโนมัติ: ไม่อยู่ที่สำนักงาน", "ขอบคุณสำหรับอีเมล ฉันลาพักร้อนจนถึง {day}"),
        ("ตอบกลับอัตโนมัติ: ลาพักร้อน", "ฉันไม่อยู่สำนักงานจนถึง {day} และจะตอบกลับเมื่อกลับมา"),
        ("ลดราคา {pct}% ที่ {brand}!", "ช้อปเลยที่ https://{dom} ยกเลิกการรับข่าวสาร"),
        ("ใบเสร็จรับเงิน #{num} - {brand}", "ชำระเงินอัตโนมัติจำนวน ${amt} เรียบร้อยแล้ว อีเมลอัตโนมัติไม่ต้องตอบกลับ"),
    ],
    "ja": [
        ("{brand} ご注文 #{num} 発送のお知らせ", "ご注文の商品を{carrier}にて発送いたしました。配送状況: https://{dom}/track/{num}。このメールは送信専用です。返信しないでください。"),
        ("{brand} ご注文確認 (#{num})", "ご注文ありがとうございます。合計金額: ${amt}。詳細: https://{dom}/orders/{num}。"),
        ("認証コードのお知らせ：{code}", "{brand}へのログイン用確認コードは {code} です。10分間有効です。心当たりがない場合は無視してください。"),
        ("セキュリティ通知：新しいデバイスからのログイン", "{city}から{brand}アカウントへの新しいログインが検出されました。https://{dom}/sec でご確認ください。"),
        ("【自動返信】不在のお知らせ", "ご連絡ありがとうございます。{day}まで休暇のため不在にしております。戻り次第ご返信いたします。"),
        ("【自動応答】夏季休暇のご案内", "現在休暇をいただいており、{day}までメールの確認ができません。"),
        ("【{brand}】週末限定 {pct}% OFF セール開催中！", "クーポンコード SAVE{pct} をご利用ください。配信停止はこちら: https://{dom}/unsub。"),
        ("{brand} お支払い領収書 (#{num})", "ご利用料金 ${amt} の決済が完了しました。自動送信メールのため返信はご遠慮ください。"),
    ],
    "zh": [
        ("您的{brand}订单 #{num} 已发货", "您的包裹已由{carrier}揽收，预计{day}送达。查看物流：https://{dom}/track/{num}。系统自动发送，请勿回复。"),
        ("{brand}订单确认通知 (#{num})", "感谢您在{brand}购物！实付金额：${amt}。查看订单：https://{dom}/orders/{num}。"),
        ("您的{brand}验证码是 {code}", "您正在登录{brand}，验证码 {code}，10分钟内有效。如非本人操作请忽略。"),
        ("安全提醒：检测到新设备登录", "您的{brand}账号刚刚在{city}登录，请前往 https://{dom}/sec 核实。"),
        ("自动回复：休假中", "感谢来信。我目前正在休假，预计{day}返回办公室，届时将尽快回复您。"),
        ("自动回复：不在办公室", "您好，我目前出差在外，{day}前无法及时查看邮件。"),
        ("{brand}限时特惠：全场{pct}%折扣！", "使用优惠码 SAVE{pct}，立即选购：https://{dom}。点击此处退订邮件。"),
        ("{brand}账单支付成功通知 (#{num})", "您已成功支付 ${amt}，交易号 #{num}。此为系统自动通知，请勿回复。"),
    ],
    "zh-hant": [
        ("您的{brand}訂單 #{num} 已出貨", "您的包裹已由{carrier}寄出，預計{day}送達。查詢進度：https://{dom}/track/{num}。此為系統自動發送，請勿回覆。"),
        ("{brand}訂單確認通知 (#{num})", "感謝您在{brand}訂購！總金額：${amt}。查看詳情：https://{dom}/orders/{num}。"),
        ("您的{brand}驗證碼是 {code}", "請輸入驗證碼 {code} 完成登入，10分鐘內有效。如非本人操作請忽略。"),
        ("安全通知：偵測到新裝置登入", "您的{brand}帳號於{city}登入，請至 https://{dom}/sec 確認。"),
        ("自動回覆：休假通知", "感謝您的來信。我目前不在辦公室，將於{day}返回後儘速回覆。"),
        ("自動回覆：公出不在辦公室", "您好，我目前休假中，預計{day}後回覆您的郵件。"),
        ("{brand}限時優惠：全館{pct}%折扣！", "立即前往 https://{dom} 選購。如需退訂電子報請點此。"),
        ("{brand}付款收據 (#{num})", "已完成自動扣款 ${amt}。此為系統自動通知，請勿回覆。"),
    ],
    "ko": [
        ("[{brand}] 주문하신 상품(#{num})이 배송 완료되었습니다", "주문번호 {num} 상품이 문 앞에 배송되었습니다. 조회: https://{dom}/track/{num}. 본 메일은 발신전용입니다."),
        ("[{brand}] 주문 확인 안내 (#{num})", "{brand}에서 주문해 주셔서 감사합니다. 결제 금액: ${amt}. 확인: https://{dom}."),
        ("{brand} 인증 코드: {code}", "로그인 인증번호 {code}를 입력해 주세요. 10분간 유효합니다. 본인이 요청하지 않았다면 무시하세요."),
        ("보안 알림: 새 기기에서 로그인됨", "{city}에서 {brand} 계정 로그인이 감지되었습니다. https://{dom}/sec 에서 확인하세요."),
        ("[자동 회신] 부재중 안내", "메일 감사합니다. {day}까지 휴가 중이라 회신이 어렵습니다. 복귀 후 답변드리겠습니다."),
        ("[자동 응답] 휴가 부재중", "현재 {day}까지 부재중으로 이메일 확인이 어렵습니다."),
        ("{brand} 주말 특가 {pct}% 할인!", "https://{dom}에서 확인하세요. 수신 거부는 하단 링크를 이용해 주세요."),
        ("[{brand}] 결제 영수증 안내 (#{num})", "${amt} 결제가 완료되었습니다. 본 메일은 자동 발송되어 회신되지 않습니다."),
    ],
    "tl": [
        ("Naipadala na ang iyong {brand} order #{num}", "Nasa biyahe na ang iyong parcel via {carrier}. I-track sa https://{dom}/track/{num}. Awtomatikong mensahe ito, huwag sumagot."),
        ("Kumpirmasyon ng order #{num} - {brand}", "Salamat sa iyong pagbili sa {brand}. Kabuuan: ${amt}. Tingnan sa https://{dom}."),
        ("Ang iyong {brand} verification code ay {code}", "Ilagay ang {code} upang mag-sign in. Mawawalan ito ng bisa sa loob ng 10 minuto."),
        ("Alerto sa seguridad: bagong sign-in", "May bagong pag-login sa iyong {brand} account mula sa {city}. Suriin: https://{dom}/sec."),
        ("Auto-reply: Wala sa opisina", "Salamat sa iyong email. Naka-leave ako hanggang {day}."),
        ("Awtomatikong sagot: Nasa bakasyon", "Wala ako sa opisina hanggang {day} at sasagot pagbalik ko."),
        ("Flash Sale sa {brand}: {pct}% diskwento!", "Mamili ngayon sa https://{dom}. Mag-unsubscribe dito."),
        ("Resibo ng bayad #{num} - {brand}", "Natanggap na ang awtomatikong bayad na ${amt}. Huwag sumagot sa mensaheng ito."),
    ],
    "sw": [
        ("Oda yako #{num} kutoka {brand} imetumwa", "Kifurushi chako kiko njiani kupitia {carrier}. Fuatilia kwenye https://{dom}/track/{num}. Ujumbe wa kiotomatiki, usijibu."),
        ("Uthibitisho wa oda #{num} - {brand}", "Asante kwa kununua {brand}. Jumla: ${amt}. Angalia kwenye https://{dom}."),
        ("Nambari yako ya uthibitisho ya {brand} ni {code}", "Tumia nambari {code} kuingia. Inatumika kwa dakika 10."),
        ("Tahadhari ya usalama: kuingia upya", "Kuingia upya kwenye akaunti yako ya {brand} kutoka {city}. Kagua: https://{dom}/sec."),
        ("Jibu la kiotomatiki: Nje ya ofisi", "Asante kwa barua pepe yako. Nipo likizo hadi {day}."),
        ("Jibu la kiotomatiki: Likizoni", "Sipo ofisini hadi {day} na nitajibu nitakaporudi."),
        ("Punguzo la {pct}% katika {brand}!", "Nunua sasa kwenye https://{dom}. Jiondoe kwenye orodha hapa."),
        ("Risiti ya malipo #{num} - {brand}", "Malipo ya kiotomatiki ya ${amt} yamekamilika. Usijibu ujumbe huu."),
    ],
}


def generate(rng, lang, day_names, names, times, half):
    """Generates one synthetic automated (no-reply) message: (subject, body)."""
    brand = rng.choice(BRANDS)
    carrier = rng.choice(CARRIERS)
    item = rng.choice(ITEMS)
    city = rng.choice(CITIES)
    repo = rng.choice(REPOS)
    dom = rng.choice(DOMAINS)
    day = rng.choice(day_names)
    name = rng.choice(names)
    time = rng.choice(times)
    num = str(rng.randint(10000, 999999))
    last4 = str(rng.randint(1000, 9999))
    code = str(rng.randint(100000, 999999))
    track = f"1Z{rng.randint(100000000, 999999999)}"
    amt = f"{rng.randint(8, 399)}.{rng.choice(['00', '49', '50', '90', '95', '99'])}"
    pct = str(rng.choice([15, 20, 25, 30, 40, 50, 60]))

    def fill(s):
        return (
            s.replace("{brand}", brand)
            .replace("{carrier}", carrier)
            .replace("{item}", item)
            .replace("{city}", city)
            .replace("{repo}", repo)
            .replace("{dom}", dom)
            .replace("{day}", day)
            .replace("{name}", name)
            .replace("{time}", time)
            .replace("{num}", num)
            .replace("{last4}", last4)
            .replace("{code}", code)
            .replace("{track}", track)
            .replace("{amt}", amt)
            .replace("{pct}", pct)
        )

    if lang == "en":
        cat = rng.choice(list(AUTO_EN))
        pool = AUTO_EN[cat]
    else:
        pool = AUTO_MULTI.get(lang, AUTO_EN["order"])

    if half is not None:
        sub = [x for i, x in enumerate(pool) if i % 2 == half]
        if sub:
            pool = sub
    subj, body = rng.choice(pool)
    return fill(subj), fill(body)
