# Picacho in Brazilian Portuguese: a community translation of locales/en/manage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-applock-a-passcode-needs-at-least-characters = Um código de acesso precisa ter pelo menos { $min_passcode } caracteres.

manage-applock-a-passcode-cant-begin-or-end = Um código de acesso não pode começar nem terminar com espaço.

manage-archive-the-export-was-stopped = A exportação foi interrompida.

manage-archive-mail-cant-be-imported-into-this = Não é possível importar e-mails para esta caixa de correio. Escolha a caixa de entrada, o Arquivo ou uma das suas pastas.

manage-archive-the-import-was-stopped = A importação foi interrompida.

manage-archive-these-messages-are-already-in-this = Estas mensagens já estão nesta conta.

manage-archive-message-belongs-to-another-account = A mensagem pertence a outra conta

manage-archive-mail-cant-be-moved-into-this = Não é possível mover e-mails para esta caixa de correio.

manage-archive-exported = { $count ->
        [one] { $count } mensagem exportada
       *[other] { $count } mensagens exportadas
    }

manage-archive-imported = { $count ->
        [one] { $count } mensagem importada
       *[other] { $count } mensagens importadas
    }

manage-archive-moved-to = { $count ->
        [one] { $count } mensagem movida
       *[other] { $count } mensagens movidas
    } para { $name }

manage-archive-and = { $notice }; { $more }

manage-archive-skipped = { $count ->
        [one] { $count } mensagem não pôde ser importada
       *[other] { $count } mensagens não puderam ser importadas
    }

manage-archive-marked-deleted = { $count ->
        [one] { $count } marcada como excluída no arquivo foi mantida
       *[other] { $count } marcadas como excluídas no arquivo foram mantidas
    }

manage-avatar-this-image-could-not-be-read = Não foi possível ler esta imagem.

manage-backend-the-server-didnt-allow-this-account = O servidor não permitiu que esta conta { $what }: { $why }

manage-backend-couldnt = Não foi possível { $what }

manage-backend-sign-in-to-proton-with-its = Entre no Proton pelas etapas dele.

manage-backend-choose-the-same-email-address-to = Escolha o mesmo endereço de e-mail para reconectar esta caixa de correio.

manage-backend-enter-your-password-or-app-password = Informe sua senha ou senha de app.

manage-backend-this-sign-in-can-no-longer = Este login não pode mais ser repetido. Entre novamente.

manage-backend-the-server-didnt-say-which-address = O servidor não informou qual endereço entrou. Informe seu endereço de e-mail e tente novamente.

manage-backend-is-already-added = { $email } já foi adicionado.

manage-backend-sign-in-cancelled = Login cancelado.

manage-backend-microsoft-signed-you-in-but-outlooks = A Microsoft fez seu login, mas o servidor de e-mail do Outlook recusou { $email }. O Outlook.com desativa o IMAP em contas novas: em outlook.live.com, abra Configurações → E-mail → Encaminhamento e IMAP, ative o IMAP, salve e escolha Tentar novamente. Se você entra na Microsoft com um endereço diferente do endereço do Outlook, faça do endereço do Outlook o seu alias principal. Contas de trabalho e escola com o IMAP desativado podem ser adicionadas com “Usar o Microsoft Graph”.

manage-backend-the-account-this-one-was-shared = A conta com a qual esta foi compartilhada não existe mais. Remova esta.

manage-backend-the-account-was-removed = A conta foi removida.

manage-backend-already-sends-as = { $email } já envia como { $address }.

manage-backend-enter-the-password-for-its-outgoing = Informe a senha do servidor de saída dele.

manage-backend-couldnt-sign-in-to = Não foi possível entrar em { $host }

manage-backend-remove-first-with-this-accounts-sign = Remova primeiro { $accounts }: { $count ->
        [one] ela foi compartilhada
       *[other] elas foram compartilhadas
    } com o login desta conta.

manage-backend-this-account-has-no-saved-password = Esta conta não tem senha salva. Entre novamente com a senha para deixar de usar o Kerberos.

manage-backend-client-certificates-are-for-imap-pop3 = Certificados de cliente são para contas IMAP, POP3, JMAP e Exchange.

manage-backend-this-account-signs-in-as-sign = Esta conta entra como { $owner }: entre novamente lá.

manage-backend-this-accounts-mail-is-not-encrypted = Os e-mails desta conta não estão criptografados.

manage-backend-this-message-is-encrypted-remove-this = Esta mensagem está criptografada. Remova esta conta Pinal e adicione-a novamente para que o Picacho receba suas chaves de criptografia.

manage-backend-the-server-omitted-requested-headers-cached = O servidor deixou de fora alguns cabeçalhos; os e-mails daqui são mantidos. Atualize para tentar de novo.

manage-backend-the-server-reset-this-mailboxs-message = O servidor redefiniu as identidades das mensagens desta caixa de correio. Atualize esta caixa de correio.


manage-backend-duplicate-imap-header-response = Resposta de cabeçalho IMAP duplicada

manage-backend-this-message-isnt-from-this-pop3 = Esta mensagem não é desta conta POP3.

manage-backend-this-message-is-no-longer-on = Esta mensagem não está mais no servidor POP3.

manage-backend-a-download-failed = Um download falhou.

manage-backend-the-original-message-is-not-available = A mensagem original não está disponível offline.

manage-backend-message-no-longer-exists-on-the = A mensagem não existe mais no servidor

manage-backend-message-exceeds-the-download-limit = A mensagem excede o limite de download.

manage-backend-this-accounts-folders-arent-kept-on = As pastas desta conta não são guardadas no servidor.

manage-backend-message-belongs-to-another-account = A mensagem pertence a outra conta

manage-backend-gmail-deletes-mail-for-good-only = O Gmail exclui e-mails permanentemente somente a partir da lixeira e do spam. Mova-o primeiro para a lixeira.

manage-backend-only-trash-and-spam-can-be = Somente a lixeira e o spam podem ser esvaziados.

manage-backend-the-pop3-server-didnt-confirm-deleting = O servidor POP3 não confirmou a exclusão dos e-mails baixados; isso é verificado novamente na próxima vez.

manage-backend-the-folder-is-no-longer-on = A pasta “{ $folder }” não está mais no servidor.

manage-backend-this-server-doesnt-allow-new-labels = Este servidor não permite novas etiquetas em “{ $folder }”.

manage-backend-could-not-download-messages-from-their = Não foi possível baixar mensagens da caixa de correio delas. Atualize primeiro essa caixa de correio.

manage-backend-this-sender-offers-no-way-to = Este remetente não oferece forma de cancelar a assinatura.

manage-backend-sends-only-as-its-aliases-settings = { $email } envia somente como seus aliases (Ajustes → Encaminhamento). Escolha um alias em De.

manage-backend-autocrypt-reset-not-an-address = “{ $email }” não é um endereço de e-mail.

manage-backend-the-message-has-no-sender = A mensagem não tem remetente.

manage-backend-the-server-didnt-say-where-it = O servidor não informou onde arquivou a mensagem.

manage-backend-the-server-didnt-keep-the-uploaded = O servidor não guardou o rascunho enviado.

manage-backend-a-draft-on-the-server-is = Um rascunho no servidor está criptografado para um certificado que este dispositivo não tem.

manage-backend-a-draft-on-the-server-couldnt = Não foi possível descriptografar um rascunho no servidor.

manage-backend-a-draft-on-the-server-is-2 = Um rascunho no servidor está criptografado para uma chave que este dispositivo não tem.

manage-backend-open-this-message-first = Abra esta mensagem primeiro

manage-backend-attachment-not-found = Anexo não encontrado

manage-attachments-couldnt-read = Não foi possível ler o texto deste anexo

manage-backend-the-folder-no-longer-exists-on = A pasta “{ $name }” não existe mais no servidor.

manage-backend-the-account-it-was-shared-with = a conta com a qual foi compartilhada

manage-backend-make-folders = criar pastas

manage-backend-create = criar “{ $label }”

manage-backend-rename-the-folder = renomear a pasta

manage-backend-rename = renomear “{ $label }”

manage-backend-delete-the-folder = excluir a pasta

manage-backend-delete = excluir “{ $label }”

manage-backend-delete-messages = excluir mensagens

manage-backend-put-messages = colocar mensagens

manage-backend-move-messages-out = mover mensagens para fora

manage-backend-change-labels = alterar etiquetas

manage-backend-change-messages = alterar mensagens

manage-backend-remove-messages = remover mensagens

manage-backend-mark-messages-read = marcar mensagens como lidas

manage-backend-star-messages = marcar mensagens com estrela

manage-backend-a-copy-wasnt-saved-in-sent = Uma cópia não foi salva em Enviados: { $error }

manage-backend-a-copy-couldnt-be-saved-in = Ainda não foi possível salvar uma cópia em Enviados ({ $error }); o Picacho tentará novamente na próxima verificação de e-mails.

manage-backend-its-larger-than-the-server-keeps = ela é maior do que o servidor guarda ({ $kb } KB)

manage-backend-it-was-encrypted-to-keys-found = { $count ->
        [one] Ela foi criptografada para uma chave encontrada automaticamente para { $addresses }. Compare a impressão digital dela com o dono em Ajustes → Criptografia.
       *[other] Ela foi criptografada para chaves encontradas automaticamente para { $addresses }. Compare cada impressão digital com os donos delas em Ajustes → Criptografia.
    }

manage-backend-it-may-bounce-at = { $count ->
        [one] Ela pode ser devolvida em { $domains }: criptografia de ponta a ponta foi exigida, e esse domínio não publica política MTA-STS nem registros DANE para os servidores a exigirem.
       *[other] Ela pode ser devolvida em { $domains }: criptografia de ponta a ponta foi exigida, e esses domínios não publicam política MTA-STS nem registros DANE para os servidores a exigirem.
    }

manage-backend-cant-request-delivery-receipts = { $host } não consegue solicitar confirmações de entrega, então nenhuma foi pedida.

manage-background-its-account-was-removed = A conta dela foi removida.

manage-calendar-files-is-read-only = { $name } é somente leitura.

manage-calendar-files-too-large = { $path } é grande demais para ser uma agenda.

manage-calendar-files-no-events = Nenhum evento foi encontrado nesse arquivo.

manage-calendar-the-calendar-servers-password-is-missing = A senha do servidor de agenda está ausente. Configure-o novamente.

manage-calendar-no-calendar-server-is-set-up = Nenhum servidor de agenda configurado.

manage-calendar-this-jmap-server-doesnt-say-which = Este servidor JMAP não informa como quais dos seus endereços ele envia convites, então o Picacho continua enviando-os por e-mail.

manage-calendar-this-calendar-server-doesnt-send-invitations = Este servidor de agenda não envia convites por conta própria (ele não oferece calendar-auto-schedule), então o Picacho continua enviando-os por e-mail.

manage-calendar-only-jmap-accounts-keep-calendars-this = Somente contas JMAP guardam agendas dessa forma.

manage-calendar-the-account-your-calendars-come-from = A conta de onde vêm suas agendas foi removida. Configure uma agenda novamente.

manage-calendar-not-a-jmap-calendar = Não é uma agenda JMAP.

manage-calendar-give-the-calendar-a-name = Dê um nome à agenda.

manage-calendar-set-up-a-calendar-server-in = Configure primeiro um servidor de agenda em Ajustes → Agenda.

manage-calendar-this-task-is-no-longer-on = Esta tarefa não está mais na sua lista. Leia-a novamente.

manage-calendar-give-the-task-a-name = Dê um nome à tarefa.

manage-calendar-none-of-your-calendars-can-take = Nenhuma das suas agendas aceita novas tarefas.

manage-calendar-this-jmap-server-doesnt-keep-tasks = Este servidor JMAP não guarda tarefas.

manage-calendar-tasks = Tarefas

manage-calendar-add-someone-to-see-when-theyre = Adicione alguém para ver quando está livre.

manage-calendar-attach-files-to-events-on-a = Anexe arquivos a eventos em uma agenda CalDAV.

manage-calendar-this-event-is-no-longer-in = Este evento não está mais na sua agenda. Leia-o novamente.

manage-calendar-reminders-unreadable = Não foi possível ler os lembretes compartilhados pelos seus outros dispositivos.

manage-calendar-attachments-are-kept-on-caldav-calendars = Os anexos são guardados em agendas CalDAV.

manage-calendar-give-the-event-a-title = Dê um título ao evento.

manage-calendar-the-event-ends-before-it-starts = O evento termina antes de começar.

manage-calendar-none-of-your-calendars-can-take-2 = Nenhuma das suas agendas aceita novos eventos.

manage-calendar-this-message-has-no-invitation = Esta mensagem não tem convite.

manage-calendar-this-event-was-cancelled = Este evento foi cancelado.

manage-calendar-this-invitation-doesnt-say-who-to = Este convite não informa a quem responder.

manage-calendar-this-message-has-no-answer-to = Esta mensagem não tem resposta a um convite.

manage-calendar-this-message-isnt-an-answer-to = Esta mensagem não é uma resposta a um convite.

manage-calendar-the-answer-doesnt-say-who-its = A resposta não informa de quem é.

manage-calendar-this-answer-is-for-but-came = Esta resposta é para { $email }, mas veio de { $from }; ela não foi aplicada.

manage-calendar-the-event-this-answers-isnt-in = O evento que isto responde não está na sua agenda.

manage-calendar-isnt-a-guest-of-this-event = { $email } não é convidado deste evento.

manage-calendar-this-message-proposes-no-time = Esta mensagem não propõe horário.

manage-calendar-this-proposal-is-for-but-came = Esta proposta é para { $guest }, mas veio de { $from }.

manage-calendar-this-proposal-isnt-from-a-guest = Esta proposta, de { $from }, não é de um convidado do evento; ela não foi aplicada.

manage-calendar-the-event-this-proposal-is-for = O evento a que esta proposta se refere não está na sua agenda.

manage-calendar-the-proposal-doesnt-say-who-its = A proposta não informa de quem é.

manage-calendar-this-update-is-from-not-the = Esta atualização é de { $from }, não do organizador do evento { $email }; ela não foi aplicada.

manage-calendar-sender-isnt-vouched-for = O domínio de { $from } não garante esta mensagem (DMARC: { $result }), então ela pode ser de qualquer pessoa. Sua agenda não foi alterada.

manage-calendar-this-event-is-already-in-your-calendar = Este evento já está na sua agenda.

manage-calendar-this-update-would-replace-your-own = Esta atualização é para um evento seu, não um para o qual você foi convidado; ela não foi aplicada.

manage-calendar-this-update-is-older-than-the = Esta atualização é mais antiga que o evento na sua agenda; ela não foi aplicada.

manage-calendar-this-message-asks-for-no-event = Esta mensagem não pede nenhum evento.

manage-calendar-the-event-they-ask-about-isnt = O evento sobre o qual perguntam não está na sua agenda.

manage-calendar-isnt-a-guest-of-this-event-2 = { $from } não é convidado deste evento.

manage-calendar-this-message-adds-nothing = Esta mensagem não adiciona nada.

manage-calendar-the-event-this-adds-to-isnt = O evento ao qual isto se soma não está na sua agenda; peça-o ao organizador.

manage-calendar-this-addition-isnt-from-the-events = Esta adição não é do organizador do evento; ela não foi aplicada.

manage-calendar-this-cancellation-isnt-from-the-events = Este cancelamento não é do organizador do evento; ele não foi aplicado.

manage-calendar-this-event-is-no-longer-in-2 = Este evento não está mais na sua agenda.
manage-calendar-edits-that-calendar-is-no-longer-here = Essa agenda não está mais aqui. Leia suas agendas novamente.
manage-calendar-edits-that-calendar-cant-take-events = Essa agenda não aceita eventos.
manage-calendar-edits-this-is-the-only-calendar = Esta é a única agenda em que o evento está. Exclua o evento em vez disso.

manage-calendar-only-the-organizer-sends-the-invitations = Somente o organizador envia os convites.

manage-calendar-only-the-organizer-can-send-this = Somente o organizador pode enviar os convites deste evento.

manage-calendar-this-event-has-no-guests-to = Este evento não tem convidados a convidar.

manage-calendar-isnt-a-valid-address = “{ $to }” não é um endereço válido.

manage-calendar-the-answer-was-sent-but-the = A resposta foi enviada, mas a agenda não foi alterada: { $error }

manage-calendar-guest-answered = { $answer ->
        [accepted] { $who } aceitou { $event }.
        [declined] { $who } recusou { $event }.
        [tentative] { $who } talvez vá a { $event }.
       *[other] { $who } respondeu a { $event }.
    }

manage-calendar-invited-you = { $who } convidou você para { $event }.

manage-calendar-someone-invited-you = Alguém convidou você para { $event }.

manage-calendar-was-cancelled = { $event } foi cancelado.

manage-composing-later-today = Mais tarde hoje

manage-composing-tomorrow-morning = Amanhã de manhã

manage-composing-tomorrow-afternoon = Amanhã à tarde

manage-composing-monday-morning = Segunda-feira de manhã

manage-composing-this-evening = Hoje à noite

manage-composing-tomorrow = Amanhã

manage-composing-this-weekend = Neste fim de semana

manage-composing-next-week = Semana que vem

manage-composing-today-at = hoje às { $time }

manage-composing-tomorrow-at = amanhã às { $time }

manage-composing-at = { $day } às { $time }

manage-composing-later = mais tarde

manage-custom-headers-name-missing = Um cabeçalho personalizado precisa de um nome antes dos dois-pontos.

manage-custom-headers-name-invalid = “{ $name }” não é um nome de cabeçalho: use letras, dígitos e hifens, sem espaços.

manage-custom-headers-name-not-x = “{ $name }” não é um cabeçalho personalizado: os cabeçalhos personalizados começam com “X-”.

manage-custom-headers-name-reserved = “{ $name }” é um cabeçalho que o próprio Picacho define.

manage-custom-headers-name-twice = “{ $name }” aparece mais de uma vez.

manage-custom-headers-value-control = O valor de “{ $name }” não pode ter quebras de linha nem tabulações.

manage-custom-headers-value-too-long = O valor de “{ $name }” tem mais de { $limit } caracteres.

manage-custom-headers-too-many = Uma mensagem pode ter no máximo { $limit } cabeçalhos personalizados.

manage-custom-headers-line-without-colon = “{ $line }” precisa de dois-pontos entre o nome do cabeçalho e o valor dele.

manage-connection-this-connection-cant-send-messages-that = Esta conexão não consegue enviar mensagens dessa forma.

manage-connection-the-server-cant-authorize-urls-no = O servidor não consegue autorizar URLs (sem URLAUTH).

manage-connection-this-build-cant-read-the-servers = Esta versão não consegue ler as autorizações de URL do servidor.

manage-connection-the-server-didnt-authorize-the-url = O servidor não autorizou a URL.

manage-connection-the-server-has-no-folder-and = O servidor não tem pasta { $label } e não criou uma.

manage-connection-this-account-doesnt-have-permission-to = Esta conta não tem permissão para { $what } em “{ $label }” (o servidor dá a ela “{ $rights }”, sem “{ $missing }”). Pergunte ao dono ou administrador da caixa de correio.

manage-connection-can-only-be-read-on-the = “{ $folder }” só pode ser lida no servidor, então o Picacho não consegue { $what } lá. Outro app de e-mail ou os ajustes do servidor podem estar retendo-a.

manage-connection-other-messages-in-this-folder-are = Outras mensagens desta pasta já estão marcadas para exclusão, e este servidor não consegue remover apenas algumas (sem UIDPLUS). Remova ou desmarque-as primeiro em outro app de e-mail.

manage-connection-cached-message-identity-is-invalid-refresh = A identidade da mensagem em cache é inválida. Atualize esta caixa de correio.

manage-connection-the-server-reset-this-mailboxs-message = O servidor redefiniu as identidades das mensagens desta caixa de correio. Atualize antes de abrir ou alterar esta mensagem.

manage-connection-the-mailbox-is-full-the-servers = A caixa de correio está cheia: a cota de armazenamento do servidor acabou. Exclua ou arquive e-mails para liberar espaço.

manage-connection-remove-messages = remover mensagens

manage-connection-message-from-your-mail-server = Mensagem do seu servidor de e-mail

manage-contacts-the-contacts-servers-password-is-missing = A senha do servidor de contatos está ausente. Configure-o novamente.

manage-contacts-only-jmap-accounts-keep-contacts-this = Somente contas JMAP guardam contatos dessa forma.

manage-contacts-the-account-your-contacts-come-from = A conta de onde vêm seus contatos foi removida. Configure os contatos novamente.

manage-contacts-give-the-address-book-a-name = Dê um nome à lista de contatos.

manage-contacts-set-up-a-contacts-server-in = Configure primeiro um servidor de contatos em Ajustes → Contatos.

manage-contacts-no-contacts-server-is-set-up = Nenhum servidor de contatos configurado.

manage-contacts-this-servers-contacts-are-all-read = Todos os contatos deste servidor já foram lidos.

manage-contacts-google-directory-workspace-only = Somente uma conta do Google Workspace tem um diretório para buscar; os contatos de uma conta pessoal do Google já foram todos lidos.

manage-contacts-not-a-jmap-address-book = Não é uma lista de contatos JMAP.

manage-contacts-give-the-contact-a-name-or = Dê ao contato um nome ou um endereço de e-mail.

manage-contacts-isnt-a-valid-email-address = “{ $email }” não é um endereço de e-mail válido.

manage-contacts-is-too-large-to-be-an = { $path } é grande demais para ser uma lista de contatos.

manage-contacts-no-contacts-were-found-in-that = Nenhum contato foi encontrado nesse arquivo.

manage-contacts-merge-choose-two-or-more = Escolha dois ou mais contatos para mesclar.

manage-crl-files-that-isnt-a-certificate-revocation-list = Essa não é uma lista de revogação de certificados (.crl ou .pem).

manage-crl-files-theres-no-such-revocation-list = Não existe essa lista de revogação.

manage-crl-files-its-issuers-certificate-isnt-here = { $who }: o certificado do emissor dele não está aqui

manage-crl-files-revoked-s-certificate-has-been-revoked = Revogado: o certificado de { $who } foi revogado.

manage-crl-files-revocation-couldnt-be-checked = Não foi possível verificar a revogação ({ $reasons }).

manage-crl-files-not-revoked-checked-with-the-certificates = Não revogado: verificado com o emissor do certificado.

manage-crl-files-no-revocation-published = A revogação não é verificada para { $who }: o certificado informa que o emissor não a publica.

manage-crypto-these-key-settings-are-not-allowed = Estes ajustes de chave não são permitidos.

manage-crypto-the-password-slot-has-no-key = O compartimento de senha não tem ajustes de chave.

manage-crypto-bad-salt = Salt inválido.

manage-crypto-check-the-recovery-key-it-has = Verifique a chave de recuperação. Ela tem 56 letras e números.

manage-crypto-a-mail-key-could-not-be = Não foi possível ler uma chave de e-mail.

manage-crypto-a-mail-keys-public-half-could = Não foi possível ler a metade pública de uma chave de e-mail.

manage-crypto-a-mail-key-does-not-match = Uma chave de e-mail não corresponde à chave pública dela.

manage-crypto-this-message-is-too-large-to = Esta mensagem é grande demais para abrir.

manage-crypto-this-mail-is-encrypted-enter-your = Este e-mail está criptografado. Informe sua senha da Pinal para lê-lo neste dispositivo.

manage-crypto-that-does-not-unlock-your-mail = Isso não desbloqueia seus e-mails. Se você alterou sua senha da Pinal recentemente, use a senha anterior ou a chave de recuperação.

manage-dav-accounts-the-mail-account-your-calendars-or = A conta de e-mail que suas agendas ou contatos usam foi removida. Escolha outra em Ajustes.

manage-dav-accounts-this-accounts-provider-doesnt-offer-calendars = O provedor desta conta não oferece agendas a outros apps.

manage-dav-accounts-this-accounts-provider-doesnt-offer-contacts = O provedor desta conta não oferece contatos a outros apps.

manage-dav-accounts-this-accounts-address-has-no-domain = O endereço desta conta não tem domínio pelo qual encontrar um servidor.

manage-detach-this-message-has-no-attachments = Esta mensagem não tem anexos.
manage-detach-inside-a-language-version = Não é possível remover arquivos dentro de um idioma da mensagem.

manage-detach-message-changed = A mensagem mudou. Abra-a novamente e escolha os arquivos outra vez.

manage-detach-saved-copy-differs = A cópia salva não corresponde ao anexo.

manage-saving-file-appeared = “{ $path }” não existia quando você o escolheu, e agora existe. Escolha outro nome.

manage-saving-file-changed = “{ $path }” mudou desde que você escolheu substituí-lo. Escolha outro nome.

manage-detach-the-copy-wasnt-kept-whole = A cópia sem anexos não foi mantida inteira, então nada foi removido.

manage-detach-the-copy-is-left-beside = Uma cópia sem anexos foi adicionada, mas não está completa. O original fica; exclua a cópia você mesmo.

manage-detach-copy-differs = A cópia no servidor não é o que foi enviado.

manage-detach-copy-not-found = A cópia sem anexos não foi encontrada no servidor, então o original fica.

manage-detach-service-wouldnt-keep-it-whole = { $service } não manteria esta mensagem inteira sem os anexos, então eles não podem ser removidos.

manage-detach-move-it-out-of-trash = Tire esta mensagem da lixeira para remover os anexos.

manage-detach-drafts-attachments-are-changed-in-the = Os anexos de um rascunho são alterados no editor. Abra o rascunho para removê-los.

manage-detach-this-message-is-too-large-to = Esta mensagem é grande demais (mais de 200 MB) para o Picacho reescrevê-la sem os anexos.

manage-detach-attachments-cant-be-removed-from-encrypted = Anexos não podem ser removidos de uma mensagem criptografada: eles estão lacrados dentro da criptografia, e retirá-los exigiria manter a mensagem descriptografada.

manage-detach-choose-a-folder-for-several-attachments = Escolha uma pasta para separar vários anexos.

manage-detach-the-folder-isnt-there = A pasta escolhida não existe mais. Escolha outra.

manage-detach-couldnt-save-nothing-was-removed = Não foi possível salvar “{ $name }”, então nada foi removido da mensagem.

manage-detach-remove-attachments = remover anexos

manage-detach-the-server-kept-the-original-message = O servidor manteve a mensagem original em vez da cópia sem anexos, então nada foi removido.

manage-detach-the-copy-without-attachments-was-added = A cópia sem anexos foi adicionada, mas não foi possível remover o original: os dois estão no servidor agora. Exclua o original você mesmo.

manage-detach-this-message-isnt-from-this-account = Esta mensagem não é desta conta. Verifique a conta e tente de novo.

manage-extras-the-sender-didnt-ask-for-a = O remetente não pediu confirmação de leitura.

manage-extras-the-read-receipts-address-isnt-valid = O endereço “{ $to }” da confirmação de leitura não é válido.

manage-extras-message-belongs-to-another-account = A mensagem pertence a outra conta

manage-extras-this-account-has-no-domain = O endereço desta conta não tem domínio.

manage-extras-this-message-is-too-large-to = Esta mensagem é grande demais para ser encaminhada inteira. Encaminhe-a em linha, com os anexos.
manage-extras-this-message-couldnt-be-decrypted-to = Não foi possível descriptografar esta mensagem, então ela não pode ser editada como nova mensagem.

manage-extras-this-mail-service-doesnt-offer-server = Este serviço de e-mail não oferece filtros de servidor (ManageSieve).

manage-extras-this-server-runs-no-sieve-scripts = Os filtros desta conta não são scripts Sieve, então não podem ser escritos à mão.

manage-extras-only-imap-mailboxes-have-access-lists = Somente caixas de correio IMAP têm listas de acesso aqui.

manage-extras-this-server-doesnt-share-mailboxes-no = Este servidor não compartilha caixas de correio (sem ACL).

manage-mailbox-acl-name-someone = Digite o nome da pessoa ou grupo com quem compartilhar.

manage-mailbox-acl-name-too-long = Esse nome é longo demais (no máximo { $most } caracteres).

manage-mailbox-acl-name-has-control-characters = Esse nome tem caracteres que não podem ser enviados ao servidor.

manage-mailbox-acl-not-a-server-folder = Esta caixa de correio não é uma pasta no servidor, então não pode ser compartilhada.

manage-forwarding-proton-aliases-use-the-accounts-sign-in = Os aliases do Proton (aliases de ocultar e-mail, guardados no Proton Pass) usam o login da própria conta Proton: sem chave de API.

manage-forwarding-proton-address = Endereço Proton

manage-forwarding-premium-address = Endereço premium

manage-forwarding-external-address = Endereço externo

manage-forwarding-proton-aliases-need-a-proton-account = { $email } não está conectado diretamente ao Proton, então os aliases Proton dele não podem ser listados aqui.

manage-forwarding-reading-the-aliass-activity-failed = Falha ao ler a atividade do alias

manage-forwarding-is-turned-off-at-turn-it = { $email } está desativado em { $label }. Ative-o nos ajustes de Encaminhamento, ou escolha outro endereço em De.

manage-forwarding-is-not-an-email-address = { $alias } não é um endereço de e-mail

manage-forwarding-is-not-an-email-address-2 = { $recipient } não é um endereço de e-mail

manage-forwarding-mailboxes = Caixas de correio

manage-forwarding-recipients = Destinatários

manage-forwarding-make-an-api-key-in-simplelogin = Crie uma chave de API no SimpleLogin em API Keys.

manage-forwarding-make-an-api-access-token-in = Crie um token de acesso de API no addy.io em Settings, API.

manage-forwarding-copy-the-api-key-from-the = Copie a chave de API do final dos ajustes do Firefox Relay.

manage-forwarding-your-domain = Seu domínio

manage-forwarding-your-subdomain = Seu subdomínio

manage-forwarding-premium = Premium

manage-forwarding-free = Gratuito

manage-forwarding-random-words = Palavras aleatórias

manage-forwarding-random-characters = Caracteres aleatórios

manage-forwarding-no-longer-exists-at = { $email } não existe mais em { $service }.

manage-forwarding-is-no-longer-an-alias-picacho = { $email } não é mais um alias como o qual o Picacho pode enviar.

manage-jmap-this-account-has-no-folder = Esta conta não tem pasta { $label }.

manage-jmap-the-folder-no-longer-exists-on = A pasta “{ $name }” não existe mais no servidor.

manage-jmap-mail-cant-be-moved-to = Não é possível mover e-mails para { $label }.

manage-jmap-only-jmap-accounts-are-shared-this = Somente contas JMAP são compartilhadas dessa forma.

manage-jmap-only-a-jmap-accounts-own-sign = Somente o login próprio de uma conta JMAP tem contas compartilhadas com ele.

manage-jmap-this-shared-account-is-already-added = Esta conta compartilhada já foi adicionada.

manage-jmap-this-message-isnt-from-this-jmap = Esta mensagem não é desta conta JMAP.

manage-jmap-add-at-least-one-recipient = Adicione pelo menos um destinatário.

manage-jmap-the-server-has-no-sending-identity = O servidor não tem identidade de envio para { $from }. Adicione-a nos ajustes do seu serviço de e-mail.

manage-jmap-the-message-has-no-sender = A mensagem não tem remetente.

manage-jmap-the-message-went-to-its-other = A mensagem foi para os outros destinatários, mas não para { $address }.

manage-jmap-only-jmap-servers-hold-messages-this = Somente servidores JMAP guardam mensagens dessa forma.

manage-jmap-only-jmap-servers-keep-threads = Somente servidores JMAP guardam conversas.

manage-jmap-only-jmap-servers-report-this = Somente servidores JMAP informam isto.

manage-jmap-only-jmap-servers-keep-identities = Somente servidores JMAP guardam identidades.

manage-jmap-this-message-has-no-conversation-on = Esta mensagem não tem conversa no servidor.

manage-jmap-only-jmap-accounts-copy-between-themselves = Somente contas JMAP copiam entre si no servidor.

manage-jmap-these-accounts-dont-share-a-sign = Estas contas não compartilham um login, então o servidor não consegue copiar entre elas.

manage-jmap-the-account-to-copy-from-isnt = A conta de origem da cópia não é conhecida.

manage-jmap-attachment-not-found = Anexo não encontrado

manage-jmap-enter-a-folder-name-without = Informe um nome de pasta sem “/”.

manage-jmap-only-jmap-folders-are-moved-this = Somente pastas JMAP e do Tuta são movidas dessa forma.

manage-jmap-a-folder-cant-go-inside-itself = Uma pasta não pode ir para dentro de si mesma.

manage-jmap-you-may-not-make-folders-inside = Você não pode criar pastas dentro de “{ $folder }”.

manage-jmap-only-jmap-folders-are-subscribed-to = Somente pastas IMAP e JMAP são assinadas dessa forma.

manage-jmap-only-jmap-folders-are-listed-this = Somente pastas IMAP e JMAP são listadas dessa forma.

manage-jmap-this-jmap-server-has-no-server = Este servidor JMAP não tem filtros de servidor, somente uma resposta de ausência.

manage-jmap-this-jmap-server-doesnt-offer-server = Este servidor JMAP não oferece filtros de servidor (JMAP for Sieve Scripts).

manage-large-invalid-download-folder = Pasta de download inválida

manage-large-this-message-is-larger-than-picacho = Esta mensagem é maior do que o Picacho baixa inteira.

manage-large-message-no-longer-exists-on-the = A mensagem não existe mais no servidor

manage-large-this-attachment-is-larger-than-picacho = Este anexo é maior do que o Picacho baixa (1 GB).

manage-large-invalid-imap-section = Seção IMAP inválida

manage-large-the-message-no-longer-exists-on = A mensagem não existe mais no servidor

manage-large-this-attachment-is-too-large = Este anexo é grande demais.

manage-large-the-attachments-encoding-is-damaged = A codificação do anexo está danificada

manage-local-ai-the-downloaded-model-isnt-the-published = O modelo baixado não é o publicado, então não foi instalado.

manage-local-ai-the-isnt-published-yet-and-isnt = O { $model } ainda não foi publicado, e { $path } não está lá para instalá-lo (treine-o com models/{ $id }/train.py)

manage-local-ai-isnt-installed = { $label } não está instalado.

manage-local-ai-the-model-has-no-threshold = O modelo não tem limiar

manage-local-ai-couldnt-delete = Não foi possível excluir { $path }

manage-local-ai-couldnt-delete-2 = Não foi possível excluir { $dir }

manage-local-ai-the-model-wont-load = O { $model } não carrega: o arquivo não é um modelo que o Picacho executa. Exclua-o e baixe-o novamente.

manage-local-ai-replies-the-reply-model-has-outputs-but = O modelo de respostas tem { $classes } saídas, mas são esperadas { $count } respostas

manage-local-ai-categories-the-model-has-outputs-but = O modelo de categorias da caixa de entrada tem { $classes } saídas, mas são esperadas { $count } categorias

manage-local-ai-runtime-couldnt-read = Não foi possível ler { $path }

manage-local-ai-runtime-not-a-picacho-model = Não é um modelo do Picacho

manage-local-ai-runtime-the-models-dimensions-are-out-of = As dimensões do modelo estão fora do intervalo

manage-local-ai-runtime-the-model-file-is-incomplete = O arquivo do modelo está incompleto

manage-local-ai-runtime-the-model-has-invalid-weights = O modelo tem pesos inválidos

manage-local-ai-runtime-not-a-picacho-tagger-model = Não é um modelo de classificador do Picacho

manage-model-enter-a-valid-email-address = Informe um endereço de e-mail válido.

manage-model-enter-a-name-without-line-breaks = Informe um nome sem quebras de linha.

manage-model-enter-a-valid-reply-to-address = Informe um endereço Responder para válido.

manage-model-enter-valid-automatic-cc-addresses = Informe até 20 endereços de Cc automático válidos, separados por vírgulas.

manage-model-enter-valid-automatic-bcc-addresses = Informe até 20 endereços de Cco automático válidos, separados por vírgulas.

manage-model-enter-a-valid-outgoing-server-hostname = Informe um nome de host de servidor de saída válido.

manage-model-ports-must-be-between-1-and = As portas devem estar entre 1 e 65535.

manage-model-enter-a-sign-in-name-without = Informe um nome de login sem quebras de linha.

manage-model-enter-valid-incoming-and-smtp-server = Informe nomes de host válidos para os servidores de entrada e SMTP.

manage-model-browser-sign-in-isnt-set-up = O login pelo navegador não está configurado para { $label } nesta versão.

manage-model-oauth-is-available-for-pinal-mail = O OAuth está disponível para o Pinal Mail, Gmail, Outlook, servidores JMAP e servidores IMAP, POP3 e Exchange com o login de uma organização.

manage-model-single-sign-on-needs-browser-sign = O login único exige login pelo navegador.

manage-model-the-gmail-api-and-microsoft-graph = A API do Gmail e o Microsoft Graph são para contas Gmail e Outlook com login pelo navegador.

manage-model-single-sign-on-is-for-imap = O login único é para contas IMAP, POP3 e Exchange Server.

manage-model-enter-the-exchange-server-to-sign-in = Informe o servidor Exchange para entrar com sua organização: o login é para esse servidor.

manage-model-choose-kerberos-or-single-sign-on = Escolha Kerberos ou login único, não ambos.

manage-model-enter-the-sign-in-services-address = Informe o endereço do serviço de login (a URL do emissor).

manage-model-the-sign-in-services-address-must = O endereço do serviço de login deve começar com https://.

manage-model-the-sign-in-scopes-cant-contain = Os escopos de login não podem conter quebras de linha.

manage-model-starttls-is-only-used-for-imap = O STARTTLS só é usado para IMAP e POP3.

manage-model-the-sign-in-name-cant-contain = O nome de login não pode conter quebras de linha.

manage-model-kerberos-sign-in-is-for-imap = O login por Kerberos é para contas IMAP e POP3.

manage-model-kerberos-sign-in-isnt-available-on = O login por Kerberos não está disponível em telefones e tablets.

manage-model-basic-sign-in-is-for-exchange = O login Basic é para contas Exchange que entram com senha.

manage-model-other = Outro

manage-model-api-token = Token de API

manage-model-app-password = senha de app

manage-model-app-password-2 = Senha de app

manage-model-app-specific-password = Senha específica de app

manage-model-bridge-password = Senha do Bridge

manage-model-proton-password = Senha do Proton

manage-model-password = Senha

manage-model-this-copy-of-picacho-was-built = Esta cópia do Picacho foi criada sem login do Google, então uma senha de app é a única forma de conectar o Gmail.

manage-model-this-copy-of-picacho-was-built-2 = Esta cópia do Picacho foi criada sem login da Microsoft, então uma senha de app é a única forma de conectar o Outlook.

manage-model-turn-on-2-step-verification-in = Ative a verificação em duas etapas na sua Conta do Google, depois crie uma senha de app e cole-a aqui. Os espaços são ignorados.

manage-model-icloud-needs-an-app-specific-password = O iCloud exige uma senha específica de app, criada na sua Conta Apple.

manage-model-picacho-talks-to-fastmail-over-jmap = O Picacho se comunica com o Fastmail por JMAP. Crie um token de API com acesso ao e-mail (e ao envio e aos filtros, para usá-los aqui) e cole-o aqui.

manage-model-turn-on-imap-in-zoho-mail = Ative o IMAP nos ajustes do Zoho Mail e depois crie uma senha de app.

manage-model-open-proton-mail-bridge-choose-your = Abra o Proton Mail Bridge, escolha sua conta e copie a senha da caixa de correio dela. O Bridge deve estar em execução, com o certificado dele confiável.

manage-model-picacho-signs-in-to-proton-directly = O Picacho entra no Proton diretamente; o Proton Mail Bridge não é necessário. Os e-mails são descriptografados neste dispositivo com suas chaves, que nunca saem dele.

manage-model-turn-on-two-step-verification-in = Ative a verificação em duas etapas na sua conta Microsoft, depois crie uma senha de app e cole-a aqui. Contas de trabalho e escola só podem usar uma se o administrador permitir.

manage-model-inbox = Caixa de entrada

manage-model-starred = Com estrela

manage-model-sent = Enviados

manage-model-drafts = Rascunhos

manage-model-archive = Arquivo

manage-model-spam = Spam

manage-model-trash = Lixeira

manage-model-folder = Pasta

manage-model-all-mail = Todos os e-mails

manage-openpgp-the-openpgp-keyring-couldnt-be-read = Não foi possível ler o chaveiro OpenPGP.

manage-openpgp-paste-or-choose-an-armored-openpgp = Cole ou escolha uma chave OpenPGP blindada.

manage-openpgp-that-secret-key-couldnt-be-read = Não foi possível ler essa chave secreta.

manage-openpgp-that-keys-signatures-dont-check-out = As assinaturas dessa chave não conferem.

manage-openpgp-that-public-key-couldnt-be-read = Não foi possível ler essa chave pública.

manage-openpgp-no-openpgp-keys-were-found-keys = Nenhuma chave OpenPGP foi encontrada. As chaves começam com -----BEGIN PGP PUBLIC KEY BLOCK----- ou -----BEGIN PGP PRIVATE KEY BLOCK-----.

manage-openpgp-no-usable-key-for-was-found = Nenhuma chave utilizável para { $email } foi encontrada.

manage-openpgp-paste-the-whole-fingerprint = Cole a impressão digital inteira ({ $count } caracteres); um ID de chave curto pode ser falsificado.

manage-openpgp-that-fingerprint-doesnt-match-this-key = Essa impressão digital não corresponde a esta chave. Não use a chave até saber por quê: ela pode não ser da pessoa.

manage-openpgp-this-key-has-a-passphrase-enter = Esta chave tem uma senha. Informe-a para importar a chave.

manage-openpgp-the-passphrase-is-wrong = A senha está incorreta.

manage-openpgp-the-key-couldnt-be-unlocked = Não foi possível desbloquear a chave.

manage-openpgp-a-subkey-couldnt-be-unlocked = Não foi possível desbloquear uma subchave.

manage-openpgp-theres-no-openpgp-key-of-yours = Não há chave OpenPGP sua para { $from }. Importe uma em Ajustes → Criptografia, ou desative Assinar.

manage-openpgp-v5-keys-dont-sign = Só o GnuPG poderia verificar uma assinatura da sua chave de versão 5. Desative Assinar ou use outra chave.

manage-openpgp-v5-keys-arent-changed = O Picacho não consegue alterar chaves de versão 5. Use o GnuPG.

manage-openpgp-v5-keys-arent-published = Chaves de versão 5 não são publicadas: poucos apps além do GnuPG as leem.

manage-openpgp-key-version-unsupported = O Picacho não consegue ler chaves de versão { $version }.

manage-openpgp-key-algorithm-unsupported = O Picacho não consegue usar esta chave: { $algorithm } não tem suporte.

manage-openpgp-your-key-doesnt-sign = Sua chave OpenPGP { $key } não serve para assinar. Crie ou importe outra em Ajustes → Criptografia, ou desative Assinar.

manage-openpgp-theres-no-openpgp-key-for-import = Não há chave OpenPGP para { $addresses }. Importe a deles em Ajustes → Criptografia, ou desative Criptografar.

manage-openpgp-cant-be-encrypted = Não é possível criptografar: { $reasons }.

manage-openpgp-your-key-cant-be-encrypted-to = Não é possível criptografar para a sua própria chave OpenPGP de { $email }, então você não conseguiria ler a cópia em Enviados. Renove-a ou crie outra em Ajustes → Criptografia, ou desative Criptografar.

manage-openpgp-inline-pgp-sends-plain-text-only = O PGP em linha envia somente texto simples. Desative a formatação, ou mude para PGP/MIME.

manage-openpgp-enter-the-address-the-key-is = Informe o endereço para o qual a chave é.

manage-openpgp-the-key-couldnt-be-made = Não foi possível criar a chave.

manage-openpgp-this-isnt-an-autocrypt-setup-message = Esta não é uma Mensagem de configuração do Autocrypt.

manage-openpgp-enter-the-setup-codes-36-digits = Informe os 36 dígitos do código de configuração.

manage-openpgp-the-setup-message-cant-be-read = Não é possível ler a mensagem de configuração.

manage-openpgp-that-setup-code-doesnt-open-it = Esse código de configuração não a abre.

manage-openpgp-warning-the-sender-inside-the-message = Aviso: o remetente dentro da mensagem ({ $protected }) não é o remetente mostrado ({ $outer }), e nenhuma assinatura comprova isso

manage-openpgp-not-signed = Não assinada

manage-openpgp-files-not-signed = Aviso: a assinatura não cobre estes arquivos, que qualquer pessoa poderia ter adicionado: { $files }

manage-openpgp-files-not-encrypted = Aviso: estes arquivos não foram criptografados com a mensagem, e qualquer pessoa poderia tê-los adicionado: { $files }

manage-openpgp-an-unnamed-file = um arquivo sem nome

manage-openpgp-signed-by = Assinada por { $who }

manage-openpgp-signed-by-who-isnt-the-sender = Assinada por { $who }, que não é o remetente mostrado

manage-openpgp-signed-by-unconfirmed-key = Assinada por { $who }, com uma chave que só veio nos e-mails da pessoa e não foi verificada

manage-openpgp-signed-by-a-key-you-havent = Assinada, por uma chave que você não importou

manage-openpgp-the-signature-doesnt-match-the-message = A assinatura não corresponde: a mensagem pode ter sido alterada

manage-openpgp-keys-the-revocation-couldnt-be-made = Não foi possível criar a revogação.

manage-openpgp-keys-a-self-signature-on-the-key = Não é possível ler uma autoassinatura na chave.

manage-openpgp-keys-choose-a-time-between-a-second = Escolha um prazo entre um segundo e 136 anos após a criação da chave.

manage-openpgp-keys-the-key-couldnt-be-re-signed = Não foi possível assinar a chave novamente.

manage-openpgp-keys-this-key-has-no-self-signature = Esta chave não tem autoassinatura na qual definir a validade.

manage-openpgp-keys-that-isnt-one-of-your-keys = Essa não é uma das suas chaves.

manage-organize-from = De

manage-organize-to-or-cc = Para ou Cc

manage-organize-subject = Assunto

manage-organize-anywhere = Em qualquer lugar

manage-organize-mark-as-read = Marcar como lida

manage-organize-star = Estrela

manage-organize-archive = Arquivar

manage-organize-move-to-spam = Mover para spam

manage-organize-move-to-trash = Mover para a lixeira

manage-organize-move-to = Mover para “{ $folder }”

manage-organize-label = Etiquetar “{ $label }”

manage-parcels-order = Pedido { $order }

manage-parcels-ordered = Pedido feito

manage-parcels-shipped = Enviada

manage-parcels-in-transit = Em trânsito

manage-parcels-out-for-delivery = Saiu para entrega

manage-parcels-ready-for-pickup = Pronta para retirada

manage-parcels-delivered = Entregue

manage-parcels-delayed-or-a-problem = Atrasada ou com problema

manage-parcels-returned = Devolvida

manage-parcels-cancelled = Cancelada

manage-parcels-summary-probably-delivered = Provavelmente entregue

manage-proton-the-proton-account-its-aliases-come = A conta Proton de onde vêm estes aliases não está mais no Picacho.

manage-proton-choose-one-of-the-accounts-folders = Escolha uma das pastas da conta.

manage-proton-the-folder-no-longer-exists-at = A pasta “{ $name }” não existe mais no Proton.

manage-proton-enter-your-proton-password = Informe sua senha do Proton.

manage-proton-sign-in-cancelled = Login cancelado.

manage-proton-this-sign-in-has-ended-start = Este login terminou. Comece novamente com sua senha.

manage-proton-that-proton-account-doesnt-have-sign = Essa conta Proton não tem { $email }. Entre na conta à qual ele pertence.

manage-proton-is-already-added = { $email } já foi adicionado.

manage-proton-this-message-isnt-from-proton = Esta mensagem não é do Proton.

manage-proton-message-exceeds-the-download-limit = A mensagem excede o limite de download.

manage-proton-proton-doesnt-move-mail-to = O Proton não move e-mails para { $label }.

manage-proton-a-draft-at-proton-is-too = Um rascunho no Proton é grande demais para abrir aqui.

manage-proton-add-at-least-one-recipient = Adicione pelo menos um destinatário.

manage-remote-search-pop3-servers-cant-search-only-mail = Servidores POP3 não conseguem buscar; somente os e-mails deste dispositivo são buscados.

manage-remote-search-drafts-are-searched-on-this-computer = Os rascunhos são buscados neste dispositivo.

manage-remote-search-type-something-to-search-for = Digite algo para buscar.

manage-smime-the-s-mime-certificates-couldnt-be = Não foi possível ler os certificados S/MIME.

manage-smime-that-isnt-a-pkcs-12-file = Esse não é um arquivo PKCS#12 (.p12 ou .pfx).

manage-smime-the-password-is-wrong-or-the = A senha está incorreta, ou o arquivo está danificado.

manage-smime-the-file-has-no-certificate = O arquivo não tem certificado.

manage-smime-the-file-has-no-private-key = O arquivo não tem chave privada.

manage-smime-the-files-key-doesnt-belong-to = A chave do arquivo não pertence ao certificado dele.

manage-smime-the-certificate-names-no-email-address = O certificado não informa endereço de e-mail.

manage-smime-that-isnt-a-certificate-pem-crt = Isso não é um certificado (.pem, .crt ou .cer).

manage-smime-theres-no-s-mime-certificate-of = Não há certificado S/MIME seu para { $from }. Importe um em Ajustes → Criptografia, ou desative Assinar.

manage-smime-theres-no-s-mime-certificate-for = Não há certificado S/MIME para { $addresses }. Eles precisam enviar antes um e-mail assinado, ou você pode importar o deles em Ajustes → Criptografia.

manage-smime-the-message-couldnt-be-encrypted-with = Não foi possível criptografar a mensagem com S/MIME.

manage-smime-a-revocation-lists-path-cant-be = Não é possível ler o caminho de uma lista de revogação: { $file }

manage-smime-isnt-a-revocation-list-pem = { $file } não é uma lista de revogação (PEM).

manage-smime-the-signers-certificate-names-no-address = O certificado do signatário não informa endereço.

manage-smime-not-signed = Não assinada

manage-smime-signed-by-s-mime = Assinada por { $who } (S/MIME)

manage-smime-signed-by-s-mime-with-a = Assinada por { $who } (S/MIME), com um certificado que nenhuma autoridade confiável garante

manage-smime-signed-by-s-mime-weak-key = Assinada por { $who } (S/MIME), com uma chave curta demais para ser confiável

manage-smime-signed-by-s-mime-on-behalf = Assinada por { $who } (S/MIME), que a enviou em nome do remetente mostrado

manage-smime-signed-by-s-mime-on-behalf-untrusted = Assinada por { $who } (S/MIME), que a enviou em nome do remetente mostrado, com um certificado que nenhuma autoridade confiável garante

manage-smime-signed-by-s-mime-who-isnt = Assinada por { $who } (S/MIME), que não é o remetente mostrado

manage-smime-signed-by-s-mime-whose-certificate = Assinada por { $who } (S/MIME), cujo certificado foi revogado

manage-smime-signed-with-s-mime-by-a = Assinada com S/MIME, por um certificado que a mensagem não inclui: não foi possível verificar

manage-smime-the-s-mime-signature-doesnt-match = A assinatura S/MIME não corresponde: a mensagem pode ter sido alterada

manage-smime-an-unknown-signer = um signatário desconhecido

manage-smime-revocation-isnt-a-valid-address = { $url } não é um endereço válido.

manage-smime-revocation-revocation-is-fetched-over-http-only = A revogação é buscada somente por HTTP, não por { $scheme }.

manage-smime-revocation-names-no-server = { $url } não indica servidor.

manage-smime-revocation-is-on-a-local-network = { $url } está em uma rede local.

manage-smime-revocation-the-revocation-servers-answer-is-too = A resposta do servidor de revogação é grande demais.

manage-smime-revocation-answered = { $url } respondeu { $status }.

manage-smime-revocation-couldnt-fetch = Não foi possível buscar { $url }.

manage-smime-revocation-couldnt-ask = Não foi possível consultar { $url }.

manage-smime-revocation-the-revocation-servers-answer-isnt-a = A resposta do servidor de revogação não é uma lista de revogação.

manage-smime-revocation-its-certificate-names-no-revocation-list = O certificado dele não indica lista de revogação.

manage-smime-revocation-its-revocation-list-hasnt-been-fetched = A lista de revogação dele não foi buscada.

manage-smime-revocation-no-revocation-list-could-be-fetched = Nenhuma lista de revogação pôde ser buscada.

manage-smime-revocation-gave-a-list-its-issuer-didnt = { $url } forneceu uma lista que o emissor não assinou, ou uma desatualizada.

manage-smime-revocation-list-doesnt-apply = { $url } forneceu uma lista que não cobre este certificado: { $why }

manage-smime-revocation-list-unreadable = não pôde ser lida

manage-smime-revocation-list-indirect = é emitida em nome de outra autoridade

manage-smime-revocation-list-delta = lista apenas alterações desde outra lista

manage-smime-revocation-list-unsupported = tem um limite que o Picacho não entende

manage-smime-revocation-list-for-other-certificates = é para outros certificados

manage-smime-revocation-list-only-some-reasons = { $url } forneceu uma lista de certificados revogados por apenas alguns motivos, que não cita este.

manage-smime-revocation-list-after-it-ended = { $url } forneceu uma lista posterior ao fim do certificado, que pode omiti-lo.

manage-smime-revocation-the-request-couldnt-be-made = não foi possível fazer a solicitação

manage-smime-revocation-the-answer-isnt-an-ocsp-response = a resposta não é uma resposta OCSP

manage-smime-revocation-the-responder-couldnt-answer = o respondedor não conseguiu responder

manage-smime-revocation-the-answer-is-incomplete = a resposta está incompleta

manage-smime-revocation-the-answer-isnt-signed-by-the = a resposta não é assinada pelo emissor do certificado

manage-smime-revocation-the-answer-isnt-about-this-certificate = a resposta não é sobre este certificado

manage-smime-revocation-the-answer-is-out-of-date = a resposta está desatualizada

manage-smime-revocation-answer-after-it-ended = o certificado terminou, e a resposta não vai tão longe

manage-smime-revocation-the-responder-doesnt-know-this-certificate = o respondedor não conhece este certificado

manage-follow-up-in-a-day = Em um dia

manage-follow-up-in-days = Em { $count } dias

manage-follow-up-in-a-week = Em uma semana

manage-follow-up-in-two-weeks = Em duas semanas

manage-follow-up-tomorrow = Amanhã

manage-follow-up-no-message-id = Esta mensagem não tem Message-ID, então as respostas a ela não podem ser reconhecidas.

manage-follow-up-another-account = A mensagem pertence a outra conta

manage-follow-up-choose-a-time-in-the-future = Escolha um horário no futuro.

manage-follow-up-already-replied = { $sender } já respondeu.

manage-follow-up-not-noted = Nenhum lembrete foi definido para ela: { $error }

manage-snooze-snoozing-needs-mail-kept-on-the = Adiar exige e-mails mantidos no servidor.

manage-snooze-choose-a-time-in-the-future = Escolha um horário no futuro.

manage-snooze-choose-messages-to-snooze = Escolha as mensagens a adiar.

manage-snooze-message-belongs-to-another-account = A mensagem pertence a outra conta

manage-snooze-this-message-has-no-message-id = Esta mensagem não tem Message-ID, então não foi possível encontrá-la de novo para despertá-la.

manage-snooze-proton-didnt-keep-the-new-folder = O Proton não guardou a nova pasta.

manage-snooze-the-server-didnt-keep-the-new = O servidor não guardou a nova pasta.

manage-snooze-create-the-folder = criar a pasta “{ $label }”

manage-snooze-move-snoozed-mail-back = mover os e-mails adiados de volta

manage-status-waiting-for-your-browser = Aguardando o navegador…

manage-status-signed-in-finishing-up = Conectado. Finalizando…

manage-status-connecting-to-your-mailbox = Conectando à sua caixa de correio…

manage-status-finish-protons-check-in-the-window = Conclua a verificação do Proton na janela que abriu…

manage-status-cannot-access-saved-credentials = Não foi possível ler o login salvo

manage-status-sign-in-needs-attention = O login precisa de atenção

manage-status-proton-didnt-register-this-device-for = O Proton não registrou este dispositivo para notificações push

manage-status-checking-mail = Verificando novos e-mails

manage-status-downloading-messages = Baixando mensagens

manage-status-opening-a-message = Abrindo uma mensagem

manage-status-updating-messages = Atualizando mensagens

manage-status-sending-mail = Enviando e-mail

manage-status-push-notifications = Notificações push

manage-status-this-mailbox-gets-no-new-mail = Esta caixa de correio não recebe notificações de novos e-mails até o Proton aceitar este dispositivo: com as notificações push ativadas, as verificações de novos e-mails não os anunciam. Escolha Tentar novamente, ou desative as Notificações push para que as verificações voltem a anunciar novos e-mails.

manage-status-your-draft-has-been-kept-check = Seu rascunho está mantido. Verifique seu login, os destinatários e o servidor de saída e envie novamente.

manage-status-the-server-is-limiting-how-much = O servidor está limitando quanto esta conta pode baixar, como o Gmail faz após uso intenso. As verificações e downloads pausam e retomam sozinhos; os e-mails daqui e abrir mensagens continuam funcionando.

manage-status-allow-picacho-to-access-your-system = Permita que o Picacho use o chaveiro do sistema e escolha Tentar novamente. Se o login salvo estiver ausente, entre novamente. As verificações estão pausadas para esta caixa de correio.

manage-status-the-server-could-not-accept-your = O servidor recusou seu login. Entre novamente ou atualize sua senha de app. As verificações estão pausadas para esta caixa de correio.

manage-status-check-your-connection-and-server-settings = Verifique sua conexão e os ajustes do servidor e tente novamente. Os e-mails daqui continuam legíveis, e as verificações seguem o horário desta caixa de correio.

manage-status-todays-background-download-allowance = A cota de download em segundo plano de hoje para esta conta acabou; ela retoma em { $local }

manage-status-the-server-is-limiting-this-account = O servidor está limitando esta conta; a sincronização em segundo plano retoma em { $local }

manage-store-couldnt-copy-the-local-database = Não foi possível copiar o banco de dados local

manage-store-couldnt-replace-the-local-database = Não foi possível substituir o banco de dados local

manage-store-couldnt-open-the-local-database-again = Não foi possível abrir o banco de dados local novamente

manage-sealed-files-couldnt-encrypt-a-file = Não foi possível criptografar um arquivo de rascunho.

manage-sealed-files-an-encrypted-file-is-damaged = Um arquivo criptografado de rascunho está danificado e não pode ser lido.

manage-sealed-files-this-file-is-encrypted-with-a-key = O arquivo deste rascunho está criptografado com a chave do banco de dados local, que não está mais aqui.

manage-sealed-files-some-files-couldnt-follow = { $count ->
        [one] Um arquivo de rascunho não pôde
       *[other] { $count } arquivos de rascunho não puderam
    } ser convertidos para seguir a criptografia do banco de dados local. O Picacho guarda a chave de que eles precisam e tentará novamente.

manage-sealed-files-couldnt-keep-track = Não foi possível acompanhar a conversão dos arquivos dos rascunhos

manage-store-the-server-did-not-supply-a = O servidor não forneceu um UIDVALIDITY válido

manage-store-invalid-mailbox-snapshot = Instantâneo da caixa de correio inválido

manage-store-couldnt-compact-the-mail-cache = Não foi possível compactar o cache de e-mails

manage-store-invalid-mailbox-update = Atualização da caixa de correio inválida

manage-store-couldnt-save-this-setting = Não foi possível salvar este ajuste: { $why }

manage-store-couldnt-save-this-setting-the-cache = Não foi possível salvar este ajuste: o cache continuou ocupado

manage-store-a-saved-message-source-is-damaged = O código-fonte de uma mensagem salva está danificado

manage-store-a-saved-message-source-is-damaged-2 = O código-fonte de uma mensagem salva está danificado: ele se expande além de { $limit } bytes

manage-store-cannot-access-the-system-keychain = Não foi possível acessar o chaveiro do sistema

manage-store-cannot-access-the-system-keychain-2 = Não foi possível acessar o chaveiro do sistema: { $error }

manage-store-the-keychain-entry-is-missing-locked = A entrada do chaveiro está ausente, bloqueada, ou o acesso foi negado

manage-store-saved-credentials-could-not-be-read = Não foi possível ler o login salvo

manage-store-a-part-of-a-keychain-entry = Uma parte de uma entrada do chaveiro está ausente

manage-store-the-keychain-entry-is-locked-or = A entrada do chaveiro está bloqueada, ou o acesso foi negado

manage-store-could-not-securely-save-to-the = Não foi possível salvar no chaveiro do sistema

manage-store-could-not-remove-a-keychain-entry = Não foi possível remover uma entrada do chaveiro

manage-store-could-not-securely-save-credentials-to = Não foi possível salvar o login no chaveiro do sistema

manage-subscriptions-the-senders-request-to-unsubscribe-couldnt = Não foi possível verificar a solicitação de cancelamento de assinatura do remetente.

manage-subscriptions-the-senders-unsubscribe-address-isnt-valid = O endereço de cancelamento de assinatura do remetente não é válido.

manage-subscriptions-the-senders-unsubscribe-address-is-on = O endereço de cancelamento de assinatura do remetente está em uma rede local.

manage-subscriptions-the-senders-redirect-had-no-address = O redirecionamento do remetente não tinha endereço.

manage-subscriptions-the-sender-redirected-the-request-to = O remetente redirecionou a solicitação para um endereço que não é HTTPS.

manage-subscriptions-the-sender-redirected-the-request-to-2 = O remetente redirecionou a solicitação para um endereço em uma rede local.

manage-subscriptions-the-sender-refused-the-request = O remetente recusou a solicitação ({ $status }).

manage-subscriptions-the-sender-redirected-the-request-too = O remetente redirecionou a solicitação vezes demais.

manage-summarize-turn-on-first = Ative primeiro os Resumos.

manage-summarize-stopped = O resumo foi interrompido.

manage-summarize-unavailable = Nada neste dispositivo resume e-mails no seu idioma.

manage-summarize-download-first = Baixe primeiro o modelo de resumo (Ajustes → IA local → Resumos).

manage-summarize-empty = { $service } não escreveu nada para este e-mail.

manage-summarize-system-failed = { $service } não conseguiu resumir este e-mail.

manage-summarize-system-refused = { $service } se recusou a resumir este e-mail.

manage-summarize-too-long = Este e-mail é longo demais para { $service }.

manage-summarize-system-language = { $service } não escreve no seu idioma.

manage-summarize-system-unavailable = { $service } ainda não está pronto. Tente novamente mais tarde.

manage-summarize-system-busy = { $service } está ocupado. Tente novamente em instantes.

manage-undo-only-moves-of-this-accounts-mail = Somente movimentações de e-mails desta conta podem ser desfeitas.

manage-undo-move-messages-back = mover mensagens de volta

manage-vault-couldnt-move-the-unreadable-database-aside = Não foi possível mover o banco de dados ilegível para o lado

manage-vault-couldnt-read-the-local-database = Não foi possível ler o banco de dados local

manage-vault-couldnt-read-which-keychain-entry-has = Não foi possível ler qual entrada do chaveiro tem a chave do banco de dados

manage-vault-picachos-local-database-is-encrypted-and = O banco de dados local do Picacho está criptografado, e o chaveiro do sistema não forneceu a chave dele. Desbloqueie o chaveiro, ou permita que o Picacho o use, e tente novamente.

manage-vault-couldnt-save-the-database-key-in = Não foi possível salvar a chave do banco de dados no chaveiro do sistema

manage-vault-the-system-keychain-didnt-keep-the = O chaveiro do sistema não guardou a chave do banco de dados, então o banco de dados não foi criptografado.

manage-vault-picachos-local-database-is-encrypted-but = O banco de dados local do Picacho está criptografado, mas a chave dele não está no chaveiro do sistema. Se o chaveiro foi redefinido, ou esta pasta veio de outro computador ou conta, o banco de dados não pode ser lido.

manage-vault-picachos-local-database-couldnt-be-decrypted = Não foi possível descriptografar o banco de dados local do Picacho com a chave do chaveiro do sistema.

manage-watch-protons-events-failed = Os eventos do Proton falharam

manage-watch-jmaps-events-failed = Os eventos do JMAP falharam

manage-watch-idle-failed = O IDLE falhou

manage-widgets-details-hidden = Detalhes ocultos

manage-widgets-account-number = Conta { $number }

manage-widgets-workspace-number = Espaço de trabalho { $number }

manage-widgets-event = Evento

manage-widgets-package = Encomenda

manage-widgets-refund = Reembolso

manage-widgets-purchase = Compra

manage-widgets-trip = Viagem

manage-widgets-no-title = (Sem título)

manage-widgets-picacho-open-to-sign-in = Picacho — abra para entrar

manage-widgets-picacho-all-caught-up = Picacho — Tudo em dia

manage-widgets-picacho-unread-messages = Picacho — { $count ->
        [one] { $count } mensagem não lida
       *[other] { $count } mensagens não lidas
    }

manage-widgets-unknown = (Desconhecido)

manage-widgets-no-subject = (Sem assunto)

manage-widgets-upcoming = Próximos:

manage-widgets-workspace = Espaço de trabalho: { $name }

manage-gmail-this-message-isnt-from-this-gmail = Esta mensagem não é desta conta.

manage-gmail-gmail-doesnt-move-mail-to = Não é possível mover e-mails para { $label } aqui.

manage-gmail-a-draft-at-gmail-is-too-large = Um rascunho no servidor é grande demais para abrir aqui.

manage-connection-this-isnt-available-for-accounts = Isto não está disponível para contas { $service } que usam a API própria de { $service } em vez de IMAP.

manage-api-filters-cant-do-this = Os filtros de { $service } não conseguem fazer isto: { $what }.

manage-calendar-exchange-always-sends-invitations = O Exchange sempre envia por conta própria os convites de eventos com convidados.

manage-calendar-not-an-exchange-calendar = Não é uma agenda do Exchange.

manage-calendar-only-accounts-that-use-microsoft = Somente contas Outlook que usam o Microsoft Graph guardam agendas do Exchange aqui.

manage-contacts-only-accounts-that-use-microsoft = Somente contas Outlook que usam o Microsoft Graph guardam contatos do Exchange aqui.

manage-contacts-exchange-contacts-have-one-address-book = Os contatos do Exchange são guardados em uma única lista de contatos aqui.

manage-contacts-contacts = Contatos

manage-contacts-on-this-computer = Neste computador

manage-backend-it-went-as-inline-pgp = Ela foi como PGP em linha, cada arquivo protegido por si só: o Microsoft 365 não aceita inteiros e-mails assinados ou criptografados tão grandes.

manage-model-the-exchange-address-must-start-with = O endereço do Exchange (EWS) deve começar com https://.

manage-calendar-only-exchange-accounts = Somente contas Exchange guardam agendas e contatos aqui dessa forma.

manage-calendar-not-a-google-calendar = Essa não é uma das suas agendas do Google.

manage-calendar-not-a-proton-calendar = Essa não é uma das suas agendas do Proton.

manage-calendar-only-google-accounts = Somente contas Google conectadas com o Google guardam agendas e contatos aqui dessa forma.

manage-calendar-only-proton-accounts = Somente contas Proton conectadas sem o Bridge guardam agendas e contatos aqui dessa forma.

manage-calendar-proton-calendar-doesnt-send-invitations = Os servidores do Proton não enviam convites: o Picacho os envia por e-mail a partir do endereço da agenda, como os apps do próprio Proton fazem.

manage-calendar-proton-keeps-the-series-answer = Sua agenda do Proton não tem esta repetição; o organizador tem a resposta que você enviou.

manage-calendar-subscribed-calendars-are-read-only = Uma agenda assinada é somente leitura: os eventos dela são do publicador.

manage-calendar-this-calendar-cant-say-when-people = Esta agenda não consegue informar quando as pessoas estão ocupadas.

manage-calendar-this-calendar-is-no-longer-on = Esta agenda não está mais lá; leia suas agendas novamente.

manage-pim-sources-couldnt-read = Não foi possível ler { $source }

manage-organize-text = Texto

manage-organize-header = Cabeçalho

manage-organize-mailing-list = Lista de e-mails

manage-organize-size-kb = Tamanho (KB)

manage-organize-attachments = Anexos

manage-organize-category = Categoria

manage-organize-op-contains = contém

manage-organize-op-is = é

manage-organize-op-starts-with = começa com

manage-organize-op-ends-with = termina com

manage-organize-op-matches-pattern = corresponde ao padrão

manage-organize-op-over = é maior que

manage-organize-op-under = é menor que

manage-organize-condition = { $field } { $op } “{ $value }”

manage-organize-condition-not = Não { $field } { $op } “{ $value }”

manage-organize-has-attachments = Tem anexos

manage-organize-has-no-attachments = Não tem anexos

manage-organize-and = e

manage-organize-or = ou

manage-organize-rule = Quando { $conditions } → { $actions }

manage-organize-dont-notify = Não avisar

manage-organize-each-condition-needs-a-value = Digite o que a condição procura

manage-organize-name-the-header = Informe o cabeçalho que a condição examina, como X-Mailer

manage-organize-enter-a-size-in-kilobytes = Informe um tamanho em quilobytes, como 500

manage-organize-choose-a-category = Escolha uma categoria

manage-organize-the-pattern-isnt-valid = O padrão não é uma expressão regular válida

manage-organize-name-the-folder-or-label = Digite o nome da pasta ou etiqueta

manage-organize-add-a-condition = Adicione uma condição à regra

manage-organize-add-an-action = Adicione uma ação à regra

manage-organize-a-rule-moves-mail-once = Uma regra pode mover e-mails para um único lugar

manage-organize-forward-to = Encaminhar para { $to }

manage-organize-redirect-to = Redirecionar para { $to }

manage-organize-auto-reply = Responder com “{ $template }”

manage-organize-copy-to = Copiar para “{ $folder }”

manage-organize-delete-forever = Excluir permanentemente

manage-organize-play-sound = Reproduzir “{ $sound }”

manage-organize-run-command = Executar “{ $command }”

manage-organize-choose-a-template = Escolha o modelo com que responder

manage-organize-commands-arent-run-here = As regras não podem executar comandos neste dispositivo

manage-organize-the-command-isnt-valid = O comando não está completo: verifique as aspas dele

manage-organize-type-valid-addresses = Digite os endereços para onde enviar, separados por vírgulas

manage-organize-too-many-addresses = Uma regra envia para no máximo 10 endereços

manage-organize-not-after-sending = Após o envio, uma regra não pode responder, usar Spam ou Não avisar, nem examinar categorias

manage-organize-rule-sent = Após o envio, quando { $conditions } → { $actions }

manage-composing-image-size-actual = Tamanho real

manage-composing-image-size-large = Grande (2048 px)

manage-composing-image-size-medium = Médio (1280 px)

manage-composing-image-size-small = Pequeno (640 px)

manage-merge-too-many-rows = A planilha tem mais de { $max } linhas.

manage-merge-the-file-is-empty = O arquivo está vazio.

manage-merge-no-rows-below-the-headings = O arquivo não tem linhas abaixo dos títulos.

manage-merge-too-large = O arquivo é grande demais para uma mala direta.

manage-outgoing-cloud-couldnt-share = Não foi possível compartilhar { $name } como link

manage-outgoing-cloud-full = O armazenamento na nuvem está cheio.

manage-outgoing-cloud-no-link = O armazenamento na nuvem não forneceu um link para o arquivo.

manage-outgoing-cloud-not-set-up = O armazenamento na nuvem não está configurado.

manage-outgoing-cloud-server-answered = O armazenamento na nuvem respondeu com o erro { $status }.

manage-outgoing-cloud-sign-in-failed = O armazenamento na nuvem não aceitou o nome de usuário e a senha.

manage-outgoing-cloud-the-address-isnt-valid = O endereço do armazenamento na nuvem não é válido.

manage-backend-shared-as-links = { $count ->
        [one] { $names } foi compartilhado como link.
       *[other] { $names } foram compartilhados como links.
    }

manage-outgoing-cloud-server-said = O armazenamento na nuvem disse: { $message }

manage-outgoing-cloud-sign-in-again = O armazenamento não aceitou o login da conta: conecte-o novamente em Ajustes → Escrita → Anexos grandes.

manage-outgoing-cloud-account-gone = A conta para cujo armazenamento os anexos grandes vão foi removida. Escolha outra em Ajustes → Escrita.

manage-outgoing-cloud-not-this-account = Esta conta não consegue compartilhar arquivos dessa forma.

manage-merge-interrupted = O Picacho parou enquanto ela era enviada; pode não ter sido enviada

manage-system-search-isnt-allowed = Os e-mails não podem ir para a busca do sistema enquanto estiverem ocultos fora do Picacho ou o banco de dados local estiver criptografado.

manage-system-search-stopped = A adição de e-mails à busca do sistema parou inesperadamente. Ela é tentada de novo em breve.

manage-system-search-no-subject = (Sem assunto)

manage-system-search-no-folder = Não há pasta para os arquivos da Pesquisa do Windows.

manage-system-search-windows-search-off = A Pesquisa do Windows não está em execução neste computador, então estas mensagens ainda não podem ser encontradas por ela. Ative o serviço Pesquisa do Windows, ou adicione “{ $path }” em Opções de Indexação.

manage-system-search-windows-search-denied = A Pesquisa do Windows não permitiu que o Picacho adicionasse a pasta dele. Adicione “{ $path }” em Opções de Indexação.

manage-system-search-windows-search-failed = A Pesquisa do Windows não conseguiu adicionar a pasta do Picacho ({ $e }). Adicione “{ $path }” em Opções de Indexação.

manage-system-search-couldnt-make-folder = Não foi possível criar a pasta “{ $path }”

manage-system-search-couldnt-remove-folder = Não foi possível remover a pasta “{ $path }”

manage-system-search-spotlight-unavailable = O Spotlight não está disponível para o Picacho aqui. Abra o Picacho a partir do pacote do aplicativo dele.

manage-system-search-spotlight-said = O Spotlight disse: { $e }

manage-system-search-spotlight-didnt-answer = O Spotlight não respondeu.

manage-system-search-android-said = A busca do Android disse: { $e }

manage-system-search-android-didnt-answer = A busca do Android não respondeu.

manage-system-search-android-full = { $count ->
        [one] A busca do Android não teve espaço para 1 mensagem. Os e-mails mais recentes são mantidos.
       *[other] A busca do Android não teve espaço para { $count } mensagens. Os e-mails mais recentes são mantidos.
    }

manage-system-search-from-on = { $from } · { $date }

manage-system-search-no-session-bus = A busca da área de trabalho não consegue acessar o Picacho: { $e }

manage-connection-this-folder-is-kept-on = Esta pasta é guardada em outro servidor ({ $host }).
manage-jmap-push-no-such-account = Não existe essa conta JMAP para push.

manage-unified-push-description = Novos e-mails no Picacho
manage-extras-this-server-keeps-no-folder-notes = Este servidor não guarda notas em pastas.
manage-extras-this-server-doesnt-run-filters-for = Este servidor não executa filtros para pastas.
manage-extras-this-server-cant-keep-searches = Este servidor não consegue guardar buscas.
manage-extras-this-server-cant-send-decoded-parts = Este servidor não consegue enviar partes decodificadas por endereço.
manage-extras-relayed-mail-goes-to-an-imap = Os e-mails retransmitidos vão para a caixa de entrada de uma conta IMAP.
manage-calendar-only-caldav-servers-keep-working-hours = Somente servidores de agenda CalDAV guardam horário de trabalho aqui.
manage-calendar-this-calendar-isnt-shared-from-here = Esta agenda não é compartilhada daqui: somente agendas próprias CalDAV, JMAP, Google, Microsoft 365 e Exchange são.
manage-calendar-not-someone-to-share-with = Isso não é alguém com quem compartilhar.
manage-contacts-these-address-books-arent-shared-from-here = Estas listas de contatos não são compartilhadas daqui: somente as CardDAV, JMAP, Exchange e Google Workspace são.
manage-contacts-microsoft-365-doesnt-share-address-books = O Microsoft 365 não permite que apps compartilhem listas de contatos; compartilhe-as no Outlook.
manage-pim-sharing-thats-too-long-to-search-for = Isso é longo demais para buscar.
manage-pim-sharing-google-delegates-contacts-whole = O Google compartilha contatos apenas para leitura e escrita: um delegado lê e altera todos eles.
manage-pim-sharing-not-an-exchange-address-book = Essa não é uma das listas de contatos da caixa de correio.

manage-contacts-a-directory-is-read-only = Um diretório é somente leitura: as listas de contatos dele não podem ser criadas, renomeadas nem excluídas aqui.

manage-contacts-directory = Diretório

manage-contacts-no-directory-is-set-up = Nenhum diretório configurado para estes contatos.

manage-redirect-type-valid-addresses = Digite os endereços para onde redirecionar, separados por vírgulas

manage-redirect-isnt-a-valid-address = “{ $address }” não é um endereço válido

manage-redirect-too-many-addresses = Uma mensagem pode ser redirecionada para no máximo { $count } endereços

manage-redirect-not-a-message = Não foi possível ler o código-fonte desta mensagem, então ela não pode ser redirecionada

manage-redirect-cant-redirect-a-draft = Um rascunho não pode ser redirecionado: abra-o e envie-o em vez disso

manage-offline-the-folder-got-new-mail = Chegou e-mail em { $folder } depois que ela foi excluída offline, então não foi excluída

manage-offline-too-many-changes-are-waiting = Alterações demais feitas offline aguardam uma conexão: conecte-se para enviá-las primeiro

manage-offline-making-the-folder = Criando a pasta { $folder }

manage-offline-renaming-the-folder = Renomeando a pasta { $folder } para { $name }

manage-offline-moving-the-folder = Movendo a pasta { $folder }

manage-offline-subscribing-to-the-folder = { $subscribed ->
        [yes] Assinando a pasta { $folder }
       *[other] Cancelando a assinatura da pasta { $folder }
    }

manage-offline-deleting-the-folder = Excluindo a pasta { $folder }

manage-offline-deleting-messages = { $count ->
        [one] Excluindo uma mensagem permanentemente
       *[other] Excluindo { $count } mensagens permanentemente
    }

manage-offline-saving-the-filters = Salvando os filtros

manage-offline-saving = { $kind ->
        [task] Salvando a tarefa { $title }
        [event] Salvando o evento { $title }
       *[other] Salvando o contato { $title }
    }

manage-offline-deleting = { $kind ->
        [task] Excluindo a tarefa { $title }
        [event] Excluindo o evento { $title }
       *[other] Excluindo o contato { $title }
    }

manage-offline-couldnt = { $what } (feito offline) não funcionou: { $error }

manage-offline-a-change-made-offline-wasnt-made = Uma alteração feita offline não foi concluída

manage-offline-this-change-isnt-for-this-account = Esta alteração não pode ser feita aqui

manage-offline-the-server-is-another-now = ela foi feita para outro servidor, diferente do configurado agora

manage-cloud-file-changed = O arquivo mudou durante o envio.

manage-cloud-clock-wrong = O armazenamento recusou a solicitação porque o relógio deste dispositivo está errado.

manage-cloud-too-many-requests = O armazenamento está recebendo solicitações demais; tente novamente em alguns minutos.

manage-cloud-s3-needs-bucket = Informe o nome do bucket.

manage-cloud-s3-bucket-isnt-valid = O nome do bucket não é válido.

manage-cloud-s3-region-isnt-valid = A região não é válida: ela é formada por letras, dígitos e hifens, como eu-west-1.

manage-cloud-s3-key-refused = O armazenamento não aceitou o ID da chave de acesso e a chave de acesso secreta.

manage-cloud-s3-access-denied = A chave de acesso não tem permissão para colocar arquivos neste bucket.

manage-cloud-s3-no-bucket = Não existe bucket chamado { $bucket } lá.

manage-cloud-s3-wrong-region = O bucket está em outra região: defina a região dele em Ajustes → Escrita.

manage-cloud-s3-wrong-region-named = O bucket está na região { $region }: defina-a em Ajustes → Escrita.

manage-cloud-s3-no-upload = O armazenamento não aceitou o envio de um arquivo grande.

manage-cloud-dropbox-no-token = O Dropbox não deu acesso ao Picacho.

manage-cloud-dropbox-connect-again = O Dropbox não dá mais acesso ao Picacho: conecte-o novamente em Ajustes → Escrita → Anexos grandes.

manage-cloud-icloud-only-on-apple = O iCloud Drive só pode ser usado em um Mac, iPhone ou iPad.

manage-cloud-icloud-not-available-ios = O iCloud Drive não está disponível: entre no iCloud e ative o iCloud Drive em Ajustes.

manage-cloud-icloud-not-entitled = Esta versão do Picacho não está assinada com o contêiner do iCloud dela, então não pode usar o iCloud Drive.

manage-cloud-icloud-not-available = O iCloud Drive não está disponível: entre no iCloud e ative o iCloud Drive em Ajustes do Sistema.

manage-cloud-icloud-upload-failed = O iCloud não conseguiu enviar o arquivo: { $reason }

manage-cloud-icloud-upload-slow = O iCloud está demorando demais para enviar o arquivo.

manage-cloud-icloud-no-link = O iCloud não criou um link para o arquivo: { $reason }

manage-cloud-proton-drive-upload-failed = O Proton Drive não aceitou o arquivo

# src/manage/vault_keys.rs: the database key wrapped by security keys.

manage-vault-keys-the-local-database-is-locked-with = O banco de dados local do Picacho está bloqueado com uma chave de segurança. Conecte uma configurada para ele e toque nela.

manage-vault-keys-the-keychain-kept-its-copy = O chaveiro do sistema manteve a cópia da chave do banco de dados, então ela ainda não está protegida só pela chave de segurança. Tente de novo.

manage-vault-keys-the-file-is-damaged = O arquivo com a chave do banco de dados protegida pelas suas chaves de segurança (mail.sqlite3.securitykeys) está danificado.

manage-vault-keys-at-most = É possível configurar no máximo { $most } chaves de segurança.

manage-vault-keys-already-set-up = Esta chave de segurança já está configurada.

manage-vault-keys-couldnt-wrap = Não foi possível criptografar a chave do banco de dados com a chave de segurança.

manage-vault-keys-didnt-unwrap = Esta chave de segurança não deu o segredo que deu quando foi configurada (ela foi redefinida, ou o PIN foi adicionado ou removido?). Use outra chave configurada para o Picacho.

manage-vault-keys-couldnt-read = Não foi possível ler quais chaves de segurança guardam a chave do banco de dados.

manage-vault-keys-couldnt-save = Não foi possível salvar a chave do banco de dados protegida pela chave de segurança.

manage-vault-keys-couldnt-remove = Não foi possível remover a chave do banco de dados protegida pelas suas chaves de segurança.

manage-vault-keys-encrypt-first = Criptografe o banco de dados local primeiro.

manage-vault-keys-changed-meanwhile = As chaves de segurança mudaram enquanto esta era configurada. Tente de novo.

manage-automation-too-many-settings = Há pastas demais ocultas dos programas para salvar. Em vez disso, oculte dos programas uma pasta que contenha essas.

manage-compose-assist-turn-on-first = Ative primeiro a Ajuda para escrever.

manage-compose-assist-unavailable = Nada neste dispositivo ajuda a escrever neste idioma.

manage-compose-assist-download-first = Baixe primeiro o modelo de escrita (Ajustes → IA local → Ajuda para escrever).

manage-compose-assist-nothing-written = Escreva algo primeiro ou selecione o texto em que atuar.

manage-compose-assist-no-message = Não há mensagem para sugerir respostas.

manage-compose-assist-too-long = Isto é longo demais para tratar de uma vez. Selecione uma parte e tente de novo.

manage-compose-assist-empty = { $service } não escreveu nada utilizável.

manage-compose-assist-system-failed = { $service } não conseguiu ajudar com este texto.

manage-compose-assist-system-refused = { $service } se recusou a ajudar com este texto.

manage-compose-assist-system-too-long = Este texto é longo demais para { $service }. Selecione uma parte e tente de novo.

manage-organize-run-extension = Enviar à extensão “{ $extension }”

manage-organize-choose-an-extension = Escolha a extensão para a qual enviar

manage-outgoing-cloud-not-allowed = Sua organização não permite este armazenamento na nuvem.

manage-delegation-send-as-denied = { $account } não pode enviar como { $mailbox }. Peça ao administrador dela a permissão Enviar como nessa caixa de correio, ou escolha Enviar em nome de para ela nos Ajustes, se foi isso o que foi concedido.

manage-delegation-on-behalf-denied = { $account } não pode enviar em nome de { $mailbox }. Peça ao administrador dela a permissão Enviar em nome de nessa caixa de correio, ou escolha Enviar como para ela nos Ajustes, se foi isso o que foi concedido.

manage-delegation-send-as-caption = Caixa de correio compartilhada · enviado como ela por { $email }

manage-delegation-on-behalf-caption = Delegada · { $name } em nome dela

manage-delegation-on-behalf-line = { $name } em nome de { $mailbox }

manage-headless-drafts-couldnt-attach = Não foi possível anexar “{ $name }” ao rascunho.

manage-compose-assist-strayed = { $service } escreveu algo diferente do que foi pedido. Tente novamente.

manage-delegation-copy-not-allowed = A cópia desta mensagem está nos seus próprios Enviados: a Microsoft ainda não permitiu que o Picacho guarde cópias nos de { $mailbox }. Salve esse endereço novamente em Configurações para permitir.

manage-delegation-copy-unreachable = A cópia desta mensagem está nos seus próprios Enviados: sua conta não consegue abrir os Enviados de { $mailbox }. O administrador pode dar a você acesso a essa caixa de correio.
manage-activesync-not-offered = O Exchange ActiveSync não consegue fazer isso.
manage-activesync-cant-hold = O Exchange ActiveSync não consegue segurar uma mensagem para enviar mais tarde.

manage-delegation-copy-access-declined = A Microsoft não deu ao Picacho acesso para enviar de caixas de correio compartilhadas, então as cópias delas não podem ser guardadas nos próprios Enviados.

manage-delegation-no-shared-list = Somente contas do Exchange podem listar as caixas de correio compartilhadas que você pode abrir.

manage-subaddress-refused = O servidor de saída não enviou do endereço com + { $address }.

manage-calendar-proton-first-list = Tarefas
manage-calendar-proton-tasks-waiting = As alterações de tarefas feitas aqui ainda não chegaram ao Proton Drive. Tente de novo quando ele puder ser acessado.
manage-calendar-proton-tasks-turned-off = Primeiro ative Tarefas para esta conta Proton em Ajustes → Agenda.
manage-calendar-proton-task-too-large = A tarefa é grande demais para ser mantida no Proton Drive.

manage-dav-server-policy = Sua organização não permite que apps se conectem ao Picacho.
manage-dav-server-security-keys = Indisponível enquanto o banco de dados só abre com uma chave de segurança.
manage-dav-server-port = Escolha uma porta de 1024 a 65535.
manage-dav-server-no-such-collection = Essa agenda ou catálogo de endereços não é servido.
manage-dav-server-app-name = Dê um nome ao app (uma linha, no máximo 64 caracteres).
manage-dav-server-off = Primeiro ative a conexão de apps.
manage-dav-server-too-many-apps = O Picacho dá senhas a no máximo 32 apps. Revogue uma primeiro.
manage-dav-server-wrong-kind = Esta coleção não aceita esse item.
manage-dav-server-read-only = Este app só pode ler.
manage-dav-server-uid-elsewhere = Já existe um item com este UID com outro nome.
manage-dav-server-locked = O Picacho está bloqueado. Desbloqueie para que os apps se conectem.
manage-dav-server-port-taken = Os apps não podem se conectar: não foi possível usar a porta ({ $error }). Escolha outra abaixo.
manage-dav-server-no-such-app = Esse app foi revogado.
manage-dav-server-not-made = A nova agenda ou catálogo de endereços não foi encontrado depois de criado.
manage-android-bridge-off = Primeiro ative mostrar nos apps deste telefone.
manage-android-bridge-wrong-app = Esse app não pode mostrar esta coleção.
manage-android-bridge-on-this-phone = Neste celular
manage-android-bridge-policy = Sua organização não permite isso.
manage-ios-bridge-off = Primeiro ative mostrar nos apps deste iPhone.
manage-ios-bridge-unavailable = O iOS não permite isso agora.
manage-pim-move-wrong-kind = Escolha uma coleção do mesmo tipo.
manage-pim-move-read-only = Essa coleção é somente leitura.

manage-model-tuta-password = Senha do Tuta
manage-model-picacho-signs-in-to-tuta = O Picacho entra no Tuta diretamente. Os e-mails são descriptografados neste dispositivo.
manage-backend-sign-in-to-tuta-with-its = Entre no Tuta com as etapas dele.
manage-tuta-the-folder-no-longer-exists-at = A pasta “{ $name }” não existe mais no Tuta.
manage-tuta-enter-your-tuta-password = Digite sua senha do Tuta.
manage-tuta-that-tuta-account-doesnt-have = Essa conta do Tuta não tem { $email }. Entre na conta à qual o endereço pertence.
manage-tuta-this-message-isnt-from-tuta = Esta mensagem não é do Tuta.

manage-reply-file-unreadable = Não foi possível ler { $name }.
manage-tuta-tuta-doesnt-move-mail-to = O Tuta não move e-mails para { $label }.
manage-tuta-a-draft-at-tuta-is-too = Um rascunho no Tuta é grande demais para abrir aqui.

manage-calendar-tuta-doesnt-send-invitations = Os servidores do Tuta não enviam convites: o Picacho os envia do seu endereço do Tuta.
manage-calendar-not-a-tuta-calendar = Esse não é um calendário do Tuta.
manage-contacts-only-tuta-accounts = Só contas do Tuta mantêm calendários e contatos aqui dessa forma.

manage-calendar-tuta-shares-to-read-or-change = O Tuta compartilha calendários para leitura ou edição, não só a disponibilidade.
manage-mail-move-stopped = Parado.
manage-mail-move-already-running = Esta migração já está em andamento.
manage-mail-move-account-gone = Uma das contas desta migração foi removida.
manage-mail-move-source-unsupported = Não dá para mover e-mails deste tipo de conta.
manage-mail-move-destination-keeps-nothing = Esta conta guarda os e-mails neste dispositivo, não em um servidor.
manage-mail-move-originals-stay = { $service } pode omitir partes de uma mensagem, então os originais não podem ser removidos. Copie as mensagens em vez disso.
manage-mail-move-no-folders = Escolha pelo menos uma pasta.
manage-mail-move-under-way = Uma migração desta conta não terminou. Retome ou esqueça primeiro.
manage-mail-move-nothing-kept = Não há migração para retomar.
manage-mail-move-filters-unsupported = Uma destas contas não tem filtros no servidor.
manage-mail-move-filters-by-hand = Os filtros da nova conta foram escritos à mão. Adicione estas regras lá você mesmo.
manage-mail-move-filters-other-app = A nova conta usa os filtros de outro app. Assuma-os primeiro nas configurações de Filtros dela.
manage-mail-move-filters-failed = Filtros: { $error }

manage-backend-subscribe = alterar a assinatura de “{ $label }”

manage-calendar-only-a-jmap-calendar-server = Só um servidor de agenda JMAP guarda endereços para convites.

manage-calendar-edits-this-is-the-only-place-its-in = Este é o único lugar em que ele está. Exclua-o.

manage-calendar-edits-that-address-book-is-no-longer-here = Essa lista de contatos não está mais aqui. Leia seus contatos de novo.

manage-calendar-edits-that-calendar-cant-take-tasks = Essa agenda não aceita tarefas.

manage-calendar-edits-this-contact-is-no-longer-here = Este contato não está mais aqui.

manage-calendar-edits-this-note-is-no-longer-here = Esta nota não está mais aqui.

manage-calendar-edits-this-server-cant-show-one-contact = Este servidor não consegue mostrar um contato em várias listas de contatos.

manage-calendar-edits-this-cant-be-copied-here = Isto não pode ser copiado até ser salvo no servidor.

manage-imip-no-task = Esta mensagem não tem tarefa.

manage-imip-task-cancelled = Esta tarefa foi cancelada.

manage-imip-task-not-in-list = Esta tarefa não está na sua lista de tarefas.
manage-imip-task-not-yours = Você não organiza esta tarefa.

manage-imip-answer-sent-task-not-changed = A resposta foi enviada, mas a lista de tarefas não mudou: { $error }

manage-imip-no-note = Esta mensagem não tem nota.

manage-imip-note-cancelled = Esta nota foi retirada.

manage-imip-note-not-kept = Esta nota não está nas suas notas.

manage-imip-no-free-busy = Esta mensagem não pede horários livres e ocupados.

manage-imip-free-busy-not-from-asker = Este pedido é de { $from }, não de { $email }, então nenhum horário foi enviado.

manage-calendar-tuta-was-updated = { $event } foi atualizado pelo organizador.

manage-detach-tuta-copy-not-filed-yet = O Tuta ainda está adicionando a cópia sem anexos, então o original foi mantido. Exclua-o quando a cópia aparecer.

manage-mailbox-acl-jmap-shares-with-people = Este servidor compartilha pastas com pessoas do seu diretório, não com todos nem retirando direitos.

manage-mailbox-acl-no-one-by-that-name = Ninguém no diretório do servidor se chama “{ $name }”.

manage-mailbox-acl-more-than-one-by-that-name = Mais de uma pessoa se chama “{ $name }”. Digite o endereço dela.

manage-model-the-act-as-name-cant-contain = O nome em que agir é longo demais ou tem caracteres de controle.

manage-contacts-tuta-list-unnamed = Lista sem nome

manage-contacts-tuta-shares-lists = O Tuta compartilha listas de contatos, não os seus contatos. Compartilhe uma lista de contatos.

manage-backend-links-need-password = Os links precisam da senha de links do seu Tuta Drive. Envie-a aos destinatários por outro meio.

manage-extras-this-server-cant-convert = Este servidor não consegue converter anexos.

manage-extras-not-an-imap-link = Isto não é um link para uma parte em um servidor IMAP.

manage-extras-this-server-cant-revoke-links = Este servidor não consegue revogar links para seus e-mails.

manage-extras-this-server-doesnt-let-limits-be-set = Este servidor não permite definir limites de armazenamento.

manage-extras-relayed-mail-waits = { $count ->
        [one] { $count } mensagem retransmitida fica guardada aqui até sua caixa de entrada pegá-la
       *[other] { $count } mensagens retransmitidas ficam guardadas aqui até sua caixa de entrada pegá-las
    }

manage-cloud-tuta-link-password-missing = Os links do Tuta Drive precisam de uma senha, mas nenhuma está guardada. Defina-a de novo em Ajustes → Escrita → Anexos grandes.

manage-cloud-tuta-links-not-tuta-drive = Anexos grandes não são compartilhados pelo Tuta Drive.

manage-calendar-drive-tasks-only = As tarefas no Drive são para as agendas de uma conta Proton ou Tuta.

manage-calendar-tuta-tasks-waiting = As alterações de tarefas feitas aqui ainda não chegaram ao Tuta Drive. Tente de novo quando ele estiver acessível.

manage-calendar-tuta-tasks-turned-off = Ative primeiro as Tarefas para esta conta Tuta em Ajustes → Agenda.

manage-calendar-tuta-task-too-large = A tarefa é grande demais para ser guardada no Tuta Drive.

manage-dav-server-full = O Picacho não guarda mais destes para apps. Remova alguns primeiro.

manage-dav-server-no-color = Listas de contatos não têm cor.

manage-dav-server-no-calendars = Este app não vê nenhuma agenda.

manage-dav-server-no-such-item = Esse item não existe mais.

manage-dav-server-cant-bind = Esse item não pode estar também nesta coleção.

manage-dav-server-sharing-off = Este app não pode compartilhar coleções. Ative o compartilhamento entre apps em Ajustes → Apps conectados.

manage-tuta-filters-not = um teste que não corresponde

manage-tuta-filters-long-value = um valor com mais de 1.000 caracteres

manage-tuta-filters-header = um cabeçalho sem nome

manage-calendar-tuta-birthdays = Aniversários

manage-calendar-birthdays-read-only = Os aniversários vêm dos seus contatos. Altere-os lá.

manage-calendar-proton-shares-to-read-or-change = O Proton compartilha agendas para ver ou alterar, não apenas livre/ocupado.

manage-calendar-proton-invited = { $email } (convidado)

manage-calendar-tuta-invited = { $email } (convidado)

manage-calendar-tuta-invitation-gone = Esse convite não está mais no Tuta.

manage-calendar-proton-declined = { $email } (recusou)

manage-calendar-no-public-links = Só as suas próprias agendas do Proton têm links públicos.

manage-jmap-only-imap-accounts-move-to-jmap = Só contas IMAP mudam para JMAP.

manage-jmap-kerberos-accounts-stay-on-imap = Uma conta conectada com Kerberos continua no IMAP.

manage-jmap-changes-made-offline-wait-for-the-imap-server = As alterações feitas off-line ainda aguardam o servidor IMAP. Tente de novo quando forem enviadas.

manage-jmap-the-imap-server-names-no-jmap-server = O servidor IMAP não indica nenhum servidor JMAP para esta caixa.

manage-jmap-the-jmap-server-is-elsewhere = O servidor JMAP indicado, { $host }, não está no domínio do servidor IMAP, então sua senha não será enviada para lá. Adicione-o como conta JMAP se confiar nele.

manage-proton-extras-proton-only = Isto só funciona com contas Proton conectadas sem o Bridge.

manage-proton-extras-no-premium = Seu plano do Proton não tem domínio curto para endereços.

manage-proton-extras-not-eo = Isto não é um link para uma mensagem do Proton protegida por senha.

manage-proton-extras-label-name = Digite um nome de rótulo sem “/”.

manage-proton-extras-proton-place = Esta é uma das pastas do próprio Proton. Ela não pode ser renomeada nem excluída.

manage-tuta-not-tuta = Isto só funciona com contas Tuta.

manage-tuta-domain-lookup-failed = O Tuta não conseguiu consultar { $domain }. Tente de novo mais tarde.

manage-tuta-domain-not-found = O Tuta não encontrou o domínio { $domain }.

manage-tuta-domain-taken = { $domain } já é usado com outra conta Tuta.

manage-tuta-domain-verify = Adicione este registro TXT a { $domain } e depois adicione de novo: { $record }

manage-proton-kt-audit-failed-title = O Key Transparency encontrou um problema nas suas chaves

manage-calendar-delegates-are-a-caldav-servers = Os delegados são definidos em um servidor CalDAV.

manage-calendar-too-many-delegators = Mostre primeiro as agendas de menos pessoas.

manage-calendar-delegated-calendar-isnt-yours = Esta agenda pertence a alguém que fez de você seu delegado. Só essa pessoa pode alterá-la.

manage-calendar-only-caldav-calendars-are-ordered = Só agendas CalDAV podem ser movidas.

manage-calendar-this-calendar-isnt-there-anymore = Esta agenda não existe mais.

manage-calendar-dav-shared-with-you = { $who } compartilhou “{ $name }” com você. Aceite em Ajustes → Agenda.

manage-calendar-this-calendar-keeps-no-default-reminders = O servidor desta agenda não guarda lembretes padrão.

manage-memos-the-server-didnt-keep-the-note = O servidor não guardou a nota.

manage-expiry-end-of-today = Fim do dia

manage-expiry-end-of-tomorrow = Fim de amanhã

manage-expiry-end-of-the-week = Fim da semana

manage-expiry-in-a-week = Em uma semana

manage-expiry-in-a-month = Em um mês
manage-reactions-not-an-emoji = Uma reação deve ser um único emoji
