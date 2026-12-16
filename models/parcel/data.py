"""Synthetic mail generator for Vast Parcel v2.

Every number placed in a message is a valid carrier-format number from
`numbers.json` (which `tracking_numbers::track` finds as a candidate). The same
numbers appear as tracking numbers in shipping mail and as order, PO, invoice,
SKU, EAN, phone, legal-ID, meeting, booking, or URL numbers in other mail and
beside tracking numbers in shipping mail.

Slots:
- `{t}`: tracking number (positive, label 1)
- `{o}`: non-tracking number (negative, label 0)
- `{c}`: carrier name
- `{n}`: person name
- `{s}`: store / company name
- `{p}`: product name
- `{ph}`: pharmacy name
- `{a}`: airline flight code

All template pools are split 75/25 (every fourth held out) for honest
evaluation on unseen wording.
"""

import json
from pathlib import Path

import data_neg

NUMBERS = json.loads((Path(__file__).parent / "numbers.json").read_text(encoding="utf-8"))
DIGIT_10_12 = [n["number"] for n in NUMBERS if n["number"].isdigit() and 10 <= len(n["number"]) <= 12]
DIGIT_13_15 = [n["number"] for n in NUMBERS if n["number"].isdigit() and 13 <= len(n["number"]) <= 15]
ALL_NUMBERS = [n["number"] for n in NUMBERS]

CARRIERS = [
    "UPS", "FedEx", "DHL", "DHL Express", "USPS", "DPD", "Canada Post", "OnTrac",
    "LaserShip", "Amazon Logistics", "Royal Mail", "Parcelforce", "Evri", "Hermes",
    "La Poste", "Colissimo", "Chronopost", "Mondial Relay", "Correos", "SEUR",
    "PostNL", "bpost", "Poste Italiane", "BRT", "GLS", "InPost", "Poczta Polska",
    "PostNord", "Posti", "Swiss Post", "Correios", "Australia Post", "Purolator",
    "UniUni", "SpeedX", "Aramex", "Japan Post", "ヤマト運輸", "佐川急便",
    "顺丰速运", "中通快递", "菜鸟裹裹", "CJ대한통운", "한진택배", "우체국택배",
    "Почта России", "СДЭК", "Нова Пошта", "Yurtiçi Kargo", "Aras Kargo",
    "Packeta", "Zásilkovna", "Blue Dart", "Delhivery", "Ninja Van", "J&T Express",
]

NAMES = [
    "Sam", "Alex", "María", "Jonas", "Camille", "Giulia", "João", "Sven", "Ola",
    "Yuki", "Wei", "Minji", "Ivan", "Ayşe", "Priya", "Noah", "Emma", "Lukas",
    "Chloé", "Mateo", "Hannah", "Omar", "Sofia", "Daniel", "Katrin", "Marek",
]

# Labels under which a tracking number is given.
TRACK_LABELS = [
    "Tracking number", "Tracking #", "Tracking", "Tracking ID", "Tracking code",
    "Tracking No.", "Track your package", "Track your order", "Track order",
    "Track your order #", "Follow your order", "Order tracking number",
    "Order tracking #", "Track your shipment",
    "Track your parcel", "Shipment tracking number", "Your tracking number is",
    "{c} tracking number", "{c} tracking", "{c} Tracking #", "{c}", "Waybill",
    "Waybill number", "Air waybill", "AWB", "AWB #", "Consignment number",
    "Consignment ID", "Parcel number", "Parcel ID", "Shipment number",
    "Shipment ID", "Package ID", "Package number", "Return tracking number",
    "Return tracking", "Return label number", "Track & trace", "Track and trace",
    "Delivery tracking", "Tracking reference", "Carrier tracking number",
    "Courier tracking", "Dispatch number", "PRO number", "Bill of lading",
    "BOL number", "Master bill of lading",
    "Freight tracking", "Express waybill", "Box tracking", "Parcel barcode",
    "Sendungsnummer", "Sendungsverfolgung", "Paketnummer", "Trackingnummer",
    "Sendungsnummer {c}", "Sendungs-ID", "Paket-ID", "Frachtbriefnummer",
    "Retouren-Sendungsnummer", "Abholbereit",
    "Número de seguimiento", "Número de envío", "Código de seguimiento",
    "Localizador del envío", "N° de seguimiento", "Seguimiento {c}",
    "Numéro de suivi", "Numéro de colis", "Suivi du colis", "Numéro d'envoi",
    "Code de suivi", "N° de suivi {c}", "Référence colis",
    "Numero di tracciamento", "Codice di tracking", "Numero di spedizione",
    "Codice spedizione", "Tracciamento {c}", "Codice pacco",
    "Código de rastreio", "Código de rastreamento", "Número de rastreio",
    "Objeto", "Código do objeto", "Rastreamento {c}",
    "Track & Trace code", "Zendingnummer", "Pakketnummer", "Barcode van je pakket",
    "Track & Trace", "Volgnummer", "Bezorgcode",
    "Numer przesyłki", "Numer śledzenia", "Numer paczki", "Kod przesyłki",
    "Spårningsnummer", "Kolli-ID", "Sändningsnummer", "Kollinummer",
    "Sporingsnummer", "Seurantakoodi", "Lähetystunnus", "Forsendelsesnummer",
    "追跡番号", "お問い合わせ伝票番号", "伝票番号", "送り状番号", "配送伝票番号",
    "荷物番号", "お問い合わせ番号", "お荷物伝票番号",
    "运单号", "快递单号", "物流单号", "追踪号码", "包裹单号", "物流追蹤號碼",
    "快件单号", "託運單號",
    "운송장 번호", "송장번호", "배송 추적 번호", "운송장번호", "등기번호", "택배번호",
    "Трек-номер", "Номер отслеживания", "Номер отправления", "Трек номер посылки",
    "Накладная", "Код отслеживания",
    "Трек-номер відправлення", "Номер посилки", "Номер накладної",
    "Kargo takip numarası", "Takip numarası", "Gönderi numarası", "Kargo takip no",
    "Gönderi kodu",
    "رقم التتبع", "رقم الشحنة", "رقم البوليصة", "کد رهگیری", "מספר מעקב",
    "मार्ग संख्या", "ट्रैकिंग नंबर", "कूरियर नंबर",
    "Nomor resi", "No. Resi", "Nomor pelacakan", "Mã vận đơn", "Số vận đơn",
    "หมายเลขพัสดุ", "เลขพัสดุ",
    "Αριθμός αποστολής", "Κωδικός παρακολούθησης",
    "Číslo zásilky", "Sledovací číslo", "Číslo balíku",
    "Nyomkövetési szám", "Csomagszám", "Număr de urmărire", "AWB colet",
    "Broj pošiljke", "Номер на пратка",
]

# Labels under which a non-tracking number is given.
OTHER_LABELS = [
    "Order number", "Order #", "Order", "Order ID", "Purchase order", "PO #",
    "PO number", "Invoice", "Invoice number", "Invoice #", "Receipt number",
    "Receipt #", "Billing ID", "Statement number", "Customer number",
    "Customer ID", "Client ID", "Account number", "Account ID", "Account",
    "Account ending", "Member ID", "Membership ID", "Member number",
    "Loyalty number", "Partner ID", "Vendor ID", "Reference", "Reference number",
    "Ref #", "Booking reference", "Reservation number", "Confirmation number",
    "E-ticket", "Ticket number", "Ticket #", "Transaction ID", "Payment ID",
    "Wire transfer", "Transfer reference", "Routing number", "Case number",
    "Case #", "Incident #", "Support ticket", "Serial number", "Model number",
    "Policy number", "Claim number", "Contract number", "Gift card number",
    "Voucher code", "Coupon code", "Promo code", "Meeting ID", "Conference ID",
    "Webinar ID", "Call us at", "Phone", "Tel.", "Telephone", "Fax",
    "Support line", "Customer service", "WhatsApp", "Item number", "SKU",
    "UPC", "EAN", "ISBN", "GTIN", "Product code", "Part number", "IMEI",
    "Card number", "Rx #", "Prescription #", "Patient ID", "Meter number",
    "AWS Account", "GCP Project", "Request ID", "Trace ID", "Build #", "EIN",
    "ABN", "Company Reg No",
    "Bestellnummer", "Rechnungsnummer", "Kundennummer", "Auftragsnummer",
    "Vertragsnummer", "Telefon", "Artikelnummer", "Belegnummer", "HRB",
    "USt-IdNr.", "Steuernummer", "Reservierungsnummer",
    "Número de pedido", "Factura", "Número de cliente", "Referencia",
    "Teléfono", "Número de factura", "CIF", "NIF", "Código de producto",
    "Numéro de commande", "Facture", "Numéro client", "Référence",
    "Téléphone", "N° de facture", "SIRET", "SIREN", "Réf. article",
    "Numero d'ordine", "Fattura", "Codice cliente", "Telefono", "P.IVA",
    "Número do pedido", "Nota fiscal", "Número do cliente", "Telefone",
    "CNPJ", "CPF",
    "Ordernummer", "Factuurnummer", "Klantnummer", "Bestelnummer", "KvK",
    "Numer zamówienia", "Faktura nr", "Numer klienta", "Telefon", "NIP",
    "Kundnummer", "Fakturanummer", "Bestillingsnummer", "Tilausnumero", "Org.nr",
    "注文番号", "ご注文番号", "請求書番号", "お客様番号", "会員番号",
    "電話番号", "受付番号", "商品コード", "予約番号",
    "订单号", "订单编号", "发票号码", "客户编号", "会员号", "电话",
    "訂單編號", "货号", "交易单号",
    "주문 번호", "주문번호", "청구서 번호", "고객 번호", "회원번호", "전화",
    "예약번호", "상품코드",
    "Номер заказа", "Счёт №", "Номер клиента", "Телефон", "Номер договора",
    "ИНН", "ОГРН", "Номер замовлення",
    "Sipariş numarası", "Fatura numarası", "Müşteri numarası", "Telefon",
    "رقم الطلب", "رقم الفاتورة", "ऑर्डर नंबर", "Nomor pesanan", "Nomor faktur",
    "Mã đơn hàng", "Αριθμός παραγγελίας", "Číslo objednávky", "Číslo faktury",
    "IČO", "Rendelésszám", "Număr comandă",
]

LABEL_FORMS = [
    "{L}: {x}", "{L}: {x}", "{L} {x}", "{L}:\n{x}", "{L}\n{x}",
    "{L}:\n\n{x}", "{L}\n\n{x}", "{L} #{x}", "{L}：{x}",
    "{L} - {x}", "{L}: {x}.", "{L} ({x})", "{L} [{x}]", "{L}    {x}",
]

# Sentences giving a tracking number (forward, inverted, carrier-named,
# lifecycle, informal/human, multilingual).
TRACK_SENTENCES = [
    "Your package is on its way. Track it with {t}.",
    "Your parcel {t} is out for delivery today.",
    "Shipment {t} is delayed due to weather.",
    "Use {t} to follow your parcel on the {c} website.",
    "We handed your parcel to {c}; it can be tracked with {t}.",
    "Your package with tracking number {t} was delivered.",
    "{c} picked up shipment {t} this morning.",
    "Track shipment {t} at any time on our website.",
    "Your return {t} has been received by {c}.",
    "We received your return package via {c} ({t}).",
    "{t} is out for delivery today.",
    "{t} has been delivered to your front door.",
    "{t} is on its way and should arrive Thursday.",
    "{t} — Track your package on {c}.",
    "{t} | Follow your delivery status.",
    "{c} attempted delivery of {t} today. Reschedule delivery online.",
    "Your package {t} is waiting at the {c} parcel locker.",
    "Ready for pickup: parcel {t} at your local {c} Access Point.",
    "{c} has been notified to expect your package: {t}",
    "Shipping label created for shipment {t} via {c}.",
    "{c} waybill {t} requires customs clearance before delivery.",
    "Customs duties due for {c} parcel {t}.",
    "Your return shipment {t} was dropped off at {c}.",
    "Shipped via {c}: {t}",
    "Carrier: {c} — {t}",
    "{c} delivery scheduled for tomorrow ({t}).",
    "Signed for by {n}: {c} parcel {t} delivered.",
    "Left on porch: {c} shipment {t}.",
    "Hey {n}, I dropped the box off at {c} today. Number is {t}, should arrive Thursday.",
    "Hi {n}, I mailed the package via {c} this morning, here's the number: {t}.",
    "Sent the box back today! {c} {t}, let me know when it gets there.",
    "Just shipped it out with {c} ({t}). Should be there in 2 days.",
    "Dropped your parcel at the post office — {t}.",
    "Here is the return label number for the headphones: {t}",
    "Tracking for your replacement unit via {c}: {t}",
    "Your {c} parcel arrived at the sorting hub: {t}",
    "Delivery exception on {t}: address verification needed.",
    "Item {t} has been delivered to your mailbox.",
    "Postal item {t} is out for delivery today via {c}.",
    "Mailpiece {t} has arrived at your local post office.",
    "{c}: {t}",
    "Delivered via {c}: {t}",
    "Ihre Sendung {t} wird heute zugestellt.",
    "Ihr Paket {t} ist unterwegs.",
    "Abholbereit: {t} in Packstation 142.",
    "Ihr Paket {t} liegt im {c} Paketshop bereit.",
    "Ihre Retoure {t} wurde bei {c} abgegeben.",
    "Die Sendung {t} wurde erfolgreich zugestellt.",
    "Hallo {n}, habe das Paket heute bei {c} abgegeben, Nummer ist {t}.",
    "Tu envío {t} está en reparto.",
    "Puedes seguir tu paquete con el número {t}.",
    "{c} entregará hoy tu paquete con código {t}.",
    "Tu paquete {t} está listo para recogida en el punto {c}.",
    "Hemos entregado tu envío {t}.",
    "Votre colis {t} sera livré aujourd'hui.",
    "Suivez votre colis {t} sur le site de {c}.",
    "Votre envoi {t} sera livré demain entre 8h et 13h.",
    "Votre colis {t} vous attend dans votre Point Relais {c}.",
    "Bonjour {n}, j'ai posté le colis via {c}, voici le numéro : {t}.",
    "Il tuo pacco {t} è in consegna.",
    "La spedizione {t} è partita con {c}.",
    "Il pacco {t} è pronto per il ritiro presso il punto {c}.",
    "Sua encomenda {t} saiu para entrega.",
    "Acompanhe sua entrega {t} pelo site da {c}.",
    "Seu pacote {t} foi entregue hoje.",
    "Je pakket {t} wordt vandaag bezorgd.",
    "{c} bezorgt vandaag: {t}",
    "Je pakket {t} ligt klaar bij het {c} afhaalpunt.",
    "Twoja paczka {t} jest w drodze.",
    "Twoja przesyłka {t} jest gotowa do odbioru w Paczkomacie.",
    "Kurier {c} dostarczy dziś przesyłkę {t}.",
    "Ditt paket {t} levereras i dag.",
    "Ditt paket {t} finns att hämta hos ombud ({c}).",
    "Pakken din {t} er på vei med {c}.",
    "Pakettisi {t} on noudettavissa pakettiautomaatista.",
    "お荷物（{t}）は本日配達予定です。",
    "{c}のお荷物です。\n{t}\n明日午前中にお届け予定です。",
    "お荷物 {t} の配達が完了いたしました。",
    "伝票番号 {t} のお荷物は営業所でお預かりしています。",
    "您的包裹{t}正在派送中，请保持电话畅通。",
    "您的快件 {t} 正在派送，快递员将在今日送达。",
    "您的包裹 {t} 已到达丰巢快递柜，请及时取件。",
    "{c} 已揽收您的快件 {t}。",
    "고객님의 택배({t})가 배송 중입니다.",
    "상품이 오늘 도착 예정입니다. {t}",
    "{c} 택배 {t} 배송이 완료되었습니다.",
    "Ваша посылка {t} передана в доставку.",
    "Отправление {t} готово к выдаче в пункте {c}.",
    "Посылка {t} прошла таможенное оформление.",
    "Ваша посилка {t} прибула до відділення {c}.",
    "{t} numaralı kargonuz dağıtıma çıktı.",
    "{c} gönderiniz ({t}) şubeye ulaştı.",
    "تم شحن طردك عبر {c} برقم التتبع {t}.",
    "شحنتك {t} في طريقها للتسليم اليوم.",
    "आपका पार्सल {t} आज डिलीवरी के लिए निकला है।",
    "Paket Anda {t} sedang dalam perjalanan bersama {c}.",
    "Kiện hàng {t} đang được {c} giao đến bạn hôm nay.",
    "Vaše zásilka {t} je dnes doručována kurýrem {c}.",
    "A csomagod ({t}) ma kézbesítés alatt áll.",
    "Coletul tău {t} este în curs de livrare prin {c}.",
    "Το δέμα σας {t} παραδίδεται σήμερα με {c}.",
]

# Sentences giving a non-tracking number.
OTHER_SENTENCES = [
    "Thanks for your order {o}. We'll email you a tracking number when it ships.",
    "Your payment for invoice {o} was received.",
    "Please quote your customer number {o} when you contact us.",
    "Questions? Call us at {o}, Monday to Friday.",
    "Your booking {o} is confirmed. Check-in from 3 pm.",
    "We issued a refund for order {o}. It may take 5-10 days to appear.",
    "Your card ending in {o} was charged $45.10.",
    "Order {o} is being prepared and will ship soon.",
    "Your warranty for serial number {o} runs until 2028.",
    "Your support case {o} has been closed.",
    "Your order {o} has been confirmed and is being packed.",
    "Please reference PO #{o} on all billing correspondence.",
    "Leave a review for order {o} and tell us how your delivery went.",
    "Order {o} was cancelled at your request.",
    "Wire transfer {o} has been credited to your account.",
    "Dial {o} to reach our {s} helpdesk.",
    "Ihre Bestellung {o} ist bei uns eingegangen.",
    "Die Rechnung {o} ist beigefügt.",
    "Bei Fragen nennen Sie bitte Ihre Kundennummer {o}.",
    "Hemos recibido tu pedido {o}.",
    "La factura {o} está disponible en tu cuenta.",
    "Nous avons bien reçu votre commande {o}.",
    "Votre facture {o} est disponible dans votre espace client.",
    "Abbiamo ricevuto il tuo ordine {o}.",
    "Recebemos o seu pedido {o}.",
    "We hebben je bestelling {o} ontvangen.",
    "Otrzymaliśmy Twoje zamówienie {o}.",
    "Vi har tagit emot din beställning {o}.",
    "ご注文（{o}）を承りました。",
    "我们已收到您的订单{o}。",
    "주문({o})이 접수되었습니다.",
    "Мы получили ваш заказ {o}.",
    "{o} numaralı siparişiniz alındı.",
    "تم استلام طلبك رقم {o}.",
    "Pesanan Anda {o} telah kami terima.",
    "Đơn hàng {o} của bạn đã được xác nhận.",
    "Vaši objednávku č. {o} jsme přijali.",
]

# Subjects WITHOUT tracking numbers.
SHIP_SUBJECTS = [
    "Your order has shipped", "Your package is on the way", "Shipping confirmation",
    "Out for delivery", "Delivered: your package", "Delivery update",
    "Your parcel is coming", "Shipment notification", "Your return label",
    "Your {c} delivery", "Order dispatched", "Ready for pickup",
    "We missed you", "Action required: customs clearance",
    "Shipping label created", "Your return has been dropped off",
    "Update from {c}", "Package delivered", "Your shipment is delayed",
    "Sent the package", "Shipped it today", "Your order shipped in 2 boxes",
    "Ihre Bestellung wurde versandt", "Ihr Paket kommt heute", "Versandbestätigung",
    "Ihr Paket liegt in der Packstation", "Zustellbenachrichtigung",
    "Tu pedido ha sido enviado", "Confirmación de envío", "Tu pedido está en reparto",
    "Votre commande a été expédiée", "Votre colis arrive",
    "{c} : livraison prévue demain", "Votre colis est arrivé en Point Relais",
    "Il tuo ordine è stato spedito", "Il tuo pacco è in consegna",
    "Seu pedido foi enviado", "Sua encomenda saiu para entrega",
    "Je bestelling is verzonden", "Je pakket is onderweg",
    "Twoje zamówienie zostało wysłane", "Paczka czeka w Paczkomacie",
    "Din order har skickats", "Paketet är på väg",
    "ご注文の商品を発送しました", "発送のお知らせ", "宅急便お届け予定eメール",
    "您的订单已发货", "包裹派送中", "顺丰速运派件通知",
    "주문하신 상품이 발송되었습니다", "{c} 배송 안내",
    "Ваш заказ отправлен", "Посылка доставлена",
    "Siparişiniz kargoya verildi", "Kargonuz dağıtıma çıktı",
    "تم شحن طلبك", "Paket Anda sedang dikirim", "Zásilka je na cestě",
    "A csomagod úton van", "Coletul tău a fost expediat",
]

# Subjects WITH an embedded tracking number `{t}`!
SHIP_SUBJECTS_WITH_NUM = [
    "{c} Ship Notification, Tracking Number {t}",
    "{c} Shipment {t}: Out for delivery",
    "{c} Tracking {t} — Delivered",
    "Your package {t} is on its way",
    "Delivered: {c} parcel {t}",
    "Shipping confirmation: {t}",
    "Your {c} parcel {t} is ready for pickup",
    "Tracking update for {t}",
    "Sendung {t} wird heute zugestellt",
    "Versandbestätigung — Sendungsnummer {t}",
    "Colis {t} en cours de livraison",
    "Suivi {c} : {t}",
    "Envío {t} en reparto",
    "Spedizione {t} in consegna",
    "Przesyłka {t} jest w drodze",
    "追跡番号 {t} 配達完了のお知らせ",
    "快件 {t} 派送通知",
    "운송장 {t} 배송 출발 안내",
    "Посылка {t} передана в доставку",
    "Kargo takip {t} dağıtıma çıktı",
]

OTHER_SUBJECTS = [
    "Order confirmation", "Your invoice", "Payment received", "Your account",
    "Booking confirmed", "Your ticket", "Membership renewal",
    "Support request received", "Your warranty", "Your statement is ready",
    "Refund issued", "Your receipt", "Meeting details", "Your policy",
    "Thanks for your order", "Welcome!", "A note from {s}", "Quick question",
    "Bestellbestätigung", "Ihre Rechnung", "Kundenkonto",
    "Confirmación de pedido", "Tu factura", "Confirmation de commande",
    "Votre facture", "Conferma d'ordine", "Confirmação de pedido",
    "Orderbevestiging", "Potwierdzenie zamówienia", "Orderbekräftelse",
    "ご注文の確認", "订单确认", "주문 확인", "Подтверждение заказа",
    "Sipariş onayı", "",
]

# Inline multi-number lines where tracking and non-tracking appear on ONE line.
SAME_LINE_PAIRS = [
    "Order #: {o} | Tracking #: {t}",
    "Tracking #: {t} | Order #: {o}",
    "Shipment {t} (Order {o})",
    "Order {o} — Shipped via {c} {t}",
    "Tracking: {t}, Invoice: {o}",
    "Order {o} · {c} tracking {t}",
    "Waybill: {t} / PO #: {o}",
    "Package {t} for order #{o} (Customer {o})",
    "Parcel {t} for order {o}",
    "Shipment {t} for order #{o} via {c}",
    "Bestellung {o} | Sendungsnummer {t}",
    "Sendungsnummer {t} (Bestellnummer {o})",
    "Commande {o} · Numéro de suivi : {t}",
    "Pedido {o} | Seguimiento: {t}",
    "Ordine {o} - Tracciamento {t}",
    "注文番号 {o} / 伝票番号 {t}",
    "订单号：{o}，运单号：{t}",
    "주문번호 {o} / 운송장번호 {t}",
    "Заказ №{o}, трек-номер: {t}",
]

# HTML-to-text key-value tables mixing tracking and non-tracking numbers.
KV_TABLES = [
    "Carrier\n{c}\nTracking Number\n{t}\nOrder Number\n{o}",
    "Order\n{o}\nCarrier\n{c}\nTracking\n{t}",
    "Status\nShipped\nTracking #\n{t}\nInvoice #\n{o}",
    "Your Tracking Number\n\n{t}\n\nTrack Your Package\n\nOrder Details\nOrder #{o}",
    "Carrier:\n{c}\n{t}\nEstimated delivery: Friday\nOrder: {o}",
    "Shipment Details\nParcel ID\n{t}\nCustomer ID\n{o}\nPO #\n{o}",
    "Versanddienstleister\n{c}\nSendungsnummer\n{t}\nBestellnummer\n{o}",
    "Transporteur\n{c}\nNuméro de suivi\n{t}\nNuméro de commande\n{o}",
    "配送業者\n{c}\n伝票番号\n{t}\n注文番号\n{o}",
    "快递公司\n{c}\n运单号\n{t}\n订单号\n{o}",
    "택배사\n{c}\n운송장번호\n{t}\n주문번호\n{o}",
]

# Multi-package blocks (2-3 tracking numbers in one message).
MULTI_TRACK_BLOCKS = [
    "Box 1: {t}\nBox 2: {t}",
    "Package 1 of 2 ({c}): {t}\nPackage 2 of 2 ({c}): {t}",
    "Tracking numbers:\n- {t}\n- {t}",
    "Your order shipped in 2 parcels:\n{c}: {t}\n{c}: {t}",
    "Multiple shipments:\n{c}: {t}\n{c}: {t}",
    "Shipments: {t}, {t}",
    "Parcel 1: {t}\nParcel 2: {t}\nParcel 3: {t}",
    "Paket 1: {t}\nPaket 2: {t}",
    "Colis 1 : {t}\nColis 2 : {t}",
    "荷物1：{t}\n荷物2：{t}",
    "包裹1：{t}\n包裹2：{t}",
]

# Tracking URL lines (number inside a tracking URL).
TRACK_URLS = [
    "Track online: https://www.ups.com/track?tracknum={t}",
    "Track your package: https://www.fedex.com/fedextrack/?trknbr={t}",
    "https://tools.usps.com/go/TrackConfirmAction?tLabels={t}",
    "Follow your shipment: https://www.dhl.com/global-en/home/tracking.html?tracking-id={t}",
    "Track parcel: https://shop.example.test/tracking/{t}",
    "Suivez votre colis : https://www.laposte.fr/outils/suivre-vos-envois?code={t}",
    "Sendungsverfolgung: https://www.dhl.de/de/privatkunden/pakete-empfangen/verfolgen.html?piececode={t}",
]

GREETINGS = [
    "", "", "", "Hi {n},\n\n", "Hello {n},\n\n", "Dear {n},\n\n", "Hey {n},\n\n",
    "Hallo {n},\n\n", "Hola {n},\n\n", "Bonjour {n},\n\n", "Ciao {n},\n\n",
    "Olá {n},\n\n", "Cześć {n},\n\n", "{n}様\n\n", "{n}您好，\n\n",
    "안녕하세요 {n}님,\n\n", "Здравствуйте, {n}!\n\n", "Merhaba {n},\n\n",
]

PROGRESS_BARS = [
    "Ordered  •  Shipped  •  Out for Delivery  •  Delivered",
    "Ordered → Shipped → In Transit → Delivered",
    "[✓] Ordered   [✓] Shipped   [ ] Delivered",
]

SHIP_FILLER = [
    "Good news! Your order is on its way.", "Your items have been dispatched.",
    "Estimated delivery: 3-5 business days.", "Carrier: {c}", "Shipped via {c}",
    "Delivery scheduled for Friday.", "Left at: front door", "Ship to: {n}",
    "Signature may be required upon delivery.", "Track your package anytime.",
    "Ihr Paket ist unterwegs.", "Tu pedido está en camino.",
    "Votre colis est en route.", "Je pakket is onderweg.",
    "ご注文の商品を発送いたしました。", "您的订单已发货。",
    "상품이 발송되었습니다.", "Ваш заказ отправлен.",
]

FILLER = [
    "Thanks for shopping with {s}.", "Total: $45.10", "Subtotal: $39.90", "Qty: 2",
    "Need help? Visit our help center.",
    "This is an automated message, please don't reply.",
    "Vielen Dank für Ihren Einkauf.", "Gracias por tu compra.",
    "Merci de votre confiance.", "ご利用ありがとうございます。",
    "感谢您的惠顾。", "감사합니다.", "Спасибо за покупку!",
]

PLAIN_FOOTERS = [
    "", "", "\n\n© 2026 {s}, 500 Main St, Springfield, IL 62701",
    "\n\nUnsubscribe | Privacy Policy", "\n\n{s} GmbH, Hauptstraße 5, 10115 Berlin",
]


def split(items):
    """Training and held-out items: every fourth is held out."""
    return ([t for i, t in enumerate(items) if i % 4 != 3],
            [t for i, t in enumerate(items) if i % 4 == 3])


def parts(held_out=None):
    """All pools for training (`held_out=False`), held-out (`held_out=True`),
    or full final training (`held_out=None`)."""
    pools = dict(
        track_labels=TRACK_LABELS,
        other_labels=OTHER_LABELS,
        track_sentences=TRACK_SENTENCES,
        other_sentences=OTHER_SENTENCES,
        ship_subjects=SHIP_SUBJECTS,
        ship_subjects_num=SHIP_SUBJECTS_WITH_NUM,
        other_subjects=OTHER_SUBJECTS,
        same_line_pairs=SAME_LINE_PAIRS,
        kv_tables=KV_TABLES,
        multi_track=MULTI_TRACK_BLOCKS,
        track_urls=TRACK_URLS,
    )
    neg = data_neg.neg_pools(held_out=held_out)
    if held_out is None:
        pools.update(neg)
        return pools
    out = {k: split(v)[1 if held_out else 0] for k, v in pools.items()}
    out.update(neg)
    return out


def written(rng, number):
    """A number as mail writes it: whole, or long digit runs in groups of four."""
    if number.isdigit() and len(number) >= 16 and rng.random() < 0.3:
        groups = [number[i:i + 4] for i in range(0, len(number), 4)]
        if len(groups[-1]) < 2:
            groups[-2:] = [groups[-2][:2], groups[-2][2:] + groups[-1]]
        return " ".join(groups)
    return number


def _pick_num(rng, is_pos):
    if not is_pos and rng.random() < 0.25:
        pool = DIGIT_10_12 if rng.random() < 0.7 else DIGIT_13_15
        return written(rng, rng.choice(pool))
    return written(rng, rng.choice(ALL_NUMBERS))


def fill(rng, template):
    """Fill all template slots and return `(text, [(start, end, label)])`."""
    out, spans = [], []
    at = 0
    i = 0
    n = len(template)
    while i < n:
        if template[i] == "{":
            close = template.find("}", i + 1)
            if close != -1 and close - i <= 3:
                slot = template[i + 1:close]
                if slot == "t":
                    value = _pick_num(rng, True)
                    spans.append((at, at + len(value), 1))
                elif slot == "o":
                    value = _pick_num(rng, False)
                    spans.append((at, at + len(value), 0))
                elif slot == "c":
                    value = rng.choice(CARRIERS)
                elif slot == "n":
                    value = rng.choice(NAMES)
                elif slot == "s":
                    value = rng.choice(data_neg.STORES)
                elif slot == "p":
                    value = rng.choice(data_neg.PRODUCTS)
                elif slot == "ph":
                    value = rng.choice(data_neg.PHARMACIES)
                elif slot == "a":
                    value = rng.choice(data_neg.AIRLINES)
                else:
                    out.append(template[i])
                    at += 1
                    i += 1
                    continue
                out.append(value)
                at += len(value)
                i = close + 1
                continue
        out.append(template[i])
        at += 1
        i += 1
    return "".join(out), spans


def number_line(rng, pools, kind):
    if rng.random() < 0.55:
        label = rng.choice(pools["track_labels" if kind == "t" else "other_labels"])
        form = rng.choice(LABEL_FORMS)
        return form.replace("{L}", label).replace("{x}", "{" + kind + "}")
    return rng.choice(pools["track_sentences" if kind == "t" else "other_sentences"])


def _append_footer(rng, pools, body_t, allow_neg_footer=True):
    if allow_neg_footer and rng.random() < 0.30:
        return body_t + rng.choice(pools["footer_neg"])
    return body_t + rng.choice(PLAIN_FOOTERS)


def _positive_message(rng, pools):
    mode = rng.random()
    lines = []

    if mode < 0.08:
        # Tracking number embedded in the subject.
        subject = rng.choice(pools["ship_subjects_num"])
        r = rng.random()
        if r < 0.35:
            lines.append(rng.choice(SHIP_FILLER))
            if rng.random() < 0.5:
                lines.append(number_line(rng, pools, "o"))
        elif r < 0.65:
            lines.append(number_line(rng, pools, "t"))
            if rng.random() < 0.5:
                lines.append(number_line(rng, pools, "o"))
        else:
            lines.append(rng.choice(FILLER))
    elif mode < 0.20:
        # HTML-to-text key-value table with tracking + order/invoice numbers.
        subject = rng.choice(pools["ship_subjects"])
        if rng.random() < 0.35:
            lines.append(rng.choice(PROGRESS_BARS))
        lines.append(rng.choice(pools["kv_tables"]))
        if rng.random() < 0.35:
            lines.append(rng.choice(pools["item_neg"]))
        if rng.random() < 0.30:
            lines.append(rng.choice(pools["nontrack_urls"]))
    elif mode < 0.32:
        # Same-line multi-number disambiguation.
        subject = rng.choice(pools["ship_subjects"])
        lines.append(rng.choice(pools["same_line_pairs"]))
        if rng.random() < 0.4:
            lines.append(rng.choice(SHIP_FILLER))
        if rng.random() < 0.25:
            lines.append(rng.choice(pools["item_neg"]))
    elif mode < 0.42:
        # Multi-package shipment (2-3 tracking numbers).
        subject = rng.choice(pools["ship_subjects"])
        lines.append(rng.choice(pools["multi_track"]))
        if rng.random() < 0.5:
            lines.append(number_line(rng, pools, "o"))
    elif mode < 0.50:
        # Tracking URL (optionally paired with non-tracking URLs or order number).
        subject = rng.choice(pools["ship_subjects"])
        lines.append(rng.choice(pools["track_urls"]))
        if rng.random() < 0.5:
            lines.append(number_line(rng, pools, "o"))
        if rng.random() < 0.4:
            lines.append(rng.choice(pools["nontrack_urls"]))
    elif mode < 0.58:
        # Short / terse preview or informal email (no filler, sometimes empty/neutral subject).
        subject = rng.choice(pools["ship_subjects"]) if rng.random() < 0.6 else rng.choice(pools["other_subjects"])
        body_t = number_line(rng, pools, "t")
        if rng.random() < 0.25:
            body_t = rng.choice(GREETINGS) + body_t
        return _finish(rng, subject, body_t)
    else:
        # General rich shipping email with tracking line(s), distractors, items, footers.
        subject = rng.choice(pools["ship_subjects"]) if rng.random() < 0.88 else rng.choice(pools["other_subjects"])
        if rng.random() < 0.20:
            lines.append(rng.choice(PROGRESS_BARS))
        lines.append(number_line(rng, pools, "t"))
        for _ in range(rng.choice([0, 0, 1, 1, 2])):
            lines.append(number_line(rng, pools, "o"))
        if rng.random() < 0.25:
            lines.append(rng.choice(pools["item_neg"]))
        if rng.random() < 0.20:
            lines.append(rng.choice(pools["nontrack_urls"]))
        for _ in range(rng.choice([0, 1, 2])):
            lines.append(rng.choice(SHIP_FILLER))

    for _ in range(rng.choice([0, 1])):
        lines.append(rng.choice(FILLER))
    rng.shuffle(lines)
    body_t = rng.choice(GREETINGS) + "\n".join(lines)
    if rng.random() < 0.08:
        # Quoted prior order email below a shipping update.
        body_t += "\n\nOn Mon, {s} wrote:\n> " + number_line(rng, pools, "o").replace("\n", "\n> ")
    body_t = _append_footer(rng, pools, body_t)
    return _finish(rng, subject, body_t)


def _negative_message(rng, pools):
    r = rng.random()
    if r < 0.34:
        # Hardest negatives: shipping-worded emails WITHOUT a tracking number.
        subject, body_t = rng.choice(pools["shipping_no_track"])
        if rng.random() < 0.35:
            body_t += "\n" + rng.choice(pools["item_neg"])
        if rng.random() < 0.30:
            body_t += "\n" + rng.choice(pools["nontrack_urls"])
        body_t = _append_footer(rng, pools, body_t)
        return _finish(rng, subject, body_t)
    elif r < 0.50:
        # Free-shipping promotional / marketing emails.
        subject, body_t = rng.choice(pools["promo_ship"])
        body_t = _append_footer(rng, pools, body_t)
        return _finish(rng, subject, body_t)
    elif r < 0.64:
        # Banking, wire transfers, billing, invoices, AWS/GCP.
        subject, body_t = rng.choice(pools["finance_bank"])
        body_t = _append_footer(rng, pools, body_t)
        return _finish(rng, subject, body_t)
    elif r < 0.78:
        # Meetings, travel, pharmacy Rx, support tickets, dev/CI, newsletters.
        subject, body_t = rng.choice(pools["other_domain"])
        body_t = _append_footer(rng, pools, body_t)
        return _finish(rng, subject, body_t)
    else:
        # General negative message assembled from OTHER_LABELS / OTHER_SENTENCES,
        # sometimes under a shipping subject!
        subject = rng.choice(pools["other_subjects"] if rng.random() < 0.78 else pools["ship_subjects"])
        lines = [number_line(rng, pools, "o") for _ in range(rng.choice([1, 1, 2, 3]))]
        if rng.random() < 0.30:
            lines.append(rng.choice(pools["item_neg"]))
        if rng.random() < 0.25:
            lines.append(rng.choice(pools["nontrack_urls"]))
        for _ in range(rng.choice([0, 1, 2])):
            lines.append(rng.choice(FILLER))
        rng.shuffle(lines)
        body_t = rng.choice(GREETINGS) + "\n".join(lines)
        body_t = _append_footer(rng, pools, body_t)
        return _finish(rng, subject, body_t)


def _finish(rng, subject_t, body_t):
    subject, sspans = fill(rng, subject_t)
    body, bspans = fill(rng, body_t)
    offset = len(subject) + 1
    spans = sspans + [(s + offset, e + offset, y) for s, e, y in bspans]
    return subject, body, spans


def message(rng, pools):
    """Return `(subject, body, [(start, end, label)])`."""
    if rng.random() < 0.45:
        return _positive_message(rng, pools)
    return _negative_message(rng, pools)


def messages(rng, pools, n):
    return [message(rng, pools) for _ in range(n)]
