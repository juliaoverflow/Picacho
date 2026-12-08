# Picacho in Brazilian Portuguese: a community translation of locales/en/compose.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

compose-that-email-link-isnt-valid = Esse link de e-mail não é válido.

compose-no-list-to-reply-to = Esta mensagem não é de uma lista de discussão que aceite respostas por e-mail.

compose-this-scheduled-message-is-being-sent = Esta mensagem agendada está sendo enviada agora.

compose-new-message = Nova mensagem

compose-connect-an-account-before-sending-your = Conecte uma conta antes de enviar. Seu rascunho foi salvo.

compose-message-sent = Mensagem enviada

compose-message-sent-waiting = Mensagem enviada. Ela fica em Aguardando até alguém responder.

compose-message-sent-2 = Mensagem enviada. { $notes }

compose-scheduled-to-send = Agendada para ser enviada { $when }.

compose-handed-to-the-server-which-sends = Entregue ao servidor, que a envia { $when }, mesmo com o Picacho fechado.

compose-the-server-couldnt-take-it-picacho = O servidor não conseguiu aceitá-la ({ $e }); o Picacho a envia { $when }.

compose-its-account-was-removed = A conta dela foi removida.

compose-scheduled-message-sent = Mensagem agendada enviada. { $notes }

compose-a-scheduled-message-wasnt-sent-its = Uma mensagem agendada não foi enviada: { $error } Ela está em Rascunhos.

compose-from-was-reset-to = { $gone } O remetente foi redefinido para { $from }.

compose-sending-messages = { $count ->
        [one] Enviando { $count } mensagem…
       *[other] Enviando { $count } mensagens…
    }

compose-sending = Enviando…

compose-undo = Desfazer

compose-merge-sent = { $count ->
        [one] 1 mensagem enviada
       *[other] { $count } mensagens enviadas
    }

compose-merge-some-failed = { $sent } de { $count } enviadas. Não enviadas: { $failed }

compose-merge-already-sending = Uma mala direta já está sendo enviada; esta pode sair quando ela terminar.

compose-merge-resuming = { $count ->
        [one] Enviando a última mensagem da mala direta, que ficou quando o Picacho parou
       *[other] Enviando as { $count } mensagens da mala direta que ficaram quando o Picacho parou
    }

compose-saved-to-drafts = Salva em Rascunhos
compose-this-message-cant-be-edited-as-new = A conta desta mensagem não está configurada aqui, então ela não pode ser editada como nova mensagem.
compose-the-message-couldnt-be-opened-as-new = Não foi possível abrir a mensagem como nova mensagem: { $e }

compose-plus-tag-refused = { $error } O remetente voltou a ser { $from }: envie de novo para enviar dele. Respostas de { $from } agora saem dele em vez dos seus endereços com +, até que um endereço com + dele seja enviado.
