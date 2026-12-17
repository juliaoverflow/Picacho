"""More wordings for the weakest kinds (health, jobs, developer, support,
security, renewal, welcome) in English and the seven other worded languages.
Appended after each kind's existing wordings, so the even/odd held-out split
still divides them."""

M = {
    "en": {
        "health_portal": [
            "Your prescription is ready for pickup || Rx #{order} is ready at the {brand} pharmacy counter. Pick it up within 7 days.",
            "New test results available || Your provider released new results in {brand}. Sign in to view them.",
            "Appointment reminder: Dr. {name} on {day} || Please arrive 15 minutes early and bring your insurance card. Reply C to confirm.",
            "Time to refill your medication || Rx #{order} has {n} refills left. Request a refill in the {brand} app.",
            "You have a new message from your care team || Dr. {name} sent you a message. Sign in to {brand} to read it securely.",
            "Your immunization record was updated || A new vaccine was added to your health record at {brand}.",
        ],
        "jobs_alert": [
            "Your application to {brand} || Thanks for applying for the {topic} role (Req {order}). We'll be in touch.",
            "Update on your application || After careful review, we've decided to move forward with other candidates.",
            "Interview scheduled with {brand} || Your interview is confirmed for {day} at 2:00 PM. Video link inside.",
            "{n} new jobs for you in {city} || Based on your profile: {topic} roles at {brand} and {n} other companies.",
            "Recruiters viewed your profile || {n} recruiters looked at your profile this week. See who's hiring.",
            "Complete your assessment for {brand} || Your coding assessment for requisition {order} expires on {day}.",
        ],
        "dev_alert": [
            "[{brand}/{topic}] Pull request #{order} merged || {name} merged #{order} into main. {n} files changed.",
            "Deploy failed: {topic}-prod || Build {order} failed during the release step. View logs on {brand}.",
            "Security vulnerability found in a dependency || {n} critical alerts in {topic}. Upgrade to the patched version.",
            "{name} assigned you {order} || {topic}: fix flaky integration test. Due {day}.",
            "Monitor triggered: high latency on {topic} || p95 latency above 2s for 10 minutes. Acknowledge in {brand}.",
            "Release {order} published || A new release of {brand}/{topic} is available. See the changelog.",
        ],
        "support_ticket": [
            "We received your request (#{order}) || Thanks for contacting {brand} Support. An agent will reply within 24 hours.",
            "Re: [{brand}] Ticket #{order} || {name} from {brand} Support replied to your request. Reply above this line.",
            "Your support request #{order} was closed || We hope we solved your issue. Reply to reopen it.",
            "How did we do? || Rate your recent conversation with {brand} Support about ticket #{order}.",
            "Update on case #{order} || Our team needs more information. Please reply with screenshots.",
            "Your return request #{order} || We've received your request and sent a prepaid label.",
        ],
        "security": [
            "Password reset request || Someone asked to reset the password for your {brand} account. If it wasn't you, ignore this email.",
            "New device signed in to your account || A new sign-in on Windows near {city}. If this was you, no action is needed.",
            "Your recovery email was changed || The recovery address on your {brand} account was updated on {day}.",
            "Suspicious activity detected || We blocked a sign-in attempt to your {brand} account. Review your recent activity.",
            "Your security settings changed || Two-step verification was turned off for your {brand} account.",
            "Confirm it's you || Use code {order} to finish signing in to {brand}. It expires in 10 minutes.",
        ],
        "renewal": [
            "Your plan renews on {day} || {brand} will charge {price} to your card on file. Manage your plan anytime.",
            "Payment failed for your subscription || We couldn't charge your card. Update your payment details to keep {brand}.",
            "Trial ending soon || Your {brand} trial ends on {day}. Choose a plan to keep your data.",
        ],
        "welcome": [
            "Welcome aboard, {name} || Your {brand} account is ready. Here's how to set up your profile.",
            "Thanks for joining {brand} || Start by inviting your team and connecting your calendar.",
            "Activate your account || Finish setting up {brand} in two minutes.",
        ],
    },
    "es": {
        "health_portal": [
            "Tu receta está lista para recoger || La receta #{order} te espera en la farmacia {brand}. Recógela en 7 días.",
            "Nuevos resultados de análisis || Tu médico ha publicado resultados en {brand}. Inicia sesión para verlos.",
            "Recordatorio de cita con el Dr. {name} el {day} || Llega 15 minutos antes y trae tu tarjeta sanitaria.",
            "Es hora de renovar tu medicación || Te quedan {n} renovaciones de la receta #{order}. Pídela en {brand}.",
        ],
        "jobs_alert": [
            "Tu candidatura en {brand} || Gracias por postularte al puesto de {topic} (ref. {order}). Te contactaremos pronto.",
            "Actualización sobre tu candidatura || Tras revisarla, hemos decidido continuar con otros candidatos.",
            "Entrevista programada con {brand} || Tu entrevista está confirmada para el {day} a las 14:00.",
            "{n} ofertas de empleo nuevas en {city} || Según tu perfil: puestos de {topic} en {brand} y otras empresas.",
        ],
        "dev_alert": [
            "[{brand}/{topic}] Pull request #{order} fusionado || {name} fusionó #{order} en main. {n} archivos modificados.",
            "Despliegue fallido: {topic}-prod || La compilación {order} falló en la fase de publicación. Ver registros.",
            "Vulnerabilidad en una dependencia || {n} alertas críticas en {topic}. Actualiza a la versión corregida.",
            "Alerta: latencia alta en {topic} || La latencia p95 supera los 2 s desde hace 10 minutos.",
        ],
        "support_ticket": [
            "Hemos recibido tu solicitud (#{order}) || Gracias por contactar con el soporte de {brand}. Te responderemos en 24 horas.",
            "Re: [{brand}] Ticket #{order} || {name}, del equipo de soporte, ha respondido a tu consulta.",
            "Tu solicitud de soporte #{order} se ha cerrado || Esperamos haber resuelto tu problema. Responde para reabrirla.",
            "¿Qué tal te atendimos? || Valora tu conversación con el soporte de {brand} sobre el ticket #{order}.",
        ],
        "security": [
            "Solicitud para restablecer la contraseña || Alguien pidió restablecer la contraseña de tu cuenta de {brand}. Si no fuiste tú, ignora este correo.",
            "Nuevo dispositivo conectado a tu cuenta || Nuevo inicio de sesión en Windows cerca de {city}.",
            "Se cambió tu correo de recuperación || La dirección de recuperación de tu cuenta de {brand} se actualizó el {day}.",
            "Actividad sospechosa detectada || Bloqueamos un intento de acceso a tu cuenta de {brand}. Revisa tu actividad.",
        ],
        "renewal": [
            "Tu plan se renueva el {day} || {brand} cobrará {price} a tu tarjeta. Gestiona tu plan cuando quieras.",
            "No pudimos cobrar tu suscripción || Actualiza tu forma de pago para seguir usando {brand}.",
            "Tu periodo de prueba termina pronto || Tu prueba de {brand} acaba el {day}. Elige un plan.",
        ],
        "welcome": [
            "Te damos la bienvenida, {name} || Tu cuenta de {brand} está lista. Así puedes completar tu perfil.",
            "Gracias por unirte a {brand} || Empieza invitando a tu equipo.",
            "Activa tu cuenta || Termina de configurar {brand} en dos minutos.",
        ],
    },
    "de": {
        "health_portal": [
            "Ihr Medikament ist abholbereit || Rezept #{order} liegt in der {brand} Apotheke für Sie bereit.",
            "Neue Befunde verfügbar || Ihre Praxis hat neue Ergebnisse in {brand} freigegeben. Melden Sie sich an.",
            "Terminerinnerung: Dr. {name} am {day} || Bitte bringen Sie Ihre Versichertenkarte mit.",
            "Zeit für ein Folgerezept || Für Rezept #{order} sind noch {n} Wiederholungen offen. In {brand} anfordern.",
        ],
        "jobs_alert": [
            "Ihre Bewerbung bei {brand} || Danke für Ihre Bewerbung als {topic} (Kennziffer {order}).",
            "Neuigkeiten zu Ihrer Bewerbung || Leider haben wir uns für andere Kandidat:innen entschieden.",
            "Vorstellungsgespräch bei {brand} bestätigt || Ihr Gespräch findet am {day} um 14:00 Uhr statt.",
            "{n} neue Jobs in {city} für Sie || Passend zu Ihrem Profil: {topic}-Stellen bei {brand} und weiteren Firmen.",
        ],
        "dev_alert": [
            "[{brand}/{topic}] Pull-Request #{order} gemergt || {name} hat #{order} in main gemergt. {n} Dateien geändert.",
            "Deployment fehlgeschlagen: {topic}-prod || Build {order} ist im Release-Schritt fehlgeschlagen.",
            "Sicherheitslücke in einer Abhängigkeit || {n} kritische Warnungen in {topic}. Bitte aktualisieren.",
            "Monitor ausgelöst: hohe Latenz bei {topic} || p95-Latenz über 2 s seit 10 Minuten.",
        ],
        "support_ticket": [
            "Wir haben Ihre Anfrage erhalten (#{order}) || Danke, dass Sie den {brand} Support kontaktiert haben.",
            "Re: [{brand}] Ticket #{order} || {name} vom {brand} Support hat auf Ihre Anfrage geantwortet.",
            "Ihre Supportanfrage #{order} wurde geschlossen || Antworten Sie, um sie wieder zu öffnen.",
            "Wie zufrieden waren Sie? || Bewerten Sie unseren Support zu Ticket #{order}.",
        ],
        "security": [
            "Passwort zurücksetzen || Jemand hat angefordert, das Passwort Ihres {brand}-Kontos zurückzusetzen.",
            "Neues Gerät angemeldet || Neue Anmeldung unter Windows in der Nähe von {city}.",
            "Ihre Wiederherstellungs-E-Mail wurde geändert || Die Adresse für Ihr {brand}-Konto wurde am {day} aktualisiert.",
            "Verdächtige Aktivität erkannt || Wir haben einen Anmeldeversuch bei {brand} blockiert.",
        ],
        "renewal": [
            "Ihr Tarif verlängert sich am {day} || {brand} belastet Ihre Karte mit {price}.",
            "Zahlung fehlgeschlagen || Bitte aktualisieren Sie Ihre Zahlungsdaten, um {brand} weiter zu nutzen.",
            "Ihre Testphase endet bald || Ihr {brand}-Test endet am {day}. Wählen Sie einen Tarif.",
        ],
        "welcome": [
            "Herzlich willkommen, {name} || Ihr {brand}-Konto ist bereit. So richten Sie Ihr Profil ein.",
            "Danke, dass Sie {brand} nutzen || Laden Sie zuerst Ihr Team ein.",
            "Aktivieren Sie Ihr Konto || Schließen Sie die Einrichtung von {brand} in zwei Minuten ab.",
        ],
    },
    "fr": {
        "health_portal": [
            "Votre ordonnance est prête || Votre traitement (n° {order}) vous attend à la pharmacie {brand}.",
            "Nouveaux résultats d'analyses || Votre laboratoire a publié vos résultats sur {brand}.",
            "Rappel de rendez-vous avec le Dr {name} le {day} || Pensez à apporter votre carte Vitale.",
            "Renouvellement de votre traitement || Il reste {n} renouvellements pour l'ordonnance n° {order}.",
        ],
        "jobs_alert": [
            "Votre candidature chez {brand} || Merci d'avoir postulé au poste de {topic} (réf. {order}).",
            "Suite de votre candidature || Nous avons décidé de poursuivre avec d'autres profils.",
            "Entretien confirmé avec {brand} || Votre entretien est prévu le {day} à 14 h.",
            "{n} nouvelles offres à {city} || Selon votre profil : postes {topic} chez {brand} et ailleurs.",
        ],
        "dev_alert": [
            "[{brand}/{topic}] Pull request #{order} fusionnée || {name} a fusionné #{order} dans main.",
            "Échec du déploiement : {topic}-prod || Le build {order} a échoué à l'étape de publication.",
            "Vulnérabilité dans une dépendance || {n} alertes critiques dans {topic}. Mettez à jour.",
            "Alerte : latence élevée sur {topic} || Latence p95 au-dessus de 2 s depuis 10 minutes.",
        ],
        "support_ticket": [
            "Nous avons bien reçu votre demande (#{order}) || Merci d'avoir contacté le support {brand}.",
            "Re : [{brand}] Ticket #{order} || {name} du support {brand} a répondu à votre demande.",
            "Votre demande #{order} a été clôturée || Répondez à cet e-mail pour la rouvrir.",
            "Votre avis sur notre support || Notez votre échange avec {brand} au sujet du ticket #{order}.",
        ],
        "security": [
            "Réinitialisation du mot de passe || Une demande de réinitialisation a été faite pour votre compte {brand}.",
            "Nouvel appareil connecté || Nouvelle connexion depuis Windows près de {city}.",
            "Votre e-mail de récupération a été modifié || L'adresse de récupération de votre compte {brand} a changé le {day}.",
            "Activité suspecte détectée || Nous avons bloqué une tentative de connexion à votre compte {brand}.",
        ],
        "renewal": [
            "Votre forfait sera renouvelé le {day} || {brand} débitera {price} sur votre carte.",
            "Échec du paiement de votre abonnement || Mettez à jour votre moyen de paiement pour garder {brand}.",
            "Votre essai se termine bientôt || Votre essai {brand} prend fin le {day}.",
        ],
        "welcome": [
            "Bienvenue, {name} || Votre compte {brand} est prêt. Voici comment compléter votre profil.",
            "Merci d'avoir rejoint {brand} || Commencez par inviter votre équipe.",
            "Activez votre compte || Terminez la configuration de {brand} en deux minutes.",
        ],
    },
    "pt": {
        "health_portal": [
            "Sua receita está pronta para retirada || O pedido #{order} está na farmácia {brand}. Retire em até 7 dias.",
            "Novos resultados de exames || Seu médico liberou resultados no portal {brand}.",
            "Lembrete de consulta com Dr. {name} na {day} || Chegue 15 minutos antes com sua carteirinha.",
            "Hora de renovar sua medicação || A receita #{order} tem {n} renovações. Peça pelo app {brand}.",
        ],
        "jobs_alert": [
            "Sua candidatura na {brand} || Obrigado por se candidatar à vaga de {topic} (ref. {order}).",
            "Atualização sobre sua candidatura || Decidimos seguir com outros candidatos neste momento.",
            "Entrevista agendada com a {brand} || Sua entrevista está confirmada para {day} às 14h.",
            "{n} novas vagas em {city} || Com base no seu perfil: vagas de {topic} na {brand}.",
        ],
        "dev_alert": [
            "[{brand}/{topic}] Pull request #{order} mesclado || {name} mesclou #{order} na main.",
            "Falha no deploy: {topic}-prod || O build {order} falhou na etapa de publicação.",
            "Vulnerabilidade em uma dependência || {n} alertas críticos em {topic}. Atualize a versão.",
            "Alerta: latência alta em {topic} || Latência p95 acima de 2 s há 10 minutos.",
        ],
        "support_ticket": [
            "Recebemos sua solicitação (#{order}) || Obrigado por entrar em contato com o suporte {brand}.",
            "Re: [{brand}] Chamado #{order} || {name}, do suporte {brand}, respondeu à sua solicitação.",
            "Seu chamado #{order} foi encerrado || Responda para reabri-lo.",
            "Como foi nosso atendimento? || Avalie o suporte {brand} no chamado #{order}.",
        ],
        "security": [
            "Pedido de redefinição de senha || Alguém pediu para redefinir a senha da sua conta {brand}.",
            "Novo dispositivo conectado || Novo login no Windows perto de {city}.",
            "Seu e-mail de recuperação foi alterado || O endereço de recuperação da conta {brand} mudou em {day}.",
            "Atividade suspeita detectada || Bloqueamos uma tentativa de acesso à sua conta {brand}.",
        ],
        "renewal": [
            "Seu plano renova em {day} || A {brand} vai cobrar {price} no seu cartão.",
            "Falha no pagamento da assinatura || Atualize sua forma de pagamento para continuar com a {brand}.",
            "Seu teste termina em breve || O teste da {brand} acaba em {day}.",
        ],
        "welcome": [
            "Boas-vindas, {name} || Sua conta {brand} está pronta. Veja como completar seu perfil.",
            "Obrigado por entrar na {brand} || Comece convidando sua equipe.",
            "Ative sua conta || Termine de configurar a {brand} em dois minutos.",
        ],
    },
    "it": {
        "health_portal": [
            "La tua ricetta è pronta per il ritiro || Il farmaco (n. {order}) ti aspetta alla farmacia {brand}.",
            "Nuovi referti disponibili || Il tuo medico ha pubblicato nuovi risultati su {brand}.",
            "Promemoria visita con il Dr. {name} {day} || Porta con te la tessera sanitaria.",
            "È ora di rinnovare la terapia || Restano {n} rinnovi per la ricetta n. {order}.",
        ],
        "jobs_alert": [
            "La tua candidatura presso {brand} || Grazie per esserti candidato come {topic} (rif. {order}).",
            "Aggiornamento sulla tua candidatura || Abbiamo deciso di proseguire con altri candidati.",
            "Colloquio confermato con {brand} || Il colloquio è fissato per {day} alle 14:00.",
            "{n} nuove offerte di lavoro a {city} || In base al tuo profilo: ruoli {topic} presso {brand}.",
        ],
        "dev_alert": [
            "[{brand}/{topic}] Pull request #{order} unita || {name} ha unito #{order} in main.",
            "Deploy non riuscito: {topic}-prod || La build {order} è fallita durante il rilascio.",
            "Vulnerabilità in una dipendenza || {n} avvisi critici in {topic}. Aggiorna la versione.",
            "Allarme: latenza alta su {topic} || Latenza p95 sopra 2 s da 10 minuti.",
        ],
        "support_ticket": [
            "Abbiamo ricevuto la tua richiesta (#{order}) || Grazie per aver contattato l'assistenza {brand}.",
            "Re: [{brand}] Ticket #{order} || {name} dell'assistenza {brand} ha risposto alla tua richiesta.",
            "La tua richiesta #{order} è stata chiusa || Rispondi per riaprirla.",
            "Com'è andata con l'assistenza? || Valuta la conversazione sul ticket #{order}.",
        ],
        "security": [
            "Richiesta di reimpostazione password || Qualcuno ha chiesto di reimpostare la password del tuo account {brand}.",
            "Nuovo dispositivo connesso || Nuovo accesso da Windows vicino a {city}.",
            "L'email di recupero è stata modificata || L'indirizzo di recupero del tuo account {brand} è cambiato {day}.",
            "Attività sospetta rilevata || Abbiamo bloccato un tentativo di accesso al tuo account {brand}.",
        ],
        "renewal": [
            "Il tuo piano si rinnova {day} || {brand} addebiterà {price} sulla tua carta.",
            "Pagamento dell'abbonamento non riuscito || Aggiorna il metodo di pagamento per continuare con {brand}.",
            "La prova sta per finire || La tua prova di {brand} termina {day}.",
        ],
        "welcome": [
            "Benvenuto, {name} || Il tuo account {brand} è pronto. Ecco come completare il profilo.",
            "Grazie per esserti unito a {brand} || Inizia invitando il tuo team.",
            "Attiva il tuo account || Completa la configurazione di {brand} in due minuti.",
        ],
    },
    "nl": {
        "health_portal": [
            "Je medicijnen liggen klaar || Recept #{order} ligt klaar bij apotheek {brand}. Haal het binnen 7 dagen op.",
            "Nieuwe uitslagen beschikbaar || Je zorgverlener heeft nieuwe uitslagen in {brand} gezet.",
            "Herinnering: afspraak met dr. {name} op {day} || Neem je verzekeringspas mee.",
            "Tijd om je medicijnen te herhalen || Recept #{order} heeft nog {n} herhalingen.",
        ],
        "jobs_alert": [
            "Je sollicitatie bij {brand} || Bedankt voor je sollicitatie als {topic} (vacature {order}).",
            "Update over je sollicitatie || We hebben besloten verder te gaan met andere kandidaten.",
            "Sollicitatiegesprek bij {brand} bevestigd || Je gesprek is op {day} om 14:00.",
            "{n} nieuwe vacatures in {city} || Op basis van je profiel: {topic}-functies bij {brand}.",
        ],
        "dev_alert": [
            "[{brand}/{topic}] Pull request #{order} gemerged || {name} heeft #{order} in main gemerged.",
            "Deploy mislukt: {topic}-prod || Build {order} is mislukt tijdens de release.",
            "Kwetsbaarheid in een dependency || {n} kritieke meldingen in {topic}. Werk bij naar de nieuwe versie.",
            "Monitor afgegaan: hoge latency op {topic} || p95-latency boven 2 s sinds 10 minuten.",
        ],
        "support_ticket": [
            "We hebben je verzoek ontvangen (#{order}) || Bedankt voor je bericht aan de klantenservice van {brand}.",
            "Re: [{brand}] Ticket #{order} || {name} van {brand} Support heeft op je vraag gereageerd.",
            "Je supportverzoek #{order} is gesloten || Reageer om het opnieuw te openen.",
            "Hoe hebben we het gedaan? || Beoordeel ons gesprek over ticket #{order}.",
        ],
        "security": [
            "Wachtwoord opnieuw instellen || Iemand heeft gevraagd het wachtwoord van je {brand}-account te resetten.",
            "Nieuw apparaat ingelogd || Nieuwe aanmelding op Windows in de buurt van {city}.",
            "Je herstel-e-mailadres is gewijzigd || Het herstel-adres van je {brand}-account is op {day} aangepast.",
            "Verdachte activiteit gezien || We hebben een inlogpoging op je {brand}-account geblokkeerd.",
        ],
        "renewal": [
            "Je abonnement wordt op {day} verlengd || {brand} schrijft {price} af van je kaart.",
            "Betaling mislukt || Werk je betaalgegevens bij om {brand} te blijven gebruiken.",
            "Je proefperiode eindigt bijna || Je proefperiode bij {brand} stopt op {day}.",
        ],
        "welcome": [
            "Welkom, {name} || Je {brand}-account is klaar. Zo maak je je profiel compleet.",
            "Bedankt voor je aanmelding bij {brand} || Begin met het uitnodigen van je team.",
            "Activeer je account || Rond de installatie van {brand} in twee minuten af.",
        ],
    },
    "pl": {
        "health_portal": [
            "Twój lek jest gotowy do odbioru || Recepta nr {order} czeka w aptece {brand}. Odbierz w ciągu 7 dni.",
            "Nowe wyniki badań || Lekarz udostępnił nowe wyniki w portalu {brand}.",
            "Przypomnienie o wizycie u dr. {name} w {day} || Zabierz ze sobą dokument tożsamości.",
            "Czas wykupić kolejną receptę || Recepta nr {order}: pozostało {n} realizacji.",
        ],
        "jobs_alert": [
            "Twoja aplikacja do {brand} || Dziękujemy za aplikację na stanowisko {topic} (nr ref. {order}).",
            "Informacja o Twojej rekrutacji || Zdecydowaliśmy się kontynuować z innymi kandydatami.",
            "Rozmowa kwalifikacyjna w {brand} potwierdzona || Rozmowa odbędzie się w {day} o 14:00.",
            "{n} nowych ofert pracy w {city} || Na podstawie Twojego profilu: oferty {topic} w {brand}.",
        ],
        "dev_alert": [
            "[{brand}/{topic}] Pull request #{order} scalony || {name} scalił #{order} do main.",
            "Wdrożenie nieudane: {topic}-prod || Build {order} nie powiódł się na etapie wydania.",
            "Podatność w zależności || {n} krytycznych alertów w {topic}. Zaktualizuj wersję.",
            "Alarm: wysokie opóźnienie w {topic} || Opóźnienie p95 powyżej 2 s od 10 minut.",
        ],
        "support_ticket": [
            "Otrzymaliśmy Twoje zgłoszenie (#{order}) || Dziękujemy za kontakt z obsługą {brand}.",
            "Re: [{brand}] Zgłoszenie #{order} || {name} z działu wsparcia {brand} odpowiedział na Twoje pytanie.",
            "Twoje zgłoszenie #{order} zostało zamknięte || Odpowiedz, aby je ponownie otworzyć.",
            "Jak oceniasz naszą pomoc? || Oceń rozmowę ze wsparciem {brand} w sprawie #{order}.",
        ],
        "security": [
            "Prośba o zresetowanie hasła || Ktoś poprosił o zresetowanie hasła do Twojego konta {brand}.",
            "Nowe urządzenie zalogowane || Nowe logowanie z Windows w pobliżu {city}.",
            "Zmieniono e-mail do odzyskiwania konta || Adres odzyskiwania konta {brand} zmieniono w {day}.",
            "Wykryto podejrzaną aktywność || Zablokowaliśmy próbę logowania na Twoje konto {brand}.",
        ],
        "renewal": [
            "Twój plan odnowi się w {day} || {brand} obciąży Twoją kartę kwotą {price}.",
            "Płatność za subskrypcję nie powiodła się || Zaktualizuj dane płatności, aby dalej korzystać z {brand}.",
            "Okres próbny wkrótce się kończy || Twój okres próbny w {brand} kończy się w {day}.",
        ],
        "welcome": [
            "Witaj, {name} || Twoje konto {brand} jest gotowe. Uzupełnij swój profil.",
            "Dziękujemy za dołączenie do {brand} || Zacznij od zaproszenia zespołu.",
            "Aktywuj swoje konto || Dokończ konfigurację {brand} w dwie minuty.",
        ],
    },
}

# People's own mail on the same topics, added to the multilingual hard
# Primary set so Security's, Health's and Jobs' words don't move it.
H = {
    "es": [
        "¿Me pasas la contraseña del wifi? || La cambiaste el finde y ya no me conecto. Gracias!",
        "Resultados del análisis || Ya me llegaron, todo bien. El médico dice que nos vemos en seis meses.",
        "Entrevista el {day} || Me han llamado para la segunda entrevista, ¡crucemos los dedos!",
        "No puedo entrar a la cuenta || Me pide un código que llega a tu móvil, ¿me lo mandas?",
    ],
    "de": [
        "Passwort fürs WLAN? || Du hast es am Wochenende geändert, ich komme nicht mehr rein.",
        "Arzttermin am {day} || Kannst du mich nach der Arbeit zur Praxis fahren?",
        "Vorstellungsgespräch || Ich habe die zweite Runde! Drück mir am {day} die Daumen.",
        "Kannst du mir den Code schicken? || Die Anmeldung schickt den Bestätigungscode an dein Handy.",
    ],
    "fr": [
        "Le mot de passe du wifi ? || Tu l'as changé ce week-end, je n'arrive plus à me connecter.",
        "Rendez-vous chez le médecin {day} || Tu peux m'y emmener après le travail ?",
        "Mon entretien || J'ai le deuxième entretien {day}, croise les doigts !",
        "Tu peux m'envoyer le code ? || La connexion envoie le code sur ton téléphone.",
    ],
    "pt": [
        "Senha do wifi? || Você mudou no fim de semana e não consigo conectar.",
        "Consulta no {day} || Você pode me levar ao médico depois do trabalho?",
        "Entrevista de emprego || Passei para a segunda fase! Torce por mim {day}.",
        "Me manda o código? || O login mandou o código de verificação pro seu celular.",
    ],
    "it": [
        "Password del wifi? || L'hai cambiata nel weekend e non riesco a collegarmi.",
        "Visita dal medico {day} || Mi accompagni dopo il lavoro?",
        "Il colloquio || Mi hanno richiamato per il secondo colloquio, incrocia le dita!",
        "Mi mandi il codice? || L'accesso ha inviato il codice di verifica al tuo telefono.",
    ],
    "nl": [
        "Wachtwoord van de wifi? || Je hebt het in het weekend veranderd, ik kom er niet meer op.",
        "Doktersafspraak op {day} || Kun je me na het werk even brengen?",
        "Sollicitatiegesprek || Ik mag op gesprek in de tweede ronde! Duimen op {day}.",
        "Stuur je me de code? || De inlog stuurt de verificatiecode naar jouw telefoon.",
    ],
    "pl": [
        "Hasło do wifi? || Zmieniłeś je w weekend i nie mogę się połączyć.",
        "Wizyta u lekarza w {day} || Podwieziesz mnie po pracy?",
        "Rozmowa o pracę || Przeszedłem do drugiego etapu! Trzymaj kciuki w {day}.",
        "Wyślesz mi kod? || Logowanie wysłało kod weryfikacyjny na twój telefon.",
    ],
    "ru": [
        "Пароль от вайфая? || Ты поменял его на выходных, не могу подключиться.",
        "Запись к врачу на {day} || Сможешь отвезти меня после работы?",
        "Собеседование || Меня позвали на второй этап! Держи кулачки.",
        "Пришли код, пожалуйста || Вход отправил код подтверждения на твой телефон.",
    ],
    "ja": [
        "Wi-Fiのパスワード教えて || 週末に変えたよね？つながらなくなっちゃった。",
        "{day}の病院 || 仕事のあと送ってもらえる？",
        "面接の結果 || 二次面接に進めた！応援してね。",
        "コード送ってくれる？ || ログインの確認コードがそっちの携帯に届いたみたい。",
    ],
    "zh": [
        "WiFi 密码是多少？ || 你周末改了吧，我连不上了。",
        "{day}去医院 || 下班后能送我一下吗？",
        "面试进二面了 || 下周二面，帮我加油！",
        "把验证码发我一下 || 登录的验证码发到你手机上了。",
    ],
    "ko": [
        "와이파이 비밀번호 뭐야? || 주말에 바꿨지? 연결이 안 돼.",
        "{day} 병원 예약 || 퇴근하고 좀 데려다줄 수 있어?",
        "면접 붙었어 || 2차 면접 간다! 응원해 줘.",
        "인증번호 좀 보내줘 || 로그인 인증번호가 네 폰으로 갔대.",
    ],
    "ar": [
        "ما كلمة سر الواي فاي؟ || غيرتها في عطلة الأسبوع ولا أستطيع الاتصال.",
        "موعد الطبيب يوم {day} || هل يمكنك توصيلي بعد العمل؟",
        "المقابلة || تأهلت للمقابلة الثانية! ادعُ لي.",
        "أرسل لي الرمز || رمز التحقق وصل إلى هاتفك.",
    ],
    "tr": [
        "Wifi şifresi neydi? || Hafta sonu değiştirdin galiba, bağlanamıyorum.",
        "{day} doktor randevusu || İşten sonra beni bırakabilir misin?",
        "Mülakat || İkinci aşamaya geçtim! Şans dile.",
        "Kodu atar mısın? || Girişte doğrulama kodu senin telefonuna gitti.",
    ],
    "sv": [
        "Lösenordet till wifi? || Du bytte det i helgen, jag kommer inte in.",
        "Läkartid på {day} || Kan du skjutsa mig efter jobbet?",
        "Jobbintervju || Jag gick vidare till andra intervjun! Håll tummarna.",
        "Kan du skicka koden? || Inloggningen skickade koden till din telefon.",
    ],
    "fi": [
        "Mikä on wifin salasana? || Vaihdoit sen viikonloppuna, en pääse verkkoon.",
        "Lääkäriaika {day} || Voitko heittää minut sinne töiden jälkeen?",
        "Työhaastattelu || Pääsin toiselle kierrokselle! Peukut pystyyn.",
        "Lähetätkö koodin? || Kirjautuminen lähetti vahvistuskoodin sinun puhelimeesi.",
    ],
    "hi": [
        "वाईफ़ाई का पासवर्ड क्या है? || तुमने वीकेंड पर बदल दिया, अब कनेक्ट नहीं हो रहा।",
        "{day} को डॉक्टर के पास || काम के बाद मुझे छोड़ दोगे?",
        "इंटरव्यू || दूसरे राउंड में पहुंच गया! दुआ करना।",
        "कोड भेज दो || लॉगिन का कोड तुम्हारे फ़ोन पर गया है।",
    ],
    "id": [
        "Password wifi apa? || Kamu ganti waktu akhir pekan ya, aku nggak bisa konek.",
        "Ke dokter hari {day} || Bisa antar aku sepulang kerja?",
        "Wawancara kerja || Aku lolos ke tahap kedua! Doakan ya.",
        "Kirim kodenya dong || Kode verifikasi login masuk ke HP kamu.",
    ],
}
