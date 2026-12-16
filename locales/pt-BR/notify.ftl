# Picacho in Brazilian Portuguese: a community translation of locales/en/notify.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

notify-new-messages = { $count ->
        [1] Nova mensagem
       *[other] { $count } novas mensagens
    }

notify-a-snoozed-message-is-back-in = Uma mensagem adiada voltou para a caixa de entrada

notify-snoozed-messages-are-back-in-the = { $count } mensagens adiadas voltaram para a caixa de entrada

notify-back-from-snooze = De volta do adiamento

notify-scheduled-message-sent = Mensagem agendada enviada

notify-no-reply-yet = Ainda sem resposta

notify-a-message-without-a-reply = Uma mensagem que você aguarda está sem resposta

notify-messages-without-a-reply = { $count } mensagens que você aguarda estão sem resposta

notify-to = { $subject } — para { $to }

notify-a-scheduled-message-wasnt-sent = Uma mensagem agendada não foi enviada

notify-its-in-drafts = Ela está em Rascunhos.

notify-its-in-drafts-2 = { $subject }: { $error } Ela está em Rascunhos.

notify-no-subject = (Sem assunto)

notify-upcoming-event = Próximo evento

notify-calendar = Agenda

notify-open = Abrir

notify-actions = Ações

notify-mark-as-read = Marcar como lida

notify-archive = Arquivar

notify-delete = Excluir

notify-reply = Responder
notify-join-meeting = Entrar na reunião

notify-mark-all-as-read = Marcar todas como lidas

notify-archive-all = Arquivar todas

notify-delete-all = Excluir todas

notify-the-account-is-gone = A conta não existe mais

notify-digest-title = Seu resumo · { $day }

notify-digest-ready = { $count ->
    [one] Seu resumo de 1 conversa ou mensagem está pronto.
   *[other] Seu resumo de { $count } conversas e mensagens está pronto.
}

notify-digest-ready-needs = { $needs ->
    [one] Seu resumo de { $count } conversas e mensagens está pronto; 1 precisa de você.
   *[other] Seu resumo de { $count } conversas e mensagens está pronto; { $needs } precisam de você.
}

notify-outbox-message-sent = Mensagem da caixa de saída enviada

notify-an-outbox-message-wasnt-sent = Não foi possível enviar uma mensagem da caixa de saída

notify-its-in-the-outbox = Ela está aguardando na caixa de saída.

notify-its-in-the-outbox-2 = { $subject }: { $error } Ela está aguardando na caixa de saída.

notify-picacho-is-locked-with-a-security-key = O Picacho está bloqueado com uma chave de segurança

notify-open-picacho-and-unlock-it = Os e-mails não são verificados até você abrir o Picacho e desbloqueá-lo com sua chave de segurança.

notify-keep-in-touch = Manter contato
notify-keep-in-touch-one = Hora de escrever para { $name }
notify-keep-in-touch-many = { $count } pessoas para retomar contato
notify-keep-in-touch-someone = Hora de escrever para alguém com quem você mantém contato
notify-contacts = Contatos

notify-dismiss = Dispensar

notify-snooze-minutes = Adiar por 10 minutos
