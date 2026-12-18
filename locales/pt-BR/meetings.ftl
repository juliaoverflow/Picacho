# Picacho in Brazilian Portuguese: a community translation of locales/en/meetings.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

meetings-answer-yes = sim
meetings-answer-maybe = talvez
meetings-answer-no = não
meetings-poll-subject = Escolha um horário: { $title }
meetings-poll-intro = { $name } está procurando um horário para { $title }.
meetings-poll-where = Onde: { $place }
meetings-poll-times = Quais destes horários funcionam para você? ({ $zone })
meetings-poll-how = Responda sim, talvez ou não depois de cada número, ou use os links.
meetings-poll-only-this = Só este funciona
meetings-poll-answer = Responder para cada horário
meetings-poll-form-intro = Troque cada resposta por sim, talvez ou não e envie.
meetings-polls = Enquetes de reunião
meetings-polls-about = Encontre um horário com pessoas fora da sua agenda
meetings-polls-about-caption = Proponha alguns horários por e-mail. As pessoas respondem ao e-mail, e o convite sai quando as respostas chegam.
meetings-poll-new = Nova enquete
meetings-poll-check = Ver respostas
meetings-poll-checking = Verificando…
meetings-poll-title = Título
meetings-poll-title-hint = Reunião de planejamento
meetings-poll-people = Perguntar a
meetings-poll-people-hint = ana@example.com, bo@example.com
meetings-poll-place = Onde
meetings-poll-place-hint = Uma sala ou um link de videochamada
meetings-poll-from = Enviar de
meetings-poll-length = Duração
meetings-minutes = { $minutes } min
meetings-days =
    { $days ->
        [one] { $days } dia
       *[other] { $days } dias
    }
meetings-poll-times-label = Horários para propor
meetings-poll-times-caption = Horários livres no seu expediente. Escolha de 2 a { $most }.
meetings-poll-looking = Procurando horários livres…
meetings-poll-no-free-times = Nenhum horário livre nas próximas duas semanas.
meetings-poll-look-again = Procurar de novo
meetings-poll-open-for = Aberta por
meetings-poll-auto = Enviar o convite sozinho
meetings-poll-auto-caption = Quando todos responderem, ou a enquete fechar, o melhor horário sai como convite.
meetings-poll-send = Enviar enquete
meetings-poll-sent =
    { $count ->
        [one] Enquete enviada para { $count } pessoa.
       *[other] Enquete enviada para { $count } pessoas.
    }
meetings-poll-state-open = { $answered } de { $asked } responderam · fecha { $closes }
meetings-poll-state-ready = As respostas chegaram. Escolha um horário.
meetings-poll-state-sending = Enviando o convite…
meetings-poll-state-scheduled = Convite enviado para { $time }
meetings-poll-state-no-time = Nenhum horário serve para todos. Escolha um mesmo assim ou encerre a enquete.
meetings-poll-state-cancelled = Encerrada
meetings-poll-tally = { $yes } sim, { $maybe } talvez, { $no } não
meetings-poll-pick-hint = Escolha um horário para enviar o convite agora.
meetings-poll-pick = Enviar convite
meetings-poll-pick-title = Enviar o convite?
meetings-poll-pick-body =
    { $count ->
        [one] { $title } em { $time } vai para a pessoa consultada.
       *[other] { $title } em { $time } vai para as { $count } pessoas consultadas.
    }
meetings-poll-stop = Encerrar
meetings-poll-stop-title = Encerrar esta enquete?
meetings-poll-stop-body = As respostas a { $title } não serão mais lidas. Ninguém é avisado.
meetings-poll-forget = Remover
meetings-poll-sent-invitation = Convite enviado.
meetings-poll-scheduled = Convite enviado para { $title }.
meetings-poll-ready = As respostas de { $title } chegaram. Escolha um horário.
meetings-poll-no-time = Nenhum horário serve para todos em { $title }.
meetings-poll-not-sent = Não foi possível enviar o convite de { $title }: { $why }
meetings-poll-gone = Esta enquete não existe mais.
meetings-poll-no-account = A conta de envio desta enquete não existe mais.
meetings-poll-needs-title = Dê um título à enquete.
meetings-poll-bad-address = { $address } não é um endereço de e-mail.
meetings-poll-needs-people = Adicione alguém para perguntar.
meetings-poll-too-many-people = Uma enquete pode perguntar a no máximo { $most } pessoas.
meetings-poll-needs-times = Escolha pelo menos dois horários.
meetings-poll-too-many-times = Uma enquete pode propor no máximo { $most } horários.
meetings-poll-already-sent = O convite desta enquete já foi enviado.
meetings-poll-being-sent = O convite desta enquete está sendo enviado.
meetings-booking-links = Links de agendamento
meetings-booking-add = Adicionar páginas de agendamento de
meetings-booking-add-caption = Páginas onde as pessoas marcam um horário com você. Compartilhe pelo Inserir horários disponíveis no editor.
meetings-booking-kept = Seu próprio link
meetings-booking-calcom-about = Crie uma chave de API no Cal.com em Settings → Developer → API keys.
meetings-booking-nextcloud-about = Agendamentos do app Calendário do Nextcloud. Crie uma senha de aplicativo em Configurações → Segurança.
meetings-booking-proton-about = Páginas de agendamento do Proton Calendar, pela sua conta Proton.
meetings-booking-kept-about = Agendas CalDAV e Pinal não têm páginas de agendamento. Guarde aqui uma página feita em outro lugar para compartilhá-la.
meetings-booking-api-key = Chave de API
meetings-booking-calcom-server = Servidor da API (só auto-hospedado)
meetings-booking-app-password = Senha de aplicativo
meetings-booking-proton-account = Conta Proton
meetings-booking-connect = Adicionar
meetings-booking-count =
    { $count ->
        [one] { $count } página
       *[other] { $count } páginas
    }
meetings-booking-new = Nova página
meetings-booking-remove = Remover
meetings-booking-remove-title = Remover este serviço?
meetings-booking-remove-body = { $service } e suas páginas ficam como estão. O Picacho esquece o login.
meetings-booking-title = Título
meetings-booking-title-hint = Conversa de apresentação
meetings-booking-address = Endereço
meetings-booking-make = Adicionar página
meetings-booking-hidden = oculta
meetings-booking-no-link = Sem link aqui
meetings-booking-copy = Copiar link
meetings-booking-open = Abrir
meetings-booking-hide = Ocultar
meetings-booking-show = Mostrar
meetings-booking-delete-title = Excluir esta página?
meetings-booking-delete-body = { $title } é excluída no serviço. Horários já marcados continuam.
meetings-booking-insert = Inserir { $title }
meetings-booking-untitled = Página de agendamento
meetings-booking-bad-link = Digite o endereço da página, começando com https://.
meetings-booking-service-gone = Este serviço não está mais configurado.
meetings-booking-sign-in-again = A chave ou senha dele não está no chaveiro. Remova e adicione de novo.
meetings-booking-too-many-services = Você pode adicionar no máximo { $most } serviços.
meetings-booking-too-many-links = Você pode guardar no máximo { $most } links.
meetings-booking-needs-proton = Escolha uma conta Proton conectada aqui.
meetings-booking-needs-title = Dê um título à página.
meetings-booking-cant-hide = Este serviço não consegue ocultar uma página.
sync-booking-bad-server = Digite o endereço do servidor, como https://cloud.example.com.
sync-booking-https-only = O servidor precisa usar HTTPS.
sync-booking-unreachable = Não foi possível acessar { $service }.
sync-booking-refused-sign-in = { $service } não aceitou a chave ou a senha.
sync-booking-answered = { $service } respondeu { $status }{ $detail }.
sync-booking-unreadable = { $service } enviou uma resposta que o Picacho não consegue ler.
sync-booking-needs-key = Digite uma chave de API.
sync-booking-needs-password = Digite o nome de usuário e a senha de aplicativo.
sync-booking-bad-page = Esta não é uma página deste serviço.
sync-proton-booking-no-calendar = Primeiro crie uma agenda sua no Proton Calendar.
meetings-booking-no-hours = Seu expediente não deixa horário para esta página.

meetings-booking-edit = Editar

meetings-booking-notes = Notas

meetings-booking-notes-hint = Sobre o que é a reunião

meetings-booking-place = Local

meetings-booking-place-hint = Onde vocês se encontram

meetings-booking-calendar = Os agendamentos vão para

meetings-booking-calendar-caption = A agenda onde os novos agendamentos são adicionados.

meetings-booking-save = Salvar página

meetings-booking-changed = Página alterada.

meetings-booking-with-meet = Proton Meet

meetings-booking-notice = Reservar com pelo menos

meetings-booking-notice-caption = Com quanta antecedência um horário pode ser reservado.

meetings-booking-notice-none = A qualquer momento

meetings-booking-notice-two-hours = 2 horas antes

meetings-booking-notice-next-day = A partir do dia seguinte

meetings-booking-notice-two-days = 2 dias antes

meetings-booking-busy-from = Ocupado conforme

meetings-booking-busy-from-caption = Os eventos destas agendas impedem a reserva. A agenda da própria página sempre conta.

meetings-booking-reading-calendars = Lendo suas agendas…

meetings-booking-meet = Adicionar um link do Proton Meet

meetings-booking-meet-caption = O Proton cria uma videorreunião para cada reserva.

meetings-booking-cant-change = As páginas deste serviço não podem ser alteradas aqui.

meetings-booking-page-gone = Esta página não existe mais. Leia as páginas de novo.

sync-proton-booking-bad-notice = Escolha com quanta antecedência se pode reservar.

sync-proton-booking-not-your-calendar = Escolha agendas desta conta Proton.

sync-proton-booking-too-many-calendars = Escolha no máximo { $most } agendas.

sync-proton-booking-page-gone = O Proton não tem mais esta página. Leia as páginas de novo.

sync-proton-booking-cant-open = O link desta página não pode ser aberto aqui, então ela não pode ser alterada aqui.

meetings-no-poll-in-message = Esta mensagem não tem enquete.

meetings-poll-was-cancelled = Esta enquete foi cancelada.

meetings-poll-is-closed = A votação desta enquete terminou.

meetings-vote-first = Escolha primeiro sim, talvez ou não para um horário.

meetings-poll-other-mode = Esta enquete pede um tipo de voto que o Picacho não consegue enviar.
