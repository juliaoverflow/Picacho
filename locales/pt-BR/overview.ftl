# Picacho in Brazilian Portuguese: a community translation of locales/en/overview.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

overview-good-morning = Bom dia
overview-good-afternoon = Boa tarde
overview-good-evening = Boa noite

overview-brief-unread = { $count ->
    [one] Uma mensagem não lida
   *[other] { $count } mensagens não lidas
}
overview-brief-needs = { $count ->
    [one] uma coisa que precisa de você
   *[other] { $count } coisas que precisam de você
}
overview-brief-inbox = { $count ->
    [one] { $unread } está aguardando na sua caixa de entrada.
   *[other] { $unread } estão aguardando na sua caixa de entrada.
}
overview-brief-inbox-and-needs = { $count ->
    [one] { $unread } está aguardando na sua caixa de entrada, e o último resumo encontrou { $needs }.
   *[other] { $unread } estão aguardando na sua caixa de entrada, e o último resumo encontrou { $needs }.
}
overview-brief-read-but-needs = Você está em dia, embora o último resumo tenha encontrado { $needs }.
overview-brief-all-read = Tudo na sua { $inbox } foi lido.
overview-brief-inbox-word = caixa de entrada
overview-brief-all-quiet = Você está em dia. Nada aguarda você hoje.

overview-brief-replies = { $count ->
    [one] uma resposta
   *[other] { $count } respostas
}
overview-brief-overdue = { $count ->
    [one] { $all ->
        [one] ela está atrasada
       *[other] uma está atrasada
    }
   *[other] { $count } estão atrasadas
}
overview-brief-waiting = Você aguarda { $replies }.
overview-brief-waiting-overdue = Você aguarda { $replies }, e { $overdue }.

overview-brief-next-event = A seguir: { $event }.
overview-brief-event = { $title } { $when }

overview-brief-packages = { $count ->
    [one] Uma encomenda
   *[other] { $count } encomendas
}
overview-brief-on-the-way = { $count ->
    [one] { $packages } está a caminho.
   *[other] { $packages } estão a caminho.
}
overview-brief-on-the-way-due = { $count ->
    [one] { $packages } está a caminho, com chegada prevista { $when }.
   *[other] { $packages } estão a caminho, a primeira com chegada prevista { $when }.
}

overview-brief-snoozed-link = { $count ->
    [one] Uma mensagem adiada
   *[other] { $count } mensagens adiadas
}
overview-brief-snoozed = { $count ->
    [one] { $snoozed } volta { $when }.
   *[other] { $snoozed } voltam esta semana, a primeira { $when }.
}

overview-brief-spent = { $count ->
    [one] Você gastou { $amount } neste mês, em um recibo.
   *[other] Você gastou { $amount } neste mês, em { $count } recibos.
}

overview-brief-trip-starts = { $trip } começa { $when }.

overview-brief-trip-under-way = { $trip } já começou.

overview-brief-trip-to = Sua viagem para { $place }

overview-brief-next-trip = Sua próxima viagem

overview-brief-when-at = às { $time }
overview-brief-when-today = hoje
overview-brief-when-tomorrow = amanhã
overview-brief-when-tomorrow-at = amanhã às { $time }
overview-brief-when-on = em { $date }
overview-brief-when-on-at = em { $date } às { $time }

overview-coming-up = Em breve
overview-nothing-scheduled = Nada na sua agenda para as próximas duas semanas.
overview-all-day = Dia inteiro
overview-tomorrow = Amanhã
overview-back-soon = De volta do adiamento
overview-open-calendar = Abrir agenda

overview-waiting-for-replies = Aguardando respostas
overview-waiting-meta = { $count ->
    [one] 1 mensagem
   *[other] { $count } mensagens
}
overview-waiting-meta-overdue = { $count ->
    [one] 1 mensagem
   *[other] { $count } mensagens
} · { $overdue } atrasadas
overview-to-sent = Para { $to } · enviada { $sent }
overview-overdue-tag = Atrasada
overview-remind = Lembrar { $when }
overview-more = { $count ->
    [one] mais 1
   *[other] mais { $count }
}
overview-open-waiting = Abrir Aguardando

overview-inbox-activity = Atividade da caixa de entrada
overview-last-two-weeks = Últimos 14 dias
overview-this-week = { $count ->
    [one] mensagem nos últimos 7 dias
   *[other] mensagens nos últimos 7 dias
}
overview-vs-last-week = { $percent }% em relação à semana passada
overview-day-count = { $day }: { $count ->
    [one] 1 mensagem
   *[other] { $count } mensagens
}
overview-top-senders = Quem mais escreveu
overview-no-mail-lately = Nenhum e-mail novo nas últimas duas semanas.
