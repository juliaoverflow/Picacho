# Picacho in Brazilian Portuguese: a community translation of locales/en/later.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

later-snoozing-needs-mail-kept-on-the = Adiar exige e-mails mantidos no servidor (IMAP).

later-snooze-until = Adiar até

later-snoozed-messages-until = { $count ->
        [1] Adiada até { $when }
       *[other] { $count } mensagens adiadas até { $when }
    }

later-couldnt-snooze = Não foi possível adiar: { $e }

later-back-from-snooze = De volta do adiamento: { $subject }

later-snoozed-messages-are-back-in-the = { $count } mensagens adiadas voltaram para a caixa de entrada

later-couldnt-bring-back-snoozed-mail = Não foi possível trazer de volta os e-mails adiados: { $e }

later-unsnooze = Cancelar adiamento

later-snooze-until-another-time = @Adiar para outro horário

later-snoozed-until-it-comes-back-to = Adiada até { $when }. Ela volta para a caixa de entrada, como não lida.

later-searching-on-the-server = Buscando em { $mailbox_label } no servidor…

later-try-again = Tentar novamente

later-the-newest-of-matches-on-the = { $count ->
        [one] A { $newest } mais recente de { $total } correspondência no servidor
       *[other] As { $newest } mais recentes de { $total } correspondências no servidor
    }

later-no-matches-on-the-server = Nenhuma correspondência no servidor

later-matches-on-the-server = { $count ->
        [one] { $shown } correspondência no servidor
       *[other] { $shown } correspondências no servidor
    }

later-show-local-matches = Mostrar correspondências locais

later-only-mail-on-this-computer-is = Somente os e-mails deste dispositivo são buscados.

later-search-gmail = Buscar no Gmail · ↩

later-search-the-server = Buscar no servidor · ↩

later-show-all-mail = Mostrar todos os e-mails

later-searches-on-the-server-look-in-an-accounts-folders = As buscas mantidas no servidor procuram nas pastas de uma conta: abra uma delas, ou Todos os e-mails da conta, primeiro.

later-running-a-search-kept-on-the-server = Executando “{ $name }” em { $mailbox_label } no servidor…

later-a-search-kept-on-the-server-found-nothing = “{ $name }” no servidor não encontra nada aqui

later-the-newest-a-search-kept-on-the-server-found = { $count ->
        [one] A { $newest } mais recente de { $total } mensagem que “{ $name }” encontra no servidor
       *[other] As { $newest } mais recentes de { $total } mensagens que “{ $name }” encontra no servidor
    }

later-what-a-search-kept-on-the-server-found = { $count ->
        [one] { $shown } mensagem que “{ $name }” encontra no servidor
       *[other] { $shown } mensagens que “{ $name }” encontra no servidor
    }

later-dont-send = Não enviar

later-send-receipt = Enviar confirmação

later-asks-to-be-told-when-youve = { $sender } pede para ser avisado quando você ler esta mensagem.

later-asks-that-be-told-when-youve = { $sender } pede que { $receipt_to } seja avisado quando você ler esta mensagem.

later-read-receipt-sent = Confirmação de leitura enviada

later-the-read-receipt-wasnt-sent = A confirmação de leitura não foi enviada: { $e }

later-the-originals-attachments-couldnt-be-added = Não foi possível adicionar os anexos do original: { $e }
