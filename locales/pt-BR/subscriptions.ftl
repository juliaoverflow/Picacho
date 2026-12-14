# Picacho in Brazilian Portuguese: a community translation of locales/en/subscriptions.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

subscriptions-mark-all-as-read = Marcar todas como lidas

subscriptions-mark-all-as-unread = Marcar todas como não lidas

subscriptions-move-all-to-inbox = Mover todas para a caixa de entrada

subscriptions-archive-all = Arquivar todas

subscriptions-move-all-to-spam = Mover todas para spam

subscriptions-move-all-to-trash = Mover todas para a lixeira

subscriptions-move-all-to-folder = Mover todas para a pasta…

subscriptions-message = { $count ->
        [one] { $shown } mensagem
       *[other] { $shown } mensagens
    }

subscriptions-marked-from-as-read = { $messages } de { $who } marcadas como lidas

subscriptions-marked-from-as-unread = { $messages } de { $who } marcadas como não lidas

subscriptions-moved-from-to = { $messages } de { $who } movidas para { $to }

subscriptions-couldnt-change-s-mail = Não foi possível alterar os e-mails de { $who }: { $e }

subscriptions-add-this-mailboxs-account-to-unsubscribe = Adicione a conta desta caixa de correio para cancelar a assinatura.

subscriptions-checking-how-to-unsubscribe-from = Verificando como cancelar a assinatura de { $who }…

subscriptions-couldnt-unsubscribe = Não foi possível cancelar a assinatura: { $e }

subscriptions-email-to-unsubscribe = Enviar e-mail para { $to } para cancelar a assinatura?

subscriptions-a-message-saying-unsubscribe-with-the = Uma mensagem dizendo "unsubscribe", com o assunto "{ $subject }", será enviada de { $email } para { $to }.

subscriptions-send = Enviar

subscriptions-open-s-unsubscribe-page = Abrir a página de cancelamento de assinatura de { $who }?

subscriptions-will-open-in-your-browser = { $url } será aberto no seu navegador.

subscriptions-open = Abrir

subscriptions-the-senders-signature-doesnt-cover-this =
    {""}

    A assinatura do remetente não cobre esta solicitação, então ela pode não vir de { $address }.

subscriptions-cancel = Cancelar

subscriptions-unsubscribed-from = Assinatura de { $who } cancelada

subscriptions-picacho-only-opens-web-and-email = O Picacho só abre links da web e de e-mail.

subscriptions-finish-unsubscribing-from-on-the-page = Conclua o cancelamento da assinatura de { $who } na página que foi aberta

subscriptions-unsubscribed = Assinatura cancelada

subscriptions-unsubscribing = Cancelando assinatura…

subscriptions-unsubscribe = Cancelar assinatura

subscriptions-this-message-is-from-a-mailing = Esta mensagem é de uma lista de e-mails ou assinatura.

subscriptions-subscriptions = Assinaturas

subscriptions-choose-a-subscription-to-see-its = Escolha uma assinatura para ver seus e-mails

subscriptions-subscribed = Assinadas · { $shown }

subscriptions-unsubscribed-2 = Canceladas · { $shown }

subscriptions-senders-whose-mail-offers-to-unsubscribe = Remetentes cujos e-mails oferecem cancelar a assinatura

subscriptions-sender-message-unread = { $senders ->
        [one] { $senders_shown } remetente
       *[other] { $senders_shown } remetentes
    } · { $messages ->
        [one] { $messages_shown } mensagem
       *[other] { $messages_shown } mensagens
    } · { $unread } não lidas

subscriptions-loading = Carregando…

subscriptions-you-havent-unsubscribed-from-anything-yet = Você ainda não cancelou nenhuma assinatura

subscriptions-no-subscriptions-found = Nenhuma assinatura encontrada

subscriptions-more-actions = @Mais ações

subscriptions-unread = { $count ->
        [one] { $shown } não lida
       *[other] { $shown } não lidas
    }

subscriptions-message-2 = { $count ->
        [one] { $shown } mensagem
       *[other] { $shown } mensagens
    }

subscriptions-selected = { $count ->
       *[other] { $shown } selecionadas
    }

subscriptions-mark-as-read = @Marcar como lida

subscriptions-move-to-trash = @Mover para a lixeira

subscriptions-done = Concluído

subscriptions-back-to-subscriptions = @Voltar às assinaturas

subscriptions-message-unread = { $address } · { $count ->
        [one] { $shown } mensagem
       *[other] { $shown } mensagens
    } · { $unread } não lidas

subscriptions-no-messages = Nenhuma mensagem

subscriptions-back-to-the-list = @Voltar à lista

subscriptions-subscriptions-2 = Assinaturas › { $name }

subscriptions-last-email = Último e-mail { $date }

# The stream of newsletters from the Inbox, read one article at a time
subscriptions-reading = Leitura

# Button over the subscriptions that opens Reading
subscriptions-read = Ler

subscriptions-read-newsletters = Ler newsletters

subscriptions-back-to-reading = @Voltar para Leitura

subscriptions-reading-archive = @Arquivar

subscriptions-reading-nothing = Nenhuma newsletter esperando na Caixa de entrada

subscriptions-reading-no-subject = (Sem assunto)

subscriptions-reading-articles = { $count ->
        [one] { $shown } artigo
       *[other] { $shown } artigos
    } · { $unread } não lidos

# Switch in Reading and in Settings → Rules & Layout; off at first
subscriptions-reading-hide-inbox = Ocultar newsletters da Caixa de entrada

subscriptions-reading-hide-inbox-caption = Newsletters de remetentes que você assina aparecem só em Leitura.
