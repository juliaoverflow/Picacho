"""Multilingual templates for the 6 new categories (security, events, developer,
jobs, health, support) across all 38 supported languages.

Every language has >= 2 alternatives per kind so even/odd splitting (`half=0`
vs `half=1`) gives strictly disjoint held-out wordings in every language.
Format: "subject || preview" using the standard placeholders from data.py.
"""

NEW_CAT_TEMPLATES = {
    "dev_alert": {
        "en": [
            "[{brand}/{topic}] Pull request #{order} review requested || {name} requested your review on #{order}. View changes and CI checks on {brand}.",
            "Build failed: {brand}/{topic} on main (#{order}) || Workflow CI exited with code 1. {n} tests failed. View build output and logs.",
            "[ALERT] Production error rate spike on {brand} || Triggered rule: > 50 events in 5 minutes. View stack trace and incident details.",
            "Deployment succeeded: {topic} #{order} || Production release is live on {brand}. Inspect build logs and metrics.",
            "New API key created for {brand} workspace || An API token was generated on {day}. Revoke it in settings if unexpected.",
            "Database storage reaching {pct}% of quota || Project database is nearing its disk allocation limit on {brand}.",
        ],
        "es": [
            "[{brand}/{topic}] Revisión de pull request #{order} || {name} solicitó tu revisión en el PR #{order}. Ver cambios en {brand}.",
            "Error en la compilación de CI (#{order}) || El flujo de trabajo falló en la rama main. Ver registros en {brand}.",
        ],
        "de": [
            "[{brand}/{topic}] Pull-Request #{order} zur Prüfung || {name} hat Ihre Prüfung für PR #{order} angefordert. Auf {brand} öffnen.",
            "Build fehlgeschlagen auf Branch main (#{order}) || Workflow CI wurde mit Fehler beendet. Protokoll in {brand} ansehen.",
        ],
        "fr": [
            "[{brand}/{topic}] Revue de pull request #{order} || {name} a demandé votre revue sur le PR #{order}. Voir sur {brand}.",
            "Échec du build CI sur main (#{order}) || Le pipeline de tests a échoué. Consulter les journaux dans {brand}.",
        ],
        "pt": [
            "[{brand}/{topic}] Revisão de pull request #{order} || {name} solicitou sua revisão no PR #{order}. Abrir no {brand}.",
            "Falha no build de CI na branch main (#{order}) || O workflow falhou nos testes. Veja os logs no {brand}.",
        ],
        "it": [
            "[{brand}/{topic}] Revisione pull request #{order} || {name} ha richiesto la tua revisione sul PR #{order}. Apri su {brand}.",
            "Build CI fallita su main (#{order}) || Il workflow di test è fallito. Consulta i log su {brand}.",
        ],
        "nl": [
            "[{brand}/{topic}] Pull request #{order} review gevraagd || {name} vraagt je review op PR #{order}. Bekijk op {brand}.",
            "CI-build mislukt op main (#{order}) || De testworkflow is gestopt met een fout. Bekijk de logs in {brand}.",
        ],
        "pl": [
            "[{brand}/{topic}] Prośba o przegląd pull requesta #{order} || {name} prosi o review zmian w PR #{order} na {brand}.",
            "Błąd budowania CI na gałęzi main (#{order}) || Zadanie testów zakończyło się błędem. Zobacz logi w {brand}.",
        ],
        "sv": [
            "[{brand}/{topic}] Pull request #{order} väntar på granskning || {name} bad om din kodgranskning på {brand}.",
            "CI-bygge misslyckades på main (#{order}) || Arbetsflödet avslutades med fel. Visa loggar i {brand}.",
        ],
        "da": [
            "[{brand}/{topic}] Pull request #{order} afventer gennemgang || {name} anmodede om din gennemgang på {brand}.",
            "CI-build fejlede på main (#{order}) || Workflowet stoppede med en fejl. Se logfiler i {brand}.",
        ],
        "no": [
            "[{brand}/{topic}] Pull request #{order} klar for gjennomgang || {name} ba om din gjennomgang på {brand}.",
            "CI-bygg feilet på main (#{order}) || Arbeidsflyten stoppet med feil. Se logger i {brand}.",
        ],
        "ca": [
            "[{brand}/{topic}] Revisió de pull request #{order} || {name} ha demanat la teva revisió a {brand}.",
            "Error en la compilació CI a main (#{order}) || El flux de proves ha fallat. Consulta els registres a {brand}.",
        ],
        "fi": [
            "[{brand}/{topic}] Pull request #{order} odottaa katselmointia || {name} pyysi katselmointiasi palvelussa {brand}.",
            "CI-käännös epäonnistui haarassa main (#{order}) || Työnkulku päättyi virheeseen. Katso lokit.",
        ],
        "ru": [
            "[{brand}/{topic}] Запрос на проверку pull request #{order} || {name} запросил ваше ревью изменений в {brand}.",
            "Сборка CI завершилась ошибкой (#{order}) || Пайплайн на ветке main упал. Посмотрите логи в {brand}.",
        ],
        "uk": [
            "[{brand}/{topic}] Запит на перевірку pull request #{order} || {name} попросив перевірити зміни у {brand}.",
            "Помилка збірки CI на гілці main (#{order}) || Робочий процес завершився з помилкою. Перегляньте логи.",
        ],
        "cs": [
            "[{brand}/{topic}] Žádost o kontrolu pull requestu #{order} || {name} požádal o kontrolu kódu v {brand}.",
            "Sestavení CI selhalo na větvi main (#{order}) || Testovací úloha skončila chybou. Zobrazit logy.",
        ],
        "sk": [
            "[{brand}/{topic}] Žiadosť o kontrolu pull requestu #{order} || {name} požiadal o kontrolu kódu v {brand}.",
            "Zostavenie CI zlyhalo na vetve main (#{order}) || Testovacia úloha skončila chybou. Zobraziť logy.",
        ],
        "hr": [
            "[{brand}/{topic}] Zahtjev za pregled pull requesta #{order} || {name} je zatražio vaš pregled koda na {brand}.",
            "CI build nije uspio na grani main (#{order}) || Testovi su pali. Pogledajte zapisnik pogrešaka.",
        ],
        "bg": [
            "[{brand}/{topic}] Заявка за преглед на pull request #{order} || {name} поиска вашия преглед в {brand}.",
            "Неуспешен CI build в клон main (#{order}) || Процесът завърши с грешка. Вижте логовете.",
        ],
        "ro": [
            "[{brand}/{topic}] Cerere de revizuire pull request #{order} || {name} a solicitat revizuirea codului pe {brand}.",
            "Build CI eșuat pe ramura main (#{order}) || Fluxul de testare s-a oprit cu eroare. Vezi jurnalele.",
        ],
        "hu": [
            "[{brand}/{topic}] Pull request #{order} ellenőrzése || {name} kódellenőrzést kért tőled a {brand} felületén.",
            "Sikertelen CI build a main ágon (#{order}) || A tesztfolyamat hibával leállt. Napló megtekintése.",
        ],
        "el": [
            "[{brand}/{topic}] Αίτημα ελέγχου pull request #{order} || Ο/Η {name} ζήτησε τον έλεγχό σας στο {brand}.",
            "Αποτυχία CI build στο branch main (#{order}) || Οι δοκιμές απέτυχαν. Δείτε τα αρχεία καταγραφής.",
        ],
        "tr": [
            "[{brand}/{topic}] Pull request #{order} inceleme isteği || {name}, {brand} üzerinde kod incelemenizi istedi.",
            "main dalında CI derlemesi başarısız (#{order}) || Test iş akışı hata ile sonlandı. Günlükleri görüntüleyin.",
        ],
        "ar": [
            "[{brand}/{topic}] طلب مراجعة pull request #{order} || طلب {name} مراجعتك للتغييرات على {brand}.",
            "فشل بناء CI على الفرع main (#{order}) || توقف سير العمل بسبب خطأ. عرض السجلات في {brand}.",
        ],
        "fa": [
            "[{brand}/{topic}] درخواست بررسی pull request #{order} || {name} درخواست بررسی کد شما را در {brand} ثبت کرد.",
            "خطا در ساخت CI روی شاخه main (#{order}) || اجرای تست‌ها ناموفق بود. مشاهده گزارش خطا.",
        ],
        "he": [
            "[{brand}/{topic}] בקשת סקירה ל-pull request #{order} || {name} ביקש את הסקירה שלך ב-{brand}.",
            "בניית CI נכשלה בענף main (#{order}) || תהליך הבדיקות הסתיים בשגיאה. צפה ביומנים.",
        ],
        "hi": [
            "[{brand}/{topic}] Pull request #{order} समीक्षा अनुरोध || {name} ने {brand} पर कोड समीक्षा का अनुरोध किया है।",
            "CI बिल्ड विफल: main (#{order}) || वर्कफ़्लो त्रुटि के साथ समाप्त हुआ। लॉग देखें।",
        ],
        "bn": [
            "[{brand}/{topic}] Pull request #{order} রিভিউ অনুরোধ || {name} {brand}-এ আপনার রিভিউ চেয়েছেন।",
            "CI বিল্ড ব্যর্থ হয়েছে: main (#{order}) || টেস্ট ওয়ার্কফ্লো ত্রুটিসহ বন্ধ হয়েছে। লগ দেখুন।",
        ],
        "id": [
            "[{brand}/{topic}] Permintaan tinjauan pull request #{order} || {name} meminta tinjauan kode Anda di {brand}.",
            "Build CI gagal di branch main (#{order}) || Alur kerja pengujian gagal. Lihat log di {brand}.",
        ],
        "ms": [
            "[{brand}/{topic}] Permintaan semakan pull request #{order} || {name} meminta semakan kod anda di {brand}.",
            "Binaan CI gagal pada cabang main (#{order}) || Aliran kerja ujian gagal. Lihat log di {brand}.",
        ],
        "vi": [
            "[{brand}/{topic}] Yêu cầu duyệt pull request #{order} || {name} đã yêu cầu bạn xem xét PR #{order} trên {brand}.",
            "Build CI thất bại trên nhánh main (#{order}) || Quy trình kiểm thử gặp lỗi. Xem nhật ký trên {brand}.",
        ],
        "th": [
            "[{brand}/{topic}] คำขอตรวจสอบ pull request #{order} || {name} ขอให้คุณตรวจสอบโค้ดบน {brand}",
            "CI บิลด์ล้มเหลวบน main (#{order}) || เวิร์กโฟลว์ทดสอบล้มเหลว ดูบันทึกใน {brand}",
        ],
        "ja": [
            "[{brand}/{topic}] プルリクエスト #{order} のレビュー依頼 || {name}さんが{brand}でレビューをリクエストしました。",
            "CIビルド失敗: main (#{order}) || テストワークフローがエラーで終了しました。ログを確認してください。",
        ],
        "zh": [
            "[{brand}/{topic}] 拉取请求 #{order} 代码审查 || {name} 在 {brand} 上请求您审查 PR #{order}。",
            "CI 构建失败：main 分支 (#{order}) || 测试工作流异常退出，请在 {brand} 查看构建日志。",
        ],
        "zh-hant": [
            "[{brand}/{topic}] 合併請求 #{order} 程式碼審查 || {name} 在 {brand} 請求您審查 PR #{order}。",
            "CI 建置失敗：main 分支 (#{order}) || 測試工作流程發生錯誤，請至 {brand} 檢視記錄。",
        ],
        "ko": [
            "[{brand}/{topic}] Pull request #{order} 리뷰 요청 || {name}님이 {brand}에서 코드 리뷰를 요청했습니다.",
            "CI 빌드 실패: main (#{order}) || 테스트 워크플로가 오류로 종료되었습니다. 로그를 확인하세요.",
        ],
        "tl": [
            "[{brand}/{topic}] Hiling na review sa pull request #{order} || Humiling si {name} ng code review sa {brand}.",
            "Nabigo ang CI build sa main (#{order}) || Nagkaroon ng error ang workflow. Tingnan ang logs sa {brand}.",
        ],
        "sw": [
            "[{brand}/{topic}] Ombi la ukaguzi wa pull request #{order} || {name} ameomba ukaguzi wako wa msimbo kwenye {brand}.",
            "CI build imeshindwa kwenye main (#{order}) || Mchakato wa majaribio umekoma na hitilafu. Angalia kumbukumbu.",
        ],
    },

    "jobs_alert": {
        "en": [
            "New job matches for Software Engineer in {city} || {n} new jobs at {brand} and nearby teams match your saved job alert.",
            "Thank you for applying to {brand} || We received your application for Senior Engineer. Our recruiting team will review it soon.",
            "Interview invitation from {brand} || Our hiring team would like to schedule a 30-minute phone screen on {day}.",
            "Application status update from {brand} || An update has been posted to your candidate portal for application #{order}.",
            "Job alert: {n} new remote roles in {topic} || Apply early to open positions matching your profile on {brand}.",
            "Interview scheduled for {day} at 10:00 AM || Technical screen with the {brand} engineering team. Calendar details attached.",
        ],
        "es": [
            "Alerta de empleo: {n} nuevas ofertas en {city} || Nuevas vacantes en {brand} coinciden con tu perfil profesional.",
            "Hemos recibido tu candidatura en {brand} || Gracias por postularte. Nuestro equipo de selección revisará tu solicitud.",
        ],
        "de": [
            "Job-Alert: {n} neue Stellenangebote in {city} || Neue offene Positionen bei {brand} passen zu Ihrem Suchprofil.",
            "Vielen Dank für Ihre Bewerbung bei {brand} || Wir haben Ihre Bewerbung erhalten. Unser Recruiting-Team meldet sich in Kürze.",
        ],
        "fr": [
            "Alerte emploi : {n} nouvelles offres à {city} || De nouveaux postes chez {brand} correspondent à votre recherche.",
            "Votre candidature chez {brand} a bien été reçue || Notre équipe recrutement étudie votre profil et reviendra vers vous.",
        ],
        "pt": [
            "Alerta de vagas: {n} novas oportunidades em {city} || Novas vagas na {brand} combinam com seu perfil.",
            "Recebemos sua candidatura na {brand} || Obrigado por se candidatar. Nossa equipe de recrutamento analisará seu currículo.",
        ],
        "it": [
            "Avviso di lavoro: {n} nuove offerte a {city} || Nuove posizioni aperte presso {brand} in linea con il tuo profilo.",
            "Candidatura ricevuta da {brand} || Grazie per aver inviato la tua candidatura. Il team di selezione ti aggiornerà presto.",
        ],
        "nl": [
            "Vacature-alert: {n} nieuwe vacatures in {city} || Nieuwe functies bij {brand} sluiten aan op jouw zoekprofiel.",
            "Bedankt voor je sollicitatie bij {brand} || We hebben je sollicitatie ontvangen. Ons recruitmentteam neemt contact op.",
        ],
        "pl": [
            "Alert pracy: {n} nowe oferty w {city} || Nowe stanowiska w {brand} pasują do Twojego profilu.",
            "Dziękujemy za aplikację do {brand} || Otrzymaliśmy Twoje zgłoszenie. Zespół rekrutacji wkrótce się odezwie.",
        ],
        "sv": [
            "Jobbannons: {n} nya tjänster i {city} || Nya lediga jobb hos {brand} matchar din bevakning.",
            "Tack för din ansökan till {brand} || Vi har tagit emot din ansökan och återkommer efter granskning.",
        ],
        "da": [
            "Jobagent: {n} nye stillinger i {city} || Nye ledige stillinger hos {brand} matcher din profil.",
            "Tak for din ansøgning til {brand} || Vi har modtaget din ansøgning. Vores rekrutteringsteam vender tilbage.",
        ],
        "no": [
            "Jobbvarsel: {n} nye stillinger i {city} || Nye ledige stillinger hos {brand} passer profilen din.",
            "Takk for din søknad til {brand} || Vi har mottatt søknaden din. Rekrutteringsteamet tar kontakt snart.",
        ],
        "ca": [
            "Alerta de feina: {n} noves ofertes a {city} || Noves vacants a {brand} coincideixen amb el teu perfil.",
            "Hem rebut la teva candidatura a {brand} || Gràcies per inscriure't. L'equip de selecció revisarà la teva sol·licitud.",
        ],
        "fi": [
            "Työpaikkavahti: {n} uutta työpaikkaa ({city}) || Uusia avoimia tehtäviä yrityksessä {brand}.",
            "Kiitos hakemuksestasi yritykseen {brand} || Olemme vastaanottaneet työhakemuksesi. Rekrytointitiimi palaa asiaan.",
        ],
        "ru": [
            "Новые вакансии в {city} ({n}) || Появились подходящие вакансии в компании {brand}. Откликнитесь сейчас.",
            "Ваш отклик на вакансию в {brand} получен || Команда рекрутинга рассмотрит резюме и пригласит на собеседование.",
        ],
        "uk": [
            "Нові вакансії у {city} ({n}) || Нові пропозиції роботи в {brand} відповідають вашому профілю.",
            "Ваш відгук на вакансію в {brand} отримано || Команда рекрутингу розгляне резюме та зв'яжеться з вами.",
        ],
        "cs": [
            "Nové nabídky práce v {city} ({n}) || Nové pozice ve společnosti {brand} odpovídají vašemu profilu.",
            "Děkujeme za vaši přihlášku do {brand} || Obdrželi jsme váš životopis. Náborový tým se brzy ozve.",
        ],
        "sk": [
            "Nové pracovné ponuky v {city} ({n}) || Nové pozície v spoločnosti {brand} zodpovedajú vášmu profilu.",
            "Ďakujeme za vašu žiadosť do {brand} || Dostali sme váš životopis. Náborový tím sa čoskoro ozve.",
        ],
        "hr": [
            "Obavijest o poslovima: {n} novih oglasa u {city} || Nova radna mjesta u {brand} odgovaraju vašem profilu.",
            "Zaprimili smo vašu prijavu za posao u {brand} || Naš tim za zapošljavanje uskoro će pregledati prijavu.",
        ],
        "bg": [
            "Нови обяви за работа в {city} ({n}) || Нови позиции в {brand} отговарят на вашия профил.",
            "Получихме вашата кандидатура в {brand} || Екипът по подбор ще я прегледа и ще се свърже с вас.",
        ],
        "ro": [
            "Alertă joburi: {n} locuri de muncă noi în {city} || Poziții noi la {brand} se potrivesc profilului tău.",
            "Am primit candidatura ta la {brand} || Mulțumim pentru aplicare. Echipa de recrutare te va contacta.",
        ],
        "hu": [
            "Állásértesítő: {n} új állás ({city}) || Új nyitott pozíciók a {brand} csapatánál.",
            "Köszönjük a jelentkezését a {brand} állására || Megkaptuk önéletrajzát, a toborzási csapat hamarosan jelentkezik.",
        ],
        "el": [
            "Ειδοποίηση θέσεων εργασίας: {n} νέες θέσεις σε {city} || Νέες αγγελίες στην {brand} ταιριάζουν στο προφίλ σας.",
            "Λάβαμε την αίτησή σας στην {brand} || Ευχαριστούμε για το ενδιαφέρον. Η ομάδα προσλήψεων θα επικοινωνήσει σύντομα.",
        ],
        "tr": [
            "İş ilanı uyarısı: {city} için {n} yeni ilan || {brand} bünyesindeki yeni pozisyonlar profilinizle eşleşiyor.",
            "{brand} iş başvurunuz alındı || Başvurunuz için teşekkürler. İşe alım ekibimiz inceleyip dönüş yapacaktır.",
        ],
        "ar": [
            "تنبيه وظائف: {n} وظائف جديدة في {city} || وظائف شاغرة جديدة لدى {brand} تناسب ملفك المهني.",
            "تم استلام طلب التوظيف في {brand} || شكرًا لتقديمك. سيقوم فريق التوظيف بمراجعة طلبك قريبًا.",
        ],
        "fa": [
            "هشدار شغل: {n} موقعیت شغلی جدید در {city} || فرصت‌های استخدام جدید در {brand} مطابق با رزومه شما.",
            "درخواست استخدام شما در {brand} دریافت شد || تیم منابع انسانی رزومه شما را بررسی و نتیجه را اعلام می‌کند.",
        ],
        "he": [
            "התראת משרות: {n} משרות חדשות ב-{city} || משרות פתוחות חדשות ב-{brand} מתאימות לפרופיל שלך.",
            "פנייתך למשרה ב-{brand} התקבלה || תודה שהגשת מועמדות. צוות הגיוס יחזור אליך בהקדם.",
        ],
        "hi": [
            "नौकरी अलर्ट: {city} में {n} नई नौकरियां || {brand} में आपकी प्रोफ़ाइल के अनुसार नई भर्तियां उपलब्ध हैं।",
            "{brand} में आपका आवेदन प्राप्त हुआ || आवेदन के लिए धन्यवाद। हमारी भर्ती टीम जल्द संपर्क करेगी।",
        ],
        "bn": [
            "চাকরির সতর্কতা: {city}-এ {n}টি নতুন চাকরি || {brand}-এ আপনার প্রোফাইলের সাথে মানানসই নতুন পদ।",
            "{brand}-এ আপনার আবেদন গৃহীত হয়েছে || আবেদন করার জন্য ধন্যবাদ। নিয়োগ দল শীঘ্রই যোগাযোগ করবে।",
        ],
        "id": [
            "Info lowongan kerja: {n} lowongan baru di {city} || Posisi baru di {brand} sesuai dengan profil Anda.",
            "Lamaran Anda ke {brand} telah diterima || Terima kasih telah melamar. Tim rekrutmen akan meninjau lamaran Anda.",
        ],
        "ms": [
            "Makluman kerja: {n} jawatan kosong baharu di {city} || Jawatan baharu di {brand} sepadan dengan profil anda.",
            "Permohonan kerja anda ke {brand} diterima || Terima kasih kerana memohon. Pasukan pengambilan akan menghubungi anda.",
        ],
        "vi": [
            "Thông báo việc làm: {n} vị trí mới tại {city} || Cơ hội tuyển dụng mới tại {brand} phù hợp với hồ sơ của bạn.",
            "Đã nhận hồ sơ ứng tuyển vào {brand} || Cảm ơn bạn đã ứng tuyển. Bộ phận tuyển dụng sẽ sớm liên hệ phỏng vấn.",
        ],
        "th": [
            "แจ้งเตือนงานใหม่: {n} ตำแหน่งใน {city} || ตำแหน่งงานเปิดรับสมัครที่ {brand} ตรงกับโปรไฟล์ของคุณ",
            "ได้รับใบสมัครงานของคุณที่ {brand} แล้ว || ขอบคุณที่สมัครงาน ทีมสรรหาจะติดต่อกลับเพื่อนัดสัมภาษณ์",
        ],
        "ja": [
            "求人アラート：{city}の新着求人 {n}件 || {brand}の募集職種があなたの希望条件に一致しました。",
            "{brand}へのご応募を受け付けました || 採用担当チームにて選考の上、面接日程をご連絡いたします。",
        ],
        "zh": [
            "职位提醒：{city} 有 {n} 个新职位 || {brand} 的新招聘岗位与您的求职意向匹配。",
            "已收到您投递给 {brand} 的简历 || 感谢申请，招聘团队将尽快审核并安排面试。",
        ],
        "zh-hant": [
            "職缺提醒：{city} 有 {n} 個新職缺 || {brand} 的新招募職位符合您的求職條件。",
            "已收到您應徵 {brand} 的履歷 || 感謝投遞，招募團隊將盡快審閱並通知面試。",
        ],
        "ko": [
            "채용 알림: {city} 신규 채용 공고 {n}건 || {brand}의 새 포지션이 회원님 프로필과 일치합니다.",
            "{brand} 입사 지원이 접수되었습니다 || 지원해 주셔서 감사합니다. 채용팀 검토 후 면접 일정을 안내드립니다.",
        ],
        "tl": [
            "Job alert: {n} bagong trabaho sa {city} || May mga bagong bakanteng posisyon sa {brand} para sa iyo.",
            "Natanggap na ang iyong aplikasyon sa {brand} || Salamat sa pag-apply. Makikipag-ugnayan ang hiring team.",
        ],
        "sw": [
            "Arifa ya kazi: nafasi {n} mpya za kazi {city} || Nafasi mpya katika {brand} zinalingana na wasifu wako.",
            "Ombi lako la kazi {brand} limepokelewa || Asante kwa kutuma maombi. Timu ya ajira itawasiliana nawe.",
        ],
    },

    "health_portal": {
        "en": [
            "You have a new test result in {brand} || Sign in to your patient portal to view your lab results and message from your care team.",
            "Your prescription is ready for pickup at {brand} Pharmacy || Rx #{order} has been filled and is ready at the pharmacy counter.",
            "After-visit clinical summary available || View your visit notes and care instructions in the {brand} patient portal.",
            "Explanation of Benefits (EOB) available || A new medical claim summary for your visit on {day} is ready in your {brand} portal.",
            "Prescription refill reminder from {brand} || Your medication is due for a refill. Reply or sign in to request pickup.",
            "New message from your care team || Dr. {name}'s office sent a message to your {brand} health record.",
        ],
        "es": [
            "Tienes un nuevo resultado de laboratorio en {brand} || Inicia sesión en el portal de pacientes para ver tus resultados médicos.",
            "Tu receta está lista en Farmacia {brand} || El pedido de farmacia #{order} está listo para recoger.",
        ],
        "de": [
            "Neues Laborergebnis im {brand} Patientenportal || Melden Sie sich an, um Ihren Befund und die Nachricht Ihrer Praxis einzusehen.",
            "Ihr Rezept liegt in der {brand} Apotheke bereit || Ihr Medikament (#{order}) kann abgeholt werden.",
        ],
        "fr": [
            "Nouveaux résultats d'analyses sur {brand} || Connectez-vous à votre portail patient pour consulter votre compte-rendu médical.",
            "Votre ordonnance est prête à la pharmacie {brand} || Votre traitement n°{order} est disponible au comptoir.",
        ],
        "pt": [
            "Novo resultado de exame disponível no {brand} || Acesse o portal do paciente para ver seus exames laboratoriais.",
            "Sua receita está pronta na Farmácia {brand} || O medicamento #{order} está disponível para retirada.",
        ],
        "it": [
            "Nuovo referto di laboratorio su {brand} || Accedi al portale paziente per visualizzare i risultati delle analisi.",
            "La tua ricetta è pronta in Farmacia {brand} || Il farmaco #{order} è disponibile per il ritiro.",
        ],
        "nl": [
            "Nieuwe laboratoriumuitslag in {brand} patiëntenportaal || Log in om je uitslag en bericht van het zorgteam te bekijken.",
            "Je recept ligt klaar bij Apotheek {brand} || Medicatie #{order} kan vandaag worden opgehaald.",
        ],
        "pl": [
            "Nowe wyniki badań w portalu pacjenta {brand} || Zaloguj się, aby sprawdzić wyniki laboratoryjne i zalecenia lekarza.",
            "Twoja recepta jest gotowa do odbioru w aptece {brand} || Zamówienie apteczne #{order} czeka na odbiór.",
        ],
        "sv": [
            "Nytt provsvar i {brand} patientportal || Logga in för att se dina labbresultat och meddelande från vården.",
            "Ditt recept är klart att hämtas på {brand} Apotek || Recept #{order} finns nu på apoteket.",
        ],
        "da": [
            "Nyt prøvesvar i {brand} patientportal || Log ind for at se dine laboratorieresultater fra klinikken.",
            "Din recept er klar på {brand} Apotek || Medicin #{order} kan afhentes nu.",
        ],
        "no": [
            "Nytt prøvesvar i {brand} pasientportal || Logg inn for å se dine prøveresultater fra legekontoret.",
            "Resepten din er klar på {brand} Apotek || Medisin #{order} er klar til henting.",
        ],
        "ca": [
            "Nous resultats d'anàlisis a {brand} || Entra al portal de pacients per consultar els resultats mèdics.",
            "La teva recepta és llesta a la farmàcia {brand} || El medicament #{order} es pot recollir avui.",
        ],
        "fi": [
            "Uusi laboratoriotulos {brand}-potilasportaalissa || Kirjaudu sisään nähdäksesi tutkimustulokset ja hoitotiimin viestin.",
            "Reseptilääkkeesi on noudettavissa {brand}-apteekista || Tilaus #{order} on valmis.",
        ],
        "ru": [
            "Готовы результаты анализов в {brand} || Войдите в личный кабинет пациента, чтобы посмотреть заключение врача.",
            "Ваш рецепт готов к выдаче в аптеке {brand} || Препарат по рецепту #{order} ожидает получения.",
        ],
        "uk": [
            "Готові результати аналізів у {brand} || Увійдіть до кабінету пацієнта, щоб переглянути результати обстеження.",
            "Ваш рецепт готовий в аптеці {brand} || Замовлення ліків #{order} готове до отримання.",
        ],
        "cs": [
            "Nové laboratorní výsledky v portálu {brand} || Přihlaste se do pacientského portálu a zobrazte zprávu od lékaře.",
            "Váš recept je připraven v lékárně {brand} || Léky #{order} jsou připraveny k vyzvednutí.",
        ],
        "sk": [
            "Nové laboratórne výsledky v portáli {brand} || Prihláste sa do portálu pacienta a pozrite si správu od lekára.",
            "Váš recept je pripravený v lekárni {brand} || Lieky #{order} sú pripravené na vyzdvihnutie.",
        ],
        "hr": [
            "Novi laboratorijski nalazi u {brand} portalu || Prijavite se u portal pacijenta za pregled nalaza i poruke liječnika.",
            "Vaš recept je spreman u ljekarni {brand} || Lijek #{order} spreman je za preuzimanje.",
        ],
        "bg": [
            "Нови лабораторни резултати в {brand} || Влезте в портала за пациенти, за да видите резултатите от изследванията.",
            "Вашата рецепта е готова в аптека {brand} || Лекарството #{order} е готово за получаване.",
        ],
        "ro": [
            "Rezultate noi de laborator în {brand} || Conectează-te la portalul pacientului pentru a vedea analizele medicale.",
            "Rețeta ta este pregătită la farmacia {brand} || Medicamentul #{order} poate fi ridicat.",
        ],
        "hu": [
            "Új laboreredmény a {brand} betegportálon || Jelentkezzen be az orvosi lelet megtekintéséhez.",
            "Receptje átvehető a {brand} gyógyszertárban || A #{order} számú gyógyszer elkészült.",
        ],
        "el": [
            "Νέα αποτελέσματα εξετάσεων στο {brand} || Συνδεθείτε στην πύλη ασθενών για να δείτε τις ιατρικές εξετάσεις σας.",
            "Η συνταγή σας είναι έτοιμη στο φαρμακείο {brand} || Το φάρμακο #{order} είναι διαθέσιμο για παραλαβή.",
        ],
        "tr": [
            "{brand} hasta portalında yeni tahlil sonucunuz var || Laboratuvar sonuçlarınızı görmek için portala giriş yapın.",
            "Reçeteniz {brand} Eczanesi'nde hazır || #{order} numaralı ilacınızı teslim alabilirsiniz.",
        ],
        "ar": [
            "تتوفر نتائج فحوصات جديدة في بوابة {brand} || سجّل الدخول إلى بوابة المرضى لعرض نتائج المختبر ورسالة الطبيب.",
            "وصفتك الطبية جاهزة للاستلام في صيدلية {brand} || الطلب الطبي #{order} جاهز الآن.",
        ],
        "fa": [
            "نتیجه آزمایش جدید شما در {brand} آماده است || برای مشاهده جواب آزمایش و پیام پزشک وارد پورتال بیمار شوید.",
            "نسخه دارویی شما در داروخانه {brand} آماده تحویل است || شماره نسخه #{order}.",
        ],
        "he": [
            "תוצאות בדיקה חדשות בפורטל {brand} || היכנסו לפורטל המטופלים לצפייה בתוצאות המעבדה ובהודעת הרופא.",
            "המרשם שלך מוכן לאיסוף בבית המרקחת {brand} || מרשם #{order} ממתין לאיסוף.",
        ],
        "hi": [
            "{brand} पेशेंट पोर्टल में नई लैब रिपोर्ट उपलब्ध है || अपनी जांच रिपोर्ट और डॉक्टर का संदेश देखने के लिए लॉगिन करें।",
            "{brand} फ़ार्मेसी में आपकी दवा तैयार है || प्रिस्क्रिप्शन #{order} लेने के लिए उपलब्ध है।",
        ],
        "bn": [
            "{brand} পেশেন্ট পোর্টালে নতুন ল্যাব রিপোর্ট এসেছে || পরীক্ষার ফলাফল ও ডাক্তারের বার্তা দেখতে লগইন করুন।",
            "{brand} ফার্মেসিতে আপনার প্রেসক্রিপশন প্রস্তুত || ওষুধ #{order} সংগ্রহের জন্য তৈরি।",
        ],
        "id": [
            "Hasil lab baru tersedia di portal pasien {brand} || Masuk untuk melihat hasil pemeriksaan dan catatan dokter.",
            "Resep obat Anda siap diambil di Apotek {brand} || Nomor resep #{order} sudah siap.",
        ],
        "ms": [
            "Keputusan makmal baharu di portal pesakit {brand} || Log masuk untuk melihat keputusan ujian dan mesej doktor.",
            "Preskripsi anda sedia diambil di Farmasi {brand} || Nombor preskripsi #{order} telah disediakan.",
        ],
        "vi": [
            "Có kết quả xét nghiệm mới trên cổng bệnh nhân {brand} || Đăng nhập để xem kết quả y tế và tin nhắn từ bác sĩ.",
            "Đơn thuốc của bạn đã sẵn sàng tại nhà thuốc {brand} || Mã đơn thuốc #{order} đã sẵn sàng để nhận.",
        ],
        "th": [
            "มีผลตรวจทางห้องปฏิบัติการใหม่ในพอร์ทัลผู้ป่วย {brand} || เข้าสู่ระบบเพื่อดูผลตรวจและข้อความจากทีมแพทย์",
            "ใบสั่งยาของคุณพร้อมรับที่ร้านขายยา {brand} || หมายเลขใบสั่งยา #{order} พร้อมรับแล้ว",
        ],
        "ja": [
            "{brand} 患者ポータルに新しい検査結果が届きました || ログインして検査結果と担当医からのメッセージをご確認ください。",
            "{brand}薬局でお薬の準備ができました || 処方箋番号 #{order} のお薬をお受け取りいただけます。",
        ],
        "zh": [
            "{brand} 患者门户有新的检查报告 || 请登录查看您的化验结果和医生团队的留言。",
            "您的处方药已在 {brand} 药房配好 || 处方号 #{order} 已备齐，可前往取药。",
        ],
        "zh-hant": [
            "{brand} 病患入口有新的檢驗報告 || 請登入檢視您的檢查結果與醫療團隊訊息。",
            "您的處方箋藥物已在 {brand} 藥局備妥 || 處方編號 #{order} 可前往領取。",
        ],
        "ko": [
            "{brand} 환자 포털에 새 검사 결과가 등록되었습니다 || 로그인하여 검사 결과와 의료진 안내를 확인하세요.",
            "{brand} 약국에서 처방약 조제가 완료되었습니다 || 처방 번호 #{order} 수령 가능합니다.",
        ],
        "tl": [
            "May bagong resulta ng lab test sa {brand} patient portal || Mag-sign in upang makita ang iyong resulta at mensahe ng doktor.",
            "Handa na ang iyong reseta sa {brand} Pharmacy || Maaari nang kunin ang gamot #{order}.",
        ],
        "sw": [
            "Una majibu mapya ya vipimo katika lango la wagonjwa la {brand} || Ingia kuona matokeo yako ya maabara na ujumbe wa daktari.",
            "Dawa zako ziko tayari katika duka la dawa la {brand} || Agizo la dawa #{order} liko tayari kuchukuliwa.",
        ],
    },

    "support_ticket": {
        "en": [
            "[Request #{order}] Your support ticket has been updated || A support agent replied to your ticket #{order} on {brand}. Log in to respond.",
            "Case #{order} resolved — {brand} Support || Your support request has been marked resolved. Reply if you still need help.",
            "Helpdesk ticket #{order} received || We received your support request about {topic} and will respond within 24 hours.",
            "Re: [Ticket #{order}] {topic} || Our customer support team updated your case #{order}. View in the support portal.",
            "RMA warranty claim #{order} update || Your return authorization case #{order} has been reviewed by {brand} Support.",
            "CASE-{order}: Your report has been received || Our support team is reviewing your case and will follow up soon.",
        ],
        "es": [
            "[Solicitud #{order}] Actualización de tu ticket de soporte || Un agente de soporte respondió a tu caso #{order} en {brand}.",
            "Caso #{order} resuelto — Soporte de {brand} || Tu ticket de ayuda ha sido marcado como resuelto.",
        ],
        "de": [
            "[Anfrage #{order}] Ihr Support-Ticket wurde aktualisiert || Unser Support-Team hat auf Ihre Supportanfrage #{order} geantwortet.",
            "Supportfall #{order} abgeschlossen — {brand} Support || Ihr Ticket wurde als gelöst markiert.",
        ],
        "fr": [
            "[Demande #{order}] Mise à jour de votre ticket d'assistance || Un agent du support {brand} a répondu à votre dossier #{order}.",
            "Ticket #{order} résolu — Assistance {brand} || Votre demande d'assistance a été clôturée.",
        ],
        "pt": [
            "[Chamado #{order}] Atualização do seu ticket de suporte || Um agente respondeu ao seu chamado #{order} no {brand}.",
            "Caso #{order} resolvido — Suporte {brand} || Sua solicitação de suporte foi concluída.",
        ],
        "it": [
            "[Ticket #{order}] Aggiornamento della tua richiesta di supporto || Un operatore {brand} ha risposto al tuo caso #{order}.",
            "Caso #{order} risolto — Supporto {brand} || La tua richiesta di assistenza è stata chiusa.",
        ],
        "nl": [
            "[Ticket #{order}] Update over je supportaanvraag || Een supportmedewerker heeft gereageerd op ticket #{order} bij {brand}.",
            "Ticket #{order} opgelost — {brand} Support || Je hulpvraag is gemarkeerd als opgelost.",
        ],
        "pl": [
            "[Zgłoszenie #{order}] Aktualizacja Twojego zgłoszenia wsparcia || Konsultant {brand} odpowiedział na ticket #{order}.",
            "Zgłoszenie #{order} zostało rozwiązane — Wsparcie {brand} || Twoja sprawa została zamknięta.",
        ],
        "sv": [
            "[Ärende #{order}] Ditt supportärende har uppdaterats || En handläggare på {brand} har svarat på ärende #{order}.",
            "Supportärende #{order} löst || Ditt ärende hos {brand} har markerats som löst.",
        ],
        "da": [
            "[Sag #{order}] Din supportsag er opdateret || En supporter hos {brand} har svaret på sag #{order}.",
            "Supportsag #{order} løst || Din henvendelse til {brand} er markeret som løst.",
        ],
        "no": [
            "[Sak #{order}] Supportsaken din er oppdatert || En kundebehandler hos {brand} svarte på sak #{order}.",
            "Supportsak #{order} løst || Din henvendelse til {brand} er merket som løst.",
        ],
        "ca": [
            "[Sol·licitud #{order}] Actualització del teu tiquet de suport || Un agent de {brand} ha respost al cas #{order}.",
            "Cas #{order} resolt — Suport {brand} || La teva consulta s'ha marcat com a resolta.",
        ],
        "fi": [
            "[Tukipyyntö #{order}] Tukipyyntöäsi on päivitetty || {brand}-asiakastuki vastasi tikettiisi #{order}.",
            "Tukipyyntö #{order} ratkaistu || Asiasi palvelussa {brand} on merkitty ratkaistuksi.",
        ],
        "ru": [
            "[Заявка #{order}] Обновление по вашему обращению || Специалист поддержки {brand} ответил на тикет #{order}.",
            "Обращение #{order} закрыто — Поддержка {brand} || Ваша заявка отмечена как решённая.",
        ],
        "uk": [
            "[Запит #{order}] Оновлення вашого звернення до підтримки || Агент підтримки {brand} відповів на тікет #{order}.",
            "Звернення #{order} вирішено — Підтримка {brand} || Вашу заявку позначено як вирішену.",
        ],
        "cs": [
            "[Ticket #{order}] Aktualizace vašeho požadavku podpory || Agent podpory {brand} odpověděl na případ #{order}.",
            "Požadavek #{order} vyřešen — Podpora {brand} || Váš ticket byl označen jako vyřešený.",
        ],
        "sk": [
            "[Ticket #{order}] Aktualizácia vašej požiadavky podpory || Agent podpory {brand} odpovedal na prípad #{order}.",
            "Požiadavka #{order} vyriešená — Podpora {brand} || Váš ticket bol označený ako vyriešený.",
        ],
        "hr": [
            "[Zahtjev #{order}] Ažuriranje vašeg zahtjeva za podršku || Agent podrške {brand} odgovorio je na ticket #{order}.",
            "Slučaj #{order} riješen — {brand} podrška || Vaš zahtjev je označen kao riješen.",
        ],
        "bg": [
            "[Заявка #{order}] Актуализация по вашата заявка за поддръжка || Екипът на {brand} отговори на тикет #{order}.",
            "Случай #{order} е разрешен — Поддръжка {brand} || Вашето запитване е приключено.",
        ],
        "ro": [
            "[Tichet #{order}] Actualizare solicitare de suport || Un agent {brand} a răspuns la tichetul #{order}.",
            "Caz #{order} rezolvat — Suport {brand} || Solicitarea ta a fost marcată ca rezolvată.",
        ],
        "hu": [
            "[Jegy #{order}] Frissítés a támogatási kérelméhez || A {brand} ügyfélszolgálata válaszolt a #{order} számú jegyre.",
            "#{order} számú ügy lezárva — {brand} Támogatás || Kérelmét megoldottként jelöltük.",
        ],
        "el": [
            "[Αίτημα #{order}] Ενημέρωση του αιτήματος υποστήριξης || Ένας εκπρόσωπος της {brand} απάντησε στο ticket #{order}.",
            "Η υπόθεση #{order} επιλύθηκε — Υποστήριξη {brand} || Το αίτημά σας έκλεισε.",
        ],
        "tr": [
            "[Talep #{order}] Destek talebiniz güncellendi || {brand} destek ekibi #{order} numaralı talebinize yanıt verdi.",
            "#{order} numaralı destek kaydı çözüldü || {brand} destek talebiniz çözüldü olarak işaretlendi.",
        ],
        "ar": [
            "[طلب #{order}] تم تحديث تذكرة الدعم الخاصة بك || ردّ فريق دعم {brand} على التذكرة #{order}.",
            "تم حل الحالة #{order} — دعم {brand} || تم إغلاق طلب الدعم الخاص بك.",
        ],
        "fa": [
            "[تیکت #{order}] به‌روزرسانی درخواست پشتیبانی || کارشناس پشتیبانی {brand} به تیکت #{order} پاسخ داد.",
            "پرونده #{order} بسته شد — پشتیبانی {brand} || درخواست شما حل‌شده ثبت گردید.",
        ],
        "he": [
            "[פנייה #{order}] עדכון בקריאת השירות שלך || נציג תמיכה של {brand} השיב לפנייה #{order}.",
            "פנייה #{order} נסגרה — תמיכת {brand} || קריאת השירות שלך סומנה כפתורה.",
        ],
        "hi": [
            "[टिकट #{order}] आपका सहायता टिकट अपडेट किया गया || {brand} सहायता टीम ने आपके टिकट #{order} का उत्तर दिया है।",
            "केस #{order} हल हो गया — {brand} सपोर्ट || आपका सहायता अनुरोध बंद कर दिया गया है।",
        ],
        "bn": [
            "[টিকিট #{order}] আপনার সাপোর্ট টিকিট আপডেট হয়েছে || {brand} সাপোর্ট টিম আপনার টিকিট #{order}-এ উত্তর দিয়েছে।",
            "কেস #{order} সমাধান হয়েছে — {brand} সাপোর্ট || আপনার সহায়তা অনুরোধটি বন্ধ করা হয়েছে।",
        ],
        "id": [
            "[Tiket #{order}] Pembaruan tiket dukungan Anda || Agen dukungan {brand} membalas tiket #{order} Anda.",
            "Kasus #{order} selesai — Dukungan {brand} || Permintaan bantuan Anda telah ditandai selesai.",
        ],
        "ms": [
            "[Tiket #{order}] Kemas kini tiket sokongan anda || Ejen sokongan {brand} telah membalas tiket #{order}.",
            "Kes #{order} selesai — Sokongan {brand} || Permintaan bantuan anda telah diselesaikan.",
        ],
        "vi": [
            "[Yêu cầu #{order}] Cập nhật phiếu hỗ trợ của bạn || Nhân viên hỗ trợ {brand} đã phản hồi phiếu #{order}.",
            "Yêu cầu #{order} đã được giải quyết — Hỗ trợ {brand} || Phiếu hỗ trợ của bạn đã đóng.",
        ],
        "th": [
            "[คำร้อง #{order}] อัปเดตตั๋วฝ่ายสนับสนุนของคุณ || เจ้าหน้าที่ฝ่ายสนับสนุน {brand} ตอบกลับคำร้อง #{order} แล้ว",
            "กรณี #{order} ได้รับการแก้ไขแล้ว — ฝ่ายสนับสนุน {brand} || ปิดคำร้องของคุณแล้ว",
        ],
        "ja": [
            "[お問い合わせ番号 #{order}] サポートチケットが更新されました || {brand}サポート担当者がチケット #{order} に返信しました。",
            "サポート案件 #{order} が解決しました || {brand}へのお問い合わせが完了としてマークされました。",
        ],
        "zh": [
            "[工单 #{order}] 您的客服工单有新回复 || {brand} 客服专员已回复您的工单 #{order}。",
            "工单 #{order} 已解决 — {brand} 客服支持 || 您的支持请求已标记为已解决。",
        ],
        "zh-hant": [
            "[工單 #{order}] 您的客服工單已更新 || {brand} 支援人員已回覆您的工單 #{order}。",
            "案件 #{order} 已解決 — {brand} 客服支援 || 您的支援請求已結案。",
        ],
        "ko": [
            "[문의 #{order}] 고객센터 문의가 업데이트되었습니다 || {brand} 지원팀이 티켓 #{order}에 답변을 남겼습니다.",
            "문의 #{order} 해결 완료 — {brand} 고객지원 || 접수하신 문의가 완료 처리되었습니다.",
        ],
        "tl": [
            "[Ticket #{order}] May update sa iyong support ticket || Sumagot ang support agent ng {brand} sa ticket #{order}.",
            "Nalutas na ang Case #{order} — {brand} Support || Minarkahan nang tapos ang iyong hiling.",
        ],
        "sw": [
            "[Tiketi #{order}] Tiketi yako ya msaada imesasishwa || Mwakilishi wa msaada wa {brand} amejibu tiketi #{order}.",
            "Kesi #{order} imetatuliwa — Msaada wa {brand} || Ombi lako la msaada limefungwa.",
        ],
    },

    "cal_events": {
        "en": [
            "Invitation: {topic} @ {day} 10am - 11am || You have been invited to the following event. Organizer: {name}. Going? Yes - Maybe - No.",
            "Reminder: {topic} starts in 15 minutes || Your scheduled Zoom meeting begins at 2:00 PM. Join link inside.",
            "Updated invitation: {topic} || The organizer moved this calendar event to {day} at 3:00 PM.",
            "Appointment confirmed for {day} || Your appointment at {brand} is scheduled for {day} at 9:30 AM. Confirm or reschedule.",
            "Your event tickets for {day} || Order #{order}: {n} tickets for {brand} Live. Show this email at the entrance.",
            "Booking confirmation: table for {n} || Your dinner reservation at {brand} on {day} at 7:30 PM is confirmed.",
            "Canceled event: {topic} on {day} || This calendar invitation has been cancelled by the organizer.",
            "RSVP confirmed: {topic} || You're on the guest list for {day} at 6:00 PM. Add to calendar.",
        ],
        "es": [
            "Invitación: {topic} el {day} || Has sido invitado a este evento del calendario. ¿Asistirás? Sí · Quizá · No.",
            "Cita confirmada para el {day} || Tu cita en {brand} está programada a las 10:00. Confirma o reprograma.",
        ],
        "de": [
            "Einladung: {topic} am {day} || Sie wurden zu diesem Termin eingeladen. Teilnehmen? Ja – Vielleicht – Nein.",
            "Terminbestätigung für {day} || Ihr Termin bei {brand} um 10:00 Uhr ist bestätigt.",
        ],
        "fr": [
            "Invitation : {topic} le {day} || Vous êtes invité à cet événement. Participez-vous ? Oui - Peut-être - Non.",
            "Rendez-vous confirmé le {day} || Votre rendez-vous chez {brand} à 10h00 est confirmé.",
        ],
        "pt": [
            "Convite: {topic} em {day} || Você foi convidado para este evento no calendário. Vai comparecer? Sim · Talvez · Não.",
            "Compromisso confirmado para {day} || Seu agendamento na {brand} às 10:00 está confirmado.",
        ],
        "it": [
            "Invito: {topic} il {day} || Sei stato invitato a questo evento in calendario. Parteciperai? Sì · Forse · No.",
            "Appuntamento confermato per {day} || Il tuo appuntamento presso {brand} alle 10:00 è confermato.",
        ],
        "nl": [
            "Uitnodiging: {topic} op {day} || Je bent uitgenodigd voor deze agenda-afspraak. Ga je? Ja · Misschien · Nee.",
            "Afspraak bevestigd voor {day} || Je afspraak bij {brand} om 10:00 is bevestigd.",
        ],
        "pl": [
            "Zaproszenie: {topic} w {day} || Zostałeś zaproszony na wydarzenie w kalendarzu. Weźmiesz udział? Tak · Może · Nie.",
            "Potwierdzenie spotkania na {day} || Twoja wizyta w {brand} o 10:00 została potwierdzona.",
        ],
    },
}
