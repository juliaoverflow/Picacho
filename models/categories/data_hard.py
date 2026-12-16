"""Hard Primary and adversarial disambiguation templates for Sift Categories.

Generates realistic human Primary emails that overlap lexically with automated
categories (travel, finance, orders, sales, newsletters, work/formal/medical/
recruiting/support/forwarded mail), so the model learns that personal/human
senders + conversational structure without bulk headers stay in Primary.

Every template list has >= 4 entries so even/odd splitting (`half=0` vs `half=1`)
gives strictly disjoint held-out wordings.
"""

# Human Primary templates in English, grouped by the confuser topic they touch.
# Format: "subject || preview"
HARD_PRIMARY_EN = {
    "travel_talk": [
        "Booked our trip to {city}! || I just reserved our flights and a small hotel near downtown. Confirmation is {order}, arriving {day} evening.",
        "Hotel ideas for {city} || Found three nice places near the train station for under {price} a night. Let me know which one you prefer!",
        "Flight times for {day} || My flight lands around 6:15 PM at Terminal 2. Should I grab a cab straight to the hotel or meet you for dinner?",
        "Train tickets to {city} || I went ahead and bought both of our train tickets for {day} morning. We're in Coach 4, seats 21 and 22.",
        "Car rental for the weekend || Reserved an SUV from the airport for {day} through Sunday. Total came to {price}, we can split it later.",
        "Checking in before your trip || Safe travels to {city}! Text me once you clear customs and get settled into your Airbnb.",
        "Re: Conference travel itinerary || Thanks, I'll book the morning departure so I make it before the 2 PM session. See you at the hotel.",
        "Airbnb check-in details || The host sent the lockbox code for our place in {city}. We can drop bags off after 2 PM on {day}.",
    ],
    "finance_talk": [
        "Splitting dinner and the hotel ({price}) || Hey! Your share of Friday's dinner and the cabin came to {price}. Just send it over whenever is easy.",
        "Invoice #{order} for {topic} || Hi {name}, attached is my invoice for this month's consulting work ({price}, net 30). Let me know if you need anything else.",
        "Your tax return draft is ready || Hi {name}, I finished preparing your federal and state tax returns. Please review the PDF before I submit.",
        "Re: Rent transfer || Just confirming the wire transfer of {price} hit my bank account this morning. Thanks as always!",
        "Question about the budget & invoice || Quick question — should we bill the {price} expense under Q4 or wait until next month's statement?",
        "Did the bank transfer go through? || I sent {price} via bank transfer on {day} for the shared supplies. Let me know if it landed in your account.",
        "Re: Credit card reimbursement || Attached are the receipts from the client trip totaling {price}. Can finance reimburse that on the next payroll run?",
        "Updated fee estimate || Hi {name}, based on the extra revisions, the revised estimate is {price}. Happy to jump on a quick call to walk through it.",
    ],
    "promo_talk": [
        "Huge {pct}% off sale at {brand} right now! || Remember that {item} you were eyeing? It's {pct}% off with free shipping until midnight — thought I'd let you know!",
        "Do you have a discount code for {brand}? || I'm about to order a new {item} and wondered if your referral coupon still works.",
        "Saw this deal and thought of you || {brand} is running a clearance sale on {item} for {price}. Might be worth grabbing before they sell out.",
        "Worth upgrading to the annual plan? || They offered {pct}% off if we switch our team billing to annual. What do you think, should we do it?",
        "Gift ideas for {name} || Looking at a {item} or a gift card from {brand}. Everything is on sale this weekend anyway.",
        "Re: Black Friday list || Yeah I picked up the {item} while it was {pct}% off. Delivery is supposed to be {day}.",
    ],
    "order_talk": [
        "Package arrived at my door by mistake || Hey neighbor, the courier dropped off a box from {brand} with your name on it. Swing by tonight whenever you're home.",
        "Did the {item} arrive yet? || Tracking said it was delivered {day} afternoon, just making sure it didn't sit out in the rain.",
        "Mailed your jacket today || Dropped the box off at the post office this morning. Receipt says it should get to you by {day}.",
        "Re: Order #{order} replacement || Hi {name}, I checked with our warehouse team myself and sent out a replacement {item} today. Really sorry for the mix-up!",
        "Return label for the {item} || Hey, I printed the return shipping label and left it on the kitchen counter for you.",
        "Receipt for the team lunch || Here's the receipt from today's lunch ({price}) so you can attach it to the expense report.",
    ],
    "newsletter_talk": [
        "Loved this article on {topic} || Did you read the latest issue about {topic}? Thought of our conversation last week — definitely worth a read.",
        "Podcast episode recommendation || Just listened to a great episode on {topic} during my commute. Sending you the link in case you want to check it out.",
        "Interesting thread on {topic} || Someone posted a really thoughtful breakdown of {topic} online today. Sharing it here for Monday's discussion.",
        "Weekly notes from our team || Hey everyone, quick recap of what we finished on {topic} this week and what's lined up for {day}.",
    ],
    "work_formal": [
        "Follow-up on your visit || Hi {name}, your lab results came back completely normal. No changes needed — let's check in again in six months.",
        "Interview availability for Senior Engineer || Hi {name}, the team really enjoyed speaking with you. Are you free {day} afternoon for the final round?",
        "Re: Project quote || Hi {name}, we can build the custom setup for {price} with a three-week turnaround. Would you like to review samples first?",
        "Signed contract attached || Hi {name}, please find the countersigned agreement attached. Let me know if you need a paper copy mailed as well.",
        "Recommendation letter || Dear {name}, I would be glad to write a letter of recommendation for your application. Please send your updated CV by {day}.",
        "Re: Bug in the export tool || Hey {name}, thanks for sending those repro steps! I pushed a fix just now — mind refreshing and letting me know if it works?",
        "Apartment lease renewal || Hi {name}, your lease comes up in two months. Let me know if you'd like to renew for another year at the same rate.",
        "Re: Design review feedback || Thanks for the detailed notes on {topic}. I updated the mockups and left two questions for you before {day}'s sync.",
        "Keys and move-in details || Left the spare keys at the front desk under your name. Call me if you have any trouble getting into the garage.",
        "Call me when you get a chance || Nothing urgent at all, just wanted to catch up before the weekend. Hope work has been treating you well!",
        "Re: {topic} roadmap || Good catch on the timeline. Let's trim scope for {day} and move the secondary tasks to next sprint.",
        "Following up on our chat || Hi {name}, great meeting you yesterday! As promised, here are the slides on {topic} we talked about.",
        "Welcome to the team! || Hey {name}, really excited to have you starting on {day}! Let's grab coffee once you get settled in.",
        "Welcome aboard! || Hi {name}, glad you're joining us on {topic}. Feel free to reach out if you have any questions before your first day.",
        "Welcome back from vacation! || Hey {name}, hope you had a great trip to {city}! Let's catch up over lunch when you're free.",
        "Extra concert tickets for {day}? || Can't make the show {day} night anymore — paid {price} each for two seats, let me know if you want them.",
    ],
    "forwarded": [
        "Fwd: Your flight itinerary to {city} || Forwarding my flight details so you know when I land. Let's grab dinner near the hotel {day} night!",
        "Fwd: Receipt from {brand} || Hi {name}, forwarding this receipt ({price}) for reimbursement on our project account.",
        "Fwd: Reservation confirmed in {city} || Here is the hotel booking info for next week so you have the address and check-in time.",
        "Fwd: {topic} — thought you'd like this || Passing this along — the section halfway down on {topic} reminded me of what you're building.",
        "Fwd: Order #{order} confirmation || Forwarding the confirmation so you have the order number in case it gets delivered while I'm out.",
        "Fwd: Meeting agenda for {day} || See below for the notes from {name}. Let's sync for 10 minutes beforehand.",
    ],
    "short_casual": [
        "Dinner {day}? || ",
        "Quick question || Are you free for a 5-minute call around 3?",
        "Running 10 min late || Stuck in traffic, be there soon!",
        "Thanks! || ",
        "Coffee this week? || Let me know what day works best for you.",
        "Photos from the weekend || ",
    ],
}

# Multilingual hard Primary emails (conversational, formal, and commercial-topic talk).
HARD_PRIMARY_MULTI = {
    "es": [
        "¿Comemos el {day}? || ¡Hola! Voy a estar por el centro el {day} sobre las dos, avísame si te viene bien.",
        "Ya reservé los vuelos a {city} || Compré los billetes para el {day}, confirmación {order}. El hotel también está confirmado.",
        "Hotel y tren a {city} || Acabo de reservar el tren y el alojamiento para el {day}, te paso los horarios cuando quieras.",
        "Factura #{order} de octubre || Hola {name}, te adjunto mi factura por el trabajo de este mes ({price}). ¡Gracias!",
        "División de gastos ({price}) || Oye, tu parte de la cena y la casa rural son {price}. Hazme Bizum cuando puedas.",
        "Oferta del {pct}% en {brand} || Oye, el {item} que buscabas está con {pct}% de descuento hoy, te aviso por si te interesa.",
        "¿Te llegó el paquete de {brand}? || Me dijeron que el repartidor lo dejó en portería esta mañana, avísame cuando lo recojas.",
        "Seguimiento de tu consulta || Hola {name}, los análisis salieron totalmente normales. Nos vemos en la próxima revisión.",
        "Re: Presupuesto del proyecto || Gracias por enviarlo. Revisamos los detalles el {day} y te confirmamos.",
        "¡Bienvenido al equipo! || Hola {name}, qué alegría que empieces el {day}. Tomamos un café a primera hora.",
    ],
    "de": [
        "Urlaubsfotos & Rechnung für die Hütte || Hallo! Ich habe die Fotos hochgeladen und die Rechnung aufgeteilt — dein Anteil sind {price}.",
        "Flug nach {city} gebucht || Ich habe unseren Flug für {day} gebucht, Buchungscode {order}. Wann treffen wir uns am Flughafen?",
        "Zugtickets und Hotel für {city} || Habe gerade die Bahntickets für {day} besorgt ({price} pro Person). Freue mich schon!",
        "Re: Angebot für {topic} || Hallo {name}, vielen Dank für das Gespräch. Im Anhang sende ich Ihnen das überarbeitete Angebot über {price}.",
        "Rückmeldung zu Ihrem Befund || Guten Tag, Ihre Blutwerte liegen nun vor und sind alle im Normbereich. Viele Grüße!",
        "Kaffee am {day}? || Hey, bist du am {day} Nachmittag in der Stadt? Lass uns gern kurz auf einen Kaffee treffen.",
        "Re: Bestellung #{order} || Hallo {name}, ich habe persönlich im Lager nachgesehen und den Ersatz heute verschickt.",
        "Willkommen im Team! || Hallo {name}, schön dass du ab {day} dabei bist! Lass uns morgens kurz zusammensitzen.",
    ],
    "fr": [
        "Bonjour ! On se retrouve {day} ? || Bonjour {name}, ça te dit un café {day} après-midi vers 16h ? Bon courage pour la semaine !",
        "Billets de train pour {city} || J'ai pris nos billets pour {day} matin. On est dans la voiture 12, places côte à côte.",
        "Vol et hôtel pour {city} || Je viens de réserver notre vol et l'hôtel pour {day} ({price} chacun). On en reparle ce soir !",
        "Facture n°{order} pour {topic} || Bonjour {name}, vous trouverez ci-joint ma facture de {price} pour les prestations du mois.",
        "Note d'honoraires du trimestre || Bonjour, veuillez trouver ci-joint notre note d'honoraires de {price} pour le suivi du dossier.",
        "Promo de {pct}% chez {brand} || Salut, le {item} dont on parlait est à -{pct}% aujourd'hui, je te préviens au cas où !",
        "Suite à votre visite || Bonjour {name}, vos résultats d'analyses sont tout à fait normaux. Aucun changement nécessaire.",
        "Re: Contrat signé || Merci beaucoup, je viens de vous renvoyer le document signé. Bonne journée !",
    ],
    "pt": [
        "Churrasco no {day} || Fala! Vamos fazer um churrasco lá em casa no {day} às 13h, consegue vir?",
        "Divisão do jantar ({price}) || Oi! Sua parte do jantar e do hotel deu {price}. Pode mandar no Pix quando puder.",
        "Passagens para {city} || Reservei nossos voos para {day}, código {order}. Me avisa o horário que você chega.",
        "Hotel em {city} confirmado || Fechei nossa reserva no hotel perto do centro para {day} por {price}.",
        "Nota fiscal #{order} || Olá {name}, segue em anexo a nota fiscal dos serviços deste mês no valor de {price}.",
        "Promoção na {brand} || Oi! Aquele {item} que você queria está com {pct}% de desconto hoje, corre lá!",
        "Re: Orçamento do projeto || Olá {name}, conseguimos entregar tudo por {price} em três semanas. Posso mandar os detalhes?",
        "Bem-vindo ao time! || Oi {name}, muito feliz que você começa na {day}! Vamos tomar um café às 10h.",
    ],
    "it": [
        "Ciao! Ci vediamo {day}? || Ciao, passo in ufficio {day} mattina verso le 10, prendiamo un caffè insieme?",
        "Biglietti per {city} || Ho prenotato il treno per {day} mattina, codice {order}. Ci troviamo in stazione!",
        "Volo e albergo per {city} || Ho appena prenotato il volo per {day} ({price} a testa). Ti mando i dettagli su WhatsApp.",
        "Fattura n. {order} || Ciao {name}, in allegato la fattura per la consulenza di questo mese ({price}). Grazie!",
        "Divisione cena ({price}) || Ciao! Per la cena di ieri sera sono {price} a testa, mandameli quando puoi.",
        "Sconto del {pct}% da {brand} || Ehi, il {item} che cercavi è scontato del {pct}% solo oggi, te lo segnalo!",
        "Re: Preventivo || Buongiorno, grazie per la risposta. Confermiamo l'importo di {price} per la consegna prevista {day}.",
        "Benvenuto nel team! || Ciao {name}, siamo felici che tu inizi {day}! Ci sentiamo lunedì mattina.",
    ],
    "nl": [
        "Afspraak {day} || Hoi {name}, lukt het jou om {day} om 14:00 even te bellen over {topic}?",
        "Vlucht naar {city} geboekt || Ik heb de tickets voor {day} geregeld, totaal was {price} per persoon. Tikkie komt eraan!",
        "Hotel en trein naar {city} || Ik heb ons hotel en de trein voor {day} geboekt ({price}). Laat weten of de tijd goed uitkomt!",
        "Factuur #{order} || Beste {name}, bijgevoegd mijn factuur van {price} voor het werk van deze maand. Alvast bedankt!",
        "Kosten etentje ({price}) || Hoi! Jouw deel voor het etentje van gisteren is {price}. Maak maar over wanneer het uitkomt.",
        "Korting bij {brand} || Hey, die {item} die je zocht is vandaag met {pct}% korting, dacht ik geef het even door!",
        "Re: Offerte || Bedankt voor je bericht! Het voorstel ziet er goed uit, laten we {day} even afstemmen.",
        "Welkom bij het team! || Hoi {name}, super leuk dat je {day} begint! Zullen we om 10 uur even koffie drinken?",
    ],
    "pl": [
        "Spotkanie w {day} || Cześć! Czy pasuje Ci kawa w {day} po pracy koło 17?",
        "Bilety do {city} || Kupiłem nam bilety na {day}, wyszło po {price}. Prześlij proszę jak będziesz mieć chwilę.",
        "Lot i hotel w {city} || Zarezerwowałem nam lot i nocleg na {day} za {price}. Wyślę Ci szczegóły wieczorem.",
        "Faktura nr {order} || Cześć {name}, w załączniku przesyłam fakturę za ten miesiąc na kwotę {price}. Pozdrawiam!",
        "Rozliczenie za wyjazd ({price}) || Hej, za wspólny wyjazd wyszło po {price} na osobę. Przelej kiedy będziesz mógł.",
        "Promocja w {brand} || Hej, ten {item} o którym mówiłeś jest dziś {pct}% taniej, daję znać!",
        "Re: Wycena projektu || Dziękuję za przesłanie szczegółów. Możemy zacząć od poniedziałku, dam znać po spotkaniu.",
        "Witamy w zespole! || Cześć {name}, super że dołączasz od {day}! Złapmy się rano na kawę.",
    ],
    "ru": [
        "Встреча в {day} || Привет! Удобно созвониться в {day} в 15:00 по проекту?",
        "Билеты в {city} || Я купил билеты на {day}, с тебя {price}. Скинь на карту, когда будет удобно.",
        "Счёт за работу || Привет, {name}! Прикрепил акт и счёт на {price} за этот месяц. Подтверди, пожалуйста, получение.",
        "Re: Вопрос по заказу || Добрый день! Проверил лично на складе, отправим замену завтра утром.",
    ],
    "ja": [
        "来週の打ち合わせについて || お疲れ様です。{day}の14時からお時間いただけますでしょうか。",
        "請求書のお送り || お世話になっております。今月分の請求書（{price}）を添付いたします。ご確認のほどよろしくお願いいたします。",
        "週末のご飯どう？ || こんにちは！今週の{day}、空いてたら一緒にランチでもどうですか？",
        "Re: {city}出張のホテル || 予約ありがとうございます！フライトの時間が決まったらまた連絡しますね。",
    ],
    "zh": [
        "明天中午一起吃饭？ || 你好，明天中午12点有空吗？公司楼下新开了一家面馆，一起去试试。",
        "机票和酒店订好了 || 我已经订好{day}去{city}的机票和酒店了，人均{price}，回头转我就行。",
        "本月项目发票 || 你好，附件是本月的服务发票，金额{price}，请查收并安排付款，谢谢！",
        "Re: 周会安排 || 收到，我把资料整理好了，{day}开会前发给大家看。",
    ],
    "ko": [
        "주말에 시간 돼? || 안녕! 이번 {day} 오후에 커피 한잔할래?",
        "항공권 예약 완료 || {day}에 {city} 가는 항공권이랑 숙소 예약했어! 인당 {price} 나왔어.",
        "이번 달 정산서 보내드립니다 || 안녕하세요, 이번 달 작업분 인보이스({price}) 첨부드립니다. 확인 부탁드립니다.",
        "Re: 미팅 일정 확인 || 네, {day} 오후 2시 괜찮습니다. 그때 뵙겠습니다!",
    ],
    "ar": [
        "اجتماع الغد || مرحباً، هل يناسبك الاجتماع غداً الساعة الثالثة عصراً لمراجعة العرض؟",
        "تذاكر السفر إلى {city} || حجزت التذاكر والفندق ليوم {day}، المبلغ {price} لكل شخص.",
        "فاتورة المشروع || مرحباً {name}، مرفق فاتورة هذا الشهر بمبلغ {price}. شكراً لتعاونك.",
        "بخصوص الموعد || السلام عليكم، هل يمكن تأجيل اللقاء إلى يوم {day} صباحاً؟",
    ],
}

# Realistic work/clinic/small-business domains for human senders.
HUMAN_ORG_DOMAINS = [
    "northwind.io", "acme-corp.com", "pacificclinic.org", "oakwoodrecruiting.com",
    "herrera-arch.es", "studio-rossi.it", "brooks-cpa.com", "carterconsulting.co",
    "brightline-woodworks.com", "tinytool.io", "workplace.de", "univ-lyon.fr",
    "stanford.edu", "mit.edu", "ox.ac.uk", "eth-zurich.ch", "law-partners.com",
    "greenfield-design.co", "summit-ventures.io", "harbor-dental.org", "cedar-realty.com",
]

HUMAN_TITLES = ["Dr. ", "Prof. ", ""]

# Realistic small-business / human support local parts (distinct from bulk automated ones).
HUMAN_ROLE_LOCALS = ["hello", "info", "contact", "office", "studio", "support", "help", "sales", "billing", "hr", "jobs"]
