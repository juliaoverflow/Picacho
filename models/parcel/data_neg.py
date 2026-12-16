"""Hard-negative synthetic mail for Vast Parcel v2.

Every message here contains one or more valid carrier-format numbers (`{o}`)
that are NOT tracking numbers: order/PO/invoice/SKU/EAN/phone/legal-ID/URL
numbers inside shipping emails, free-shipping promotions, financial transfers,
prescriptions, meetings, travel bookings, dev/CI alerts, and support tickets.

Templates are split 75/25 (every fourth held out) so evaluation measures
generalization to unseen wording.
"""

STORES = [
    "Acme Store", "Northwind", "Brightline", "Solmart", "Everhome", "Clearway",
    "Linden Goods", "Atelier Nord", "Maison Claire", "Tienda Verde", "Moda Bella",
    "Marktplatz GmbH", "Winkel NL", "Sklep Plus", "桜ストア", "星辰商城", "한빛스토어",
]
PHARMACIES = ["Walgreens", "CVS", "Boots", "Apotheke Nord", "Pharmacie Centrale", "Shoppers Drug Mart"]
AIRLINES = ["BA 284", "LH 401", "AF 083", "DL 142", "UA 890", "AA 115", "JL 005", "KE 017"]
PRODUCTS = [
    "Wireless Headphones", "USB-C Cable", "Mechanical Keyboard", "Coffee Grinder",
    "Running Shoes", "Desk Lamp", "Winter Jacket", "Travel Backpack", "Smart Watch",
    "Bluetooth Speaker", "Ceramic Mug Set", "Portable SSD", "Monitor Stand",
]

# Legal registration & bare-phone footer blocks appended to both shipping and
# non-shipping mail. Each contains `{o}` as a negative number.
FOOTER_NEG_BLOCKS = [
    "\n\n{s} · 500 Main St, Springfield, IL 62701\n{o}\nsupport@example.test",
    "\n\n{s}\n200 Oak Ave, Austin, TX 78701\n{o}\nhelp@example.test",
    "\n\nBest regards,\n{n}\n{s}\n{o}",
    "\n\n{s} Inc. | Customer Support: {o} | Unsubscribe | Privacy Policy",
    "\n\n© 2026 {s}. All rights reserved. Tel: {o}\nUnsubscribe",
    "\n\n{s} SAS - SIRET {o} - RCS Paris - Se désabonner",
    "\n\n{s} SAS · SIREN {o} · TVA FR123456789 · Politique de confidentialité",
    "\n\n{s} GmbH · Hauptstraße 5, 10115 Berlin · HRB {o} · Impressum · Abmelden",
    "\n\n{s} GmbH | USt-IdNr. {o} | Datenschutz | Abmelden",
    "\n\n{s} GmbH · Steuernummer {o} · Handelsregister München",
    "\n\n{s} Ltda - CNPJ {o} - São Paulo - Descadastrar",
    "\n\n{s} S.L. · CIF {o} · Madrid · Dar de baja",
    "\n\n{s} S.r.l. · P.IVA {o} · Milano · Privacy Policy",
    "\n\n{s} B.V. · KvK {o} · Amsterdam · Afmelden",
    "\n\n{s} Sp. z o.o. · NIP {o} · Warszawa · Wypisz się",
    "\n\n{s} Pty Ltd · ABN {o} · Sydney · Unsubscribe",
    "\n\n{s} LLC · EIN {o} · Terms of Service · Unsubscribe",
    "\n\nООО «{s}» · ИНН {o} · Москва · Отписаться",
    "\n\nООО «{s}» · ОГРН {o} · Политика конфиденциальности",
    "\n\n{s} AB · Org.nr {o} · Stockholm · Avregistrera",
    "\n\n{s} s.r.o. · IČO {o} · Praha · Odhlásit",
    "\n\nUnsubscribe: https://mail.example.test/u/{o}\nPrivacy Policy",
    "\n\nManage preferences: https://email.example.test/optout?id={o}",
    "\n\nView online: https://mail.example.test/click/{o}\n© 2026 {s}",
    "\n\nQuestions? Call {o} (Mon–Fri 9am–5pm)\n© 2026 {s}",
    "\n\n© 2026 {s} · Company Reg No {o} · Privacy Policy",
    "\n\n株式会社{s} お問い合わせ電話 {o} 配信停止",
    "\n\n{s} 客服热线：{o} 退订此邮件",
    "\n\n{s} 고객센터 {o} | 수신거부",
]

# Non-tracking item/receipt lines that often appear inside shipping emails.
ITEM_NEG_LINES = [
    "{p} (SKU {o}) x1 — $49.99",
    "{p}\nEAN {o}\nQty: 1",
    "Item #{o} — {p} — Qty 2",
    "Part #{o}: {p}",
    "UPC: {o} | {p} | $29.00",
    "Product code {o} ({p})",
    "Model {o} · Serial {o}",
    "ISBN {o} — Hardcover Edition",
    "Artikelnummer: {o} — {p}",
    "Réf. article : {o} — {p}",
    "Código de producto: {o} ({p})",
    "商品コード：{o}（{p}）",
    "货号：{o} {p}",
    "상품코드: {o} ({p})",
]

# Non-tracking URLs that often appear in shipping or order emails.
NONTRACK_URLS = [
    "View your order: https://shop.example.test/orders/{o}",
    "Download invoice: https://shop.example.test/invoice/{o}",
    "Manage order: https://shop.example.test/account/order?id={o}",
    "Leave a review: https://shop.example.test/review/{o}",
    "Product details: https://shop.example.test/product/{o}",
    "Cancel order: https://shop.example.test/cancel/{o}",
    "Need help? https://support.example.test/ticket/{o}",
    "View receipt: https://shop.example.test/receipt/{o}",
]

# 1. Shipping-worded emails that contain NO tracking number (hardest negatives).
SHIPPING_NO_TRACK = [
    ("Your order has shipped", "Hi {n},\n\nGood news! Your order {o} has shipped via {c}."),
    ("Shipped: Order {o}", "Good news! Your items are on the way and should arrive Friday."),
    ("Your order {o} is on its way", "Hi {n},\n\nWe handed your order to {c}. Estimated delivery: 3-5 business days."),
    ("Shipping confirmation for order {o}", "Thanks for shopping with {s}! Your items have been dispatched."),
    ("Your order has shipped", "Order\n\n{o}\n\nYour package is on its way via {c}!"),
    ("Shipment notification", "PO #{o} has been dispatched via {c}. Delivery expected Thursday."),
    ("Shipment notification", "Purchase Order {o} shipped today. View your order: https://shop.example.test/orders/{o}"),
    ("Your package is on the way", "Dispatched today:\n{p}\nEAN {o}\nQty 1\nTotal: $89.00"),
    ("Delivery update", "Order {o} will be delivered tomorrow between 2 PM and 5 PM. Questions? Call {o}."),
    ("Out for delivery", "Your {s} order #{o} is out for delivery today!"),
    ("Delivered: your package", "Your order {o} was left at the front door. View receipt: https://shop.example.test/receipt/{o}"),
    ("How was your delivery?", "Hi {n},\n\nTell us about your recent delivery for order {o}. Rate your experience!"),
    ("Rate your delivery", "Your package for order #{o} arrived! Leave a review: https://shop.example.test/review/{o}"),
    ("Review your recent shipment", "Thanks for choosing {s}. How did {c} do on order {o}?"),
    ("Shipment cancelled", "Hi {n},\n\nWe cancelled order {o} before it shipped. Your refund will appear in 3-5 days."),
    ("Order delayed", "Your shipment for order {o} is delayed due to high demand. We'll notify you when it ships."),
    ("Preparing your shipment", "Order {o} is being packed in our warehouse. We'll email you a tracking number once it ships."),
    ("Order confirmation", "Thanks for your order {o}! Free standard shipping applied. Expected delivery: next week."),
    ("Update your shipping address", "Order {o} needs an updated delivery address before we can ship. Call us at {o}."),
    ("Return request received", "We received your return request for order {o}. RMA reference: {o}."),
    ("Refund issued for returned parcel", "We received your return for order {o} and refunded $54.20 to invoice {o}."),
    ("Your package is on its way", "Good news! Your items shipped.\nOrder number: {o}\nCustomer ID: {o}\nInvoice: {o}"),
    ("Your {c} delivery", "Hi {n},\n\nYour shipment from {s} is arriving tomorrow.\nOrder: {o}\nSupport line: {o}"),
    ("Order dispatched", "We dispatched {p} (SKU {o}) for customer {o}. Thanks for your order!"),
    ("Versandbestätigung", "Hallo {n},\n\nIhre Bestellung {o} wurde versandt. Kundennummer: {o}."),
    ("Ihre Bestellung wurde versandt", "Bestellung\n\n{o}\n\nIhr Paket ist mit {c} unterwegs."),
    ("Versandbestätigung", "Ihr Paket ist unterwegs.\nArtikelnummer: {o}\nRechnungsnummer: {o}"),
    ("Wie war Ihre Lieferung?", "Bewerten Sie Ihre Lieferung für Bestellung {o}."),
    ("Votre commande a été expédiée", "Bonjour {n},\n\nVotre commande {o} a été confiée à {c}. Numéro client : {o}."),
    ("Livraison de votre commande {o}", "Votre colis arrive demain. Questions ? Appelez le {o}."),
    ("Tu pedido ha sido enviado", "Hola {n},\n\nTu pedido {o} está en camino. Número de factura: {o}."),
    ("Tu pedido {o} está en reparto", "Tu compra llegará hoy. Teléfono de atención: {o}."),
    ("Il tuo ordine è stato spedito", "Ciao {n},\n\nIl tuo ordine {o} è in viaggio con {c}. Codice cliente: {o}."),
    ("Seu pedido foi enviado", "Olá {n},\n\nSeu pedido {o} foi despachado. Nota fiscal: {o}."),
    ("Je bestelling is verzonden", "Hallo {n},\n\nJe bestelling {o} is onderweg via {c}. Klantnummer: {o}."),
    ("Twoje zamówienie zostało wysłane", "Cześć {n},\n\nZamówienie nr {o} zostało wysłane. Faktura nr {o}."),
    ("Din order har skickats", "Hej {n},\n\nDin beställning {o} har skickats med {c}. Kundnummer: {o}."),
    ("ご注文の商品を発送しました", "{n}様\n\nご注文番号：{o}の商品を発送いたしました。会員番号：{o}。"),
    ("您的订单已发货", "{n}您好，\n\n您的订单{o}已发货。客服电话：{o}。"),
    ("주문하신 상품이 발송되었습니다", "주문번호 {o} 상품이 발송되었습니다. 고객번호: {o}."),
    ("Ваш заказ отправлен", "Здравствуйте, {n}!\n\nВаш заказ №{o} передан в доставку. Номер клиента: {o}."),
    ("Siparişiniz kargoya verildi", "Merhaba {n},\n\n{o} numaralı siparişiniz kargoya verildi. Fatura no: {o}."),
    ("تم شحن طلبك", "مرحباً {n}، تم شحن طلبك رقم {o}. رقم الفاتورة: {o}."),
    ("Pesanan Anda telah dikirim", "Halo {n}, pesanan {o} sedang dalam pengiriman. Nomor faktur: {o}."),
    ("Đơn hàng của bạn đã được gửi", "Đơn hàng {o} đang trên đường giao đến bạn. Hotline: {o}."),
    ("Vaše objednávka byla odeslána", "Objednávka č. {o} byla předána dopravci. Faktura č. {o}."),
    ("A rendelésed úton van", "A {o} számú rendelésedet feladtuk. Ügyfélszám: {o}."),
    ("Comanda ta a fost expediată", "Comanda nr. {o} este în curs de livrare. Factură: {o}."),
]

# 2. Promotional & marketing mail loaded with shipping/delivery buzzwords.
PROMO_SHIP = [
    ("Free shipping this weekend!", "Shop our spring sale and get free delivery on every order. Questions? Call {o}."),
    ("Free Express Delivery Today Only!", "Get free express shipping on all orders! Member {o} gets early access."),
    ("Free Shipping Weekend", "Shop now! Use partner ID {o} at checkout for free delivery on orders over $50."),
    ("2-Day Free Shipping on All Orders", "Limited time offer! Save 25% on {p} (SKU {o}). Unsubscribe: https://mail.example.test/u/{o}"),
    ("Fast & Free Delivery — Don't Miss Out", "Earn double points as loyalty member {o}. Shop deals before midnight!"),
    ("Free shipping unlocked!", "Hi {n}, use voucher {o} for free standard delivery on your next purchase."),
    ("Free parcel delivery on orders over $35", "Browse our new catalog: item {o} is back in stock! Call {o} to order."),
    ("Holiday Shipping Deadlines", "Order by Dec 18 for free delivery! Customer service: {o}. Member #{o}."),
    ("Flash Sale + Free Delivery", "Gift card {o} or promo coupon {o} works on all items today!"),
    ("Versandkostenfrei bestellen!", "Nur heute kostenloser Versand ab 29 €. Kundennummer {o}. Artikel {o} jetzt im Angebot!"),
    ("Kostenloser Versand am Wochenende", "Sparen Sie 20% mit Gutschein {o}. Hotline: {o}."),
    ("Livraison gratuite dès 30 € !", "Profitez de la livraison offerte sur tout le site. Code promo : {o}. N° client : {o}."),
    ("Envío gratis solo hoy", "Compra ahora con envío gratuito. Código de descuento: {o}. Teléfono: {o}."),
    ("Spedizione gratuita questo weekend", "Sconto 20% su {p} (codice articolo {o}). Codice cliente: {o}."),
    ("Gratis verzending op alles!", "Gebruik kortingscode {o}. Klantenservice: {o}."),
    ("Darmowa dostawa tylko dziś!", "Skorzystaj z darmowej dostawy. Kod rabatowy: {o}. Telefon: {o}."),
    ("送料無料キャンペーン開催中！", "今なら全品送料無料！会員番号：{o}。商品コード：{o}。"),
    ("全场免运费限时特惠", "满99元免运费！会员号：{o}，优惠券：{o}。"),
    ("전 상품 무료배송 이벤트!", "오늘만 무료배송! 회원번호: {o}, 쿠폰번호: {o}."),
    ("Бесплатная доставка на все заказы", "Используйте промокод {o}. Телефон поддержки: {o}."),
    ("Ücretsiz kargo fırsatı!", "Tüm siparişlerde ücretsiz kargo! Müşteri no: {o}, kampanya kodu: {o}."),
]

# 3. Financial, banking, billing, wire transfers, invoices, tax.
FINANCE_BANK = [
    ("Wire transfer dispatched", "Your wire transfer {o} has been sent to account {o}. Reference: {o}."),
    ("ACH transfer sent", "Payment {o} of $1,250.00 has been dispatched to routing number {o}."),
    ("Your e-statement has been delivered", "Statement {o} for account {o} is ready to view online."),
    ("Invoice {o} due soon", "Please remit payment of $420.00 for invoice {o}. Customer ID: {o}."),
    ("Payment received", "Thank you for your payment. Transaction ID: {o}. Receipt number: {o}."),
    ("Track your refund", "Refund {o} for $84.50 has been processed to card ending in {o}."),
    ("Track your expense claim", "Expense claim #{o} was approved. Payout reference: {o}."),
    ("AWS Billing Statement Available", "Account ID: {o}\nInvoice Number: {o}\nTotal amount due: $142.80."),
    ("Monthly Billing Summary", "GCP Project {o} — Statement #{o} — Auto-pay scheduled."),
    ("Your credit card statement", "Account ending in {o}. Minimum payment $35.00. Call {o} for support."),
    ("Tax document ready", "Your 2026 tax form (TIN {o}, filing reference {o}) is available."),
    ("Insurance claim update", "Policy #{o}, Claim #{o}: Your settlement payment has been dispatched."),
    ("Direct deposit notice", "Payroll transfer {o} deposited into bank account {o}."),
    ("Ihre Rechnung {o}", "Anbei erhalten Sie Rechnung {o}. Kundennummer: {o}. Überweisung an Konto {o}."),
    ("Votre facture n° {o}", "Paiement reçu par virement {o}. Référence client : {o}."),
    ("Tu factura {o} está lista", "Número de factura: {o}. Transacción: {o}. Atención al cliente: {o}."),
    ("La tua fattura {o}", "Importo: €65,00. Codice cliente: {o}. Bonifico {o}."),
    ("Nota fiscal {o} emitida", "Sua nota fiscal {o} está disponível. CPF/CNPJ: {o}."),
    ("Factuur {o}", "Bedankt voor uw betaling. Factuurnummer: {o}. Klantnummer: {o}."),
    ("Faktura nr {o}", "Przelew nr {o} został zaksięgowany. NIP: {o}."),
    ("ご請求書のご案内", "請求書番号：{o}。お客様番号：{o}。お支払い金額：¥12,800。"),
    ("电子发票已开具", "发票号码：{o}，交易单号：{o}。"),
    ("청구서 안내", "청구서 번호: {o}, 고객번호: {o}, 결제금액: 45,000원."),
    ("Счёт на оплату №{o}", "Перевод {o} выполнен. Договор №{o}."),
    ("Faturanız hazır", "Fatura numarası: {o}. Müşteri numarası: {o}."),
]

# 4. Meetings, travel, pharmacy/healthcare, support tickets, dev/CI, newsletters, 2FA.
OTHER_DOMAIN = [
    ("Weekly Sync", "Join Zoom Meeting\nhttps://zoom.us/j/{o}\nMeeting ID: {o}\nDial in: {o}"),
    ("Invitation: Q4 Planning", "Microsoft Teams meeting\nConference ID: {o}\nPhone: {o}"),
    ("Webinar confirmation", "You're registered! Webinar ID: {o}. Confirmation: {o}."),
    ("Your boarding pass is ready", "E-ticket {o} for flight {a}. Booking reference: {o}."),
    ("Hotel reservation confirmed", "Confirmation number: {o}. Check-in Friday at 3 PM. Call front desk: {o}."),
    ("Train e-ticket", "Ticket #{o} — Departing 08:45. Booking ref: {o}."),
    ("Your prescription is ready for pickup", "Rx #{o} is ready at {ph} Pharmacy. Questions? Call {o}."),
    ("Lab results available", "Patient ID: {o}. Visit reference {o} is ready in your portal."),
    ("Support request received", "We opened ticket #{o}. Track your support case {o} at https://support.example.test/ticket/{o}"),
    ("Track your support ticket", "We received your inquiry. Track ticket {o} in our help center."),
    ("Track your case", "Your support case {o} is being reviewed by an agent. Reference: {o}."),
    ("Track your application", "Thank you for applying! Track your application {o} in the candidate portal."),
    ("Track your insurance claim", "Claim #{o} is under review. Policy: {o}."),
    ("Track your warranty repair", "Repair ticket {o} for serial number {o} is in progress."),
    ("Track your dispute", "We opened billing dispute {o} for transaction {o}."),
    ("Track your flight", "Flight {a} status update. Booking reference: {o}. E-ticket: {o}."),
    ("Your case {o} has been updated", "Case #{o}: An agent replied to your request. Reference: {o}."),
    ("Warranty registration confirmed", "Product: {p}\nSerial number: {o}\nModel: {o}\nWarranty valid until 2029."),
    ("Device activated", "IMEI: {o}\nSIM / ICCID: {o}\nAccount: {o}"),
    ("Deployment shipped: release {o}", "Pipeline run {o} succeeded. Request ID: {o}. Trace: {o}."),
    ("Build alert: CI job {o} failed", "Error {o} on build {o} (commit {o}). Check logs immediately."),
    ("Incident #{o} resolved", "Incident {o} on cluster prod-1 has been closed. Trace ID: {o}."),
    ("Security alert for your account", "Account {o}: New sign-in detected. Session ID: {o}. Call {o} if this wasn't you."),
    ("Utility bill ready", "Meter number: {o}. Account #{o}. Amount due: $78.40."),
    ("Library books ready for pickup", "Your hold request {o} is ready at the Main Library. Member card: {o}."),
    ("Your gift card has arrived", "Enjoy your $50 gift card! Card number: {o}. Redemption code: {o}."),
    ("Membership renewal", "Your annual membership {o} has been renewed. Member ID: {o}."),
    ("Newsletter Issue #42", "Top stories this week: how fast shipping changed retail.\nRead more: https://news.example.test/click/{o}"),
    ("Contract signed", "Agreement #{o} has been executed. Vendor ID: {o}. Document ref: {o}."),
    ("Buchungsbestätigung", "Reservierungsnummer: {o}. Ticketnummer: {o}. Telefon: {o}."),
    ("Confirmation de réservation", "Numéro de réservation : {o}. Billet n° {o}. Téléphone : {o}."),
    ("Confirmación de reserva", "Código de reserva: {o}. Número de billete: {o}. Teléfono: {o}."),
    ("ご予約確認", "予約番号：{o}。受付番号：{o}。電話番号：{o}。"),
    ("预订确认", "预订编号：{o}，确认号：{o}，联系电话：{o}。"),
    ("예약 확인", "예약번호: {o}, 확인번호: {o}, 문의전화: {o}."),
    ("Подтверждение бронирования", "Номер брони: {o}. Номер билета: {o}. Телефон: {o}."),
    ("Rezervasyon onayı", "Rezervasyon no: {o}. Bilet no: {o}. Telefon: {o}."),
]


def split(items):
    return ([t for i, t in enumerate(items) if i % 4 != 3],
            [t for i, t in enumerate(items) if i % 4 == 3])


def neg_pools(held_out=None):
    pools = dict(
        shipping_no_track=SHIPPING_NO_TRACK,
        promo_ship=PROMO_SHIP,
        finance_bank=FINANCE_BANK,
        other_domain=OTHER_DOMAIN,
        footer_neg=FOOTER_NEG_BLOCKS,
        item_neg=ITEM_NEG_LINES,
        nontrack_urls=NONTRACK_URLS,
    )
    if held_out is None:
        return pools
    return {k: split(v)[1 if held_out else 0] for k, v in pools.items()}
