# Picacho in Brazilian Portuguese: a community translation of locales/en/outbox.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

outbox-title = Caixa de saída

outbox-caption = As mensagens enviadas offline ficam aqui e saem assim que houver conexão. Abra uma para alterá-la antes de ela sair.

outbox-empty = Nada aguardando envio.

outbox-status = { $count ->
    [one] 1 mensagem aguardando envio
   *[other] { $count } mensagens aguardando envio
}

outbox-status-failed = { $failed ->
    [one] { $count } na caixa de saída, 1 não enviada
   *[other] { $count } na caixa de saída, { $failed } não enviadas
}

outbox-to = Para { $to }

outbox-waiting = Aguardando conexão desde { $since }

outbox-waiting-tried = { $count ->
    [one] Aguardando desde { $since }, tentou uma vez: { $reason }
   *[other] Aguardando desde { $since }, tentou { $count } vezes: { $reason }
}

outbox-sending = Enviando…

outbox-failed = Não enviada: { $error }

outbox-send-now = Enviar agora

outbox-try-again = Tentar novamente

outbox-send-all = Enviar todas agora

outbox-edit = Editar

outbox-move-to-drafts = Mover para rascunhos

outbox-delete = Excluir

outbox-being-sent = Esta mensagem está sendo enviada.

outbox-moved-to-drafts = Movida para rascunhos. Ela só é enviada quando você a enviar de novo.

outbox-saved-offline = Sem conexão: a mensagem aguarda na caixa de saída e é enviada quando você voltar a ficar on-line.

outbox-message-sent = Mensagem da caixa de saída enviada. { $notes }

outbox-couldnt-send = Não foi possível enviar uma mensagem da caixa de saída: { $error } Ela aguarda lá para você corrigi-la.

outbox-draft-waiting = Na caixa de saída, aguardando conexão · { $body }

outbox-draft-failed = Na caixa de saída, não enviada: { $send_error } · { $body }

outbox-banner-waiting = Na caixa de saída: ela é enviada assim que houver conexão, a menos que esteja aberta aqui.

outbox-banner-failed = Na caixa de saída, não enviada: { $send_error } Altere-a e envie de novo.
