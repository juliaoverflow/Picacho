# Picacho in Brazilian Portuguese: a community translation of locales/en/sync.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

sync-auth-dns-isnt-available = O DNS não está disponível

sync-auth-dns-didnt-answer-in-time = O DNS não respondeu a tempo

sync-auth-s-mail-servers-dns-records-fail = Os registros DNS dos servidores de e-mail de { $domain } falham na validação DNSSEC

sync-auth-s-dane-records-fail-dnssec-validation = Os registros DANE de { $host } falham na validação DNSSEC, então os e-mails para { $domain } não podem ser entregues com segurança

sync-auth-not-an-address = Não é um endereço

sync-caldav-the-calendar-server-didnt-list-your = O servidor de agenda não listou suas tarefas.

sync-caldav-the-server-couldnt-say-when-free = O servidor não conseguiu informar quando { $people } { $count ->
        [one] está livre
       *[other] estão livres
    }.

sync-caldav-the-servers-answer-couldnt-be-read = Não foi possível ler a resposta do servidor.

sync-caldav-the-time-asked-about-ends-before = O horário consultado termina antes de começar.

sync-caldav-this-calendar-takes-at-most-guests = Esta agenda aceita no máximo { $most } convidados por evento.

sync-caldav-this-calendar-doesnt-take-events-at = Esta agenda não aceita eventos nessa data.

sync-caldav-this-calendar-takes-at-most-repeats = Esta agenda aceita no máximo { $most } repetições de um evento. Dê um fim às repetições.

sync-caldav-the-event-has-no-identifier = O evento não tem identificador.

sync-caldav-this-event-is-too-large-for = Este evento é grande demais para a agenda (no máximo { $kilobytes } KB). Reduza as notas ou remova convidados.

sync-caldav-give-the-calendar-a-name = Dê um nome à agenda.

sync-caldav-save-the-event-before-attaching-files = Salve o evento antes de anexar arquivos.

sync-caldav-this-calendar-server-cant-keep-attachments = Este servidor de agenda não consegue guardar anexos.

sync-caldav-this-event-has-as-many-attachments = Este evento tem tantos anexos quanto o servidor permite ({ $most }).

sync-caldav-this-attachment-isnt-kept-by-the = Este anexo não é guardado pelo servidor de agenda.

sync-caldav-this-event-has-no-resource-name = Este evento não tem nome de recurso.
sync-caldav-this-calendar-server-cant-show-one-event = Este servidor de agenda não consegue mostrar um evento em várias agendas.

sync-caldav-this-file-is-too-large-to-mb = Este arquivo é grande demais para anexar a este evento (no máximo { $megabytes } MB).

sync-caldav-this-file-is-too-large-to-kb = Este arquivo é grande demais para anexar a este evento (no máximo { $kilobytes } KB).

sync-carddav-write-something-to-look-for = Escreva algo para buscar.

sync-carddav-no-resource-name = Este contato não tem um nome no servidor pelo qual possa ser movido.

sync-carddav-give-the-address-book-a-name = Dê um nome à lista de contatos.

sync-carddav-no-address-book-on-the-server = Nenhuma lista de contatos no servidor aceita novos contatos.

sync-carddav-this-contact-is-too-large-for = Este contato é grande demais para a lista de contatos (no máximo { $kilobytes } KB). Use uma foto menor.

sync-dav-the-servers-answer-couldnt-be-read = Não foi possível ler a resposta do servidor.

sync-dav-couldnt-reach = Não foi possível acessar { $host }

sync-dav-the-server-is-out-of-storage = O servidor está sem armazenamento para a sua conta. Libere espaço lá e tente novamente.

sync-dav-the-server-didnt-accept-the-user = O servidor não aceitou o nome de usuário e a senha.

sync-dav-this-was-changed-on-the-server = Isto foi alterado no servidor nesse meio-tempo. Leia-o novamente e tente de novo.

sync-dav-the-server-sent-picacho-to-an = O servidor enviou o Picacho para um endereço sem criptografia.

sync-dav-the-server-sent-picacho-to-outside = O servidor enviou o Picacho para { $host }, fora do domínio dele; informe esse endereço em vez disso, se estiver correto.

sync-dav-the-server-redirected-too-many-times = O servidor redirecionou vezes demais.

sync-dav-this-server-doesnt-say-where-your = Este servidor não informa onde ficam suas coleções.

sync-dav-this-server-cant-say-when-people = Este servidor não consegue informar quando as pessoas estão livres (sem caixa de saída de agendamento).

sync-dav-the-server-refused = O servidor recusou { $properties }.

sync-dav-the-server-didnt-say-the-saved = O servidor não informou o ETag da versão salva.

sync-dav-the-server-didnt-accept-the-new = O servidor não aceitou o novo nome ou a nova cor.

sync-dav-this-server-has-no-scheduling-inbox = Este servidor não tem caixa de entrada de agendamento.

sync-dav-the-server-has-no-room-for = O servidor não tem espaço para este anexo.

sync-dav-the-server-didnt-change-the-attachment = O servidor não alterou o anexo ({ $status }).

sync-dav-a-copy-or-move-stays-on = Uma cópia ou movimentação fica em um único servidor.

sync-dav-the-server-didnt-all-of-it = { $action ->
        [copy] O servidor não copiou tudo.
       *[move] O servidor não moveu tudo.
    }

sync-dav-the-server-didnt-say-the-locks = O servidor não informou o token do bloqueio.
sync-dav-someone-else-is-editing-this-on = Outra pessoa está editando isto no servidor. Tente novamente quando ela terminar.

sync-dav-the-servers-answer-is-too-large = A resposta do servidor é grande demais.

sync-dav-the-servers-changes-came-without-a = As alterações do servidor vieram sem um token de sincronização.

sync-dav-enter-the-servers-address = Informe o endereço do servidor.

sync-dav-the-servers-address-isnt-valid = O endereço do servidor não é válido.

sync-dav-the-servers-address-must-start-with = O endereço do servidor deve começar com https://.

sync-dav-this-server-doesnt-list-any-for = Este servidor não lista nenhum para a sua conta.

sync-dav-nothing-was-found-on-the-server = Nada foi encontrado no servidor para a sua conta.

sync-dav-the-server-no-longer-knows-what = O servidor não sabe mais o que mudou desde a última sincronização.

sync-dav-the-server = o servidor

sync-dav-another-server = outro servidor

sync-dav-this-file-is-larger-than-the = Este arquivo é maior do que o servidor de agenda aceita.

sync-dav-this-event-has-as-many-attachments = Este evento tem tantos anexos quanto o servidor permite.

sync-dav-that-attachment-is-no-longer-on = Esse anexo não está mais no evento. Leia-o novamente.

sync-dav-that-occurrence-isnt-part-of-the = Essa ocorrência não faz parte do evento.

sync-dav-the-calendar-server-refused-the-attachment = O servidor de agenda recusou o anexo.

sync-dav-the-server-doesnt-allow-this-change = O servidor não permite esta alteração.

sync-dav-another-address = outro endereço

sync-dav-the-server-has-no-such-item = O servidor não tem esse item (404).

sync-dav-the-server-answered = O servidor respondeu { $status }.

sync-dav-the-server-is-busy-seconds = O servidor está ocupado; tente novamente em { $seconds ->
        [one] { $seconds } segundo
       *[other] { $seconds } segundos
    }.

sync-dav-the-server-is-busy-minutes = O servidor está ocupado; tente novamente em { $minutes ->
        [one] { $minutes } minuto
       *[other] { $minutes } minutos
    }.

sync-dav-the-server-moved-this-to = O servidor moveu isto para { $host }.

sync-dsn-status = { $action ->
        [failed] { $recipient } não pôde ser entregue.
        [delayed] { $recipient } está atrasado; o servidor ainda está tentando.
        [delivered] { $recipient } foi entregue.
        [relayed] { $recipient } foi repassado a um servidor que não informa a entrega.
        [expanded] { $recipient } foi entregue e repassado a outros endereços.
        [transferred] { $recipient } foi repassado a outro servidor que rastreia e-mails.
        [opaque] { $recipient } pode ou não ter chegado a este servidor; ele não diz.
       *[other] { $recipient } tem um status desconhecido.
    }

sync-dsn-status-why = { $action ->
        [failed] { $recipient } não pôde ser entregue: { $why }.
       *[delayed] { $recipient } está atrasado; o servidor ainda está tentando: { $why }.
    }

sync-fido-proton-didnt-say-which-security-keys = O Proton não informou quais chaves de segurança usar.

sync-fido-proton-sent-no-challenge = O Proton não enviou desafio.

sync-fido-proton-didnt-name-itself-for-the = O Proton não se identificou para a chave.

sync-fido-proton-asked-for-a-security-key = O Proton pediu uma chave de segurança para { $rp_id }, que não é o Proton.

sync-fido-this-security-key-is-locked-after = Esta chave de segurança está bloqueada após PINs errados demais. Desconecte-a e conecte-a novamente, ou redefina-a.

sync-fido-the-security-key-wasnt-touched-in = A chave de segurança não foi tocada a tempo. Tente novamente.

sync-fido-using-the-security-key-was-cancelled = O uso da chave de segurança foi cancelado.

sync-fido-picacho-isnt-allowed-to-use-bluetooth = O Picacho não tem permissão para usar Bluetooth ou chaves de segurança USB aqui. Permita nos ajustes do sistema e tente novamente.

sync-fido-a-passkey-on-another-device-needs = Uma chave de acesso em outro dispositivo precisa do Bluetooth ativado, aqui e lá, para saber que está por perto. Ative o Bluetooth (e permita que o Picacho o use em Ajustes → Privacidade e segurança → Bluetooth), ou use uma chave de segurança.

sync-fido-a-passkey-on-a-phone-needs = Uma chave de acesso em um telefone precisa do Bluetooth neste computador, para saber que o telefone está por perto. Ative o Bluetooth, ou use uma chave de segurança.

sync-fido-that-key-or-passkey-isnt-registered = Essa chave ou chave de acesso não está registrada nesta conta Proton. Use outra, ou o código do seu app autenticador.

sync-fido-the-connection-to-the-security-key = A conexão com a chave de segurança foi perdida. Mantenha-a no lugar até terminar e tente novamente.

sync-fido-the-security-key-or-passkey-didnt = A chave de segurança ou chave de acesso não funcionou ({ $error }).

sync-fido-windows-hello-isnt-available-on-this = O Windows Hello não está disponível nesta versão do Windows.

sync-fido-that-security-key-couldnt-be-used = Não foi possível usar essa chave de segurança. Mantenha-a no lugar até terminar, ou tente outra.

sync-fido-no-security-key-was-found-plug = Nenhuma chave de segurança foi encontrada. Conecte uma e tente novamente.

sync-fido-flatpak-cant-see-security-keys = Nenhuma chave de segurança foi encontrada: este Flatpak não enxerga chaves de segurança USB a menos que você o deixe ver seus dispositivos. Execute `flatpak override --user --device=all tech.pinal.picacho`, inicie o Picacho novamente e tente de novo.

sync-fido-sign-in-cancelled = Login cancelado.

sync-fido-your-phone-didnt-connect-in-time = Seu telefone não se conectou a tempo. Tente novamente, com o Bluetooth ativado nos dois dispositivos.

sync-fido-proton-named-itself-oddly-for-the = O Proton se identificou de forma estranha para a chave.

sync-fido-windows-hello-stopped-unexpectedly = O Windows Hello parou inesperadamente ({ $error }).

sync-fido-that-security-key-couldnt-be-used-2 = Não foi possível usar essa chave de segurança. Segure-a no lugar até terminar, ou tente outra.

sync-fido-use-a-security-key = Usar uma chave de segurança

sync-fido-use-a-passkey = Usar uma chave de acesso

sync-fido-use-a-passkey-on-another-device = Usar uma chave de acesso em outro dispositivo

sync-fido-use-a-passkey-on-your-phone = Usar uma chave de acesso no seu telefone

sync-fido-use-a-passkey-or-security-key = Usar uma chave de acesso ou chave de segurança

sync-fido-connecting-to-your-phone = Conectando ao seu telefone…

sync-fido-confirm-the-sign-in-on-your = Confirme o login no seu telefone.

sync-fido-talking-to-your-phone = Conversando com o seu telefone…

sync-fido-that-pin-isnt-right-enter-your = Esse PIN não está certo. Informe o PIN da sua chave de segurança.

sync-fido-this-security-key-has-a-pin = Esta chave de segurança tem um PIN. Informe-o para usar a chave.

sync-fido-that-pin-isnt-the-right-length = Esse PIN não tem o tamanho certo. Informe o PIN da sua chave de segurança.

sync-fido-plug-in-your-security-key-or = Conecte sua chave de segurança, ou ative o NFC para encostá-la no telefone…

sync-fido-plug-in-your-security-key = Conecte sua chave de segurança…

sync-fido-keep-holding-your-security-key = Continue segurando sua chave de segurança…

sync-fido-that-security-key-couldnt-be-used-3 = Não foi possível usar essa chave de segurança.

sync-fido-the-security-key-didnt-sign-in = A chave de segurança não fez o login.

sync-forwarding-enter-the-servers-address-like-https = Informe o endereço do servidor, como https://…

sync-forwarding-the-server-must-use-https = O servidor deve usar https://.

sync-forwarding-enter-an-api-key = Informe uma chave de API.

sync-forwarding-the-api-key-has-a-line = A chave de API tem uma quebra de linha.

sync-forwarding-could-not-reach = Não foi possível acessar { $label }

sync-forwarding-did-not-accept-the-api-key = { $label } não aceitou a chave de API. Verifique-a e tente novamente.

sync-forwarding-answered = { $label } respondeu { $status }{ $detail }

sync-forwarding-sent-a-reply-picacho-cant-read = { $label } enviou uma resposta que o Picacho não consegue ler

sync-forwarding-firefox-relay-sent-an-unexpected-reply = O Firefox Relay enviou uma resposta inesperada

sync-forwarding-simplelogin-wont-make-more-aliases-on = O SimpleLogin não criará mais aliases neste plano.

sync-forwarding-simplelogin-no-longer-offers-that-domain = O SimpleLogin não oferece mais esse domínio. Escolha outro.

sync-forwarding-simplelogin-has-no-mailbox-to-forward = O SimpleLogin não tem caixa de correio para a qual encaminhar o alias

sync-forwarding-the-new-alias-was-made-but = O novo alias foi criado, mas o endereço dele estava ausente da resposta

sync-forwarding-answered-2 = { $label } respondeu { $status }

sync-forwarding-simplelogin-did-not-change-the-alias = O SimpleLogin não alterou o alias

sync-forwarding-only-simplelogin-has-reverse-aliases = Somente o SimpleLogin tem aliases reversos

sync-forwarding-listing-the-reverse-aliases-failed = Falha ao listar os aliases reversos

sync-forwarding-only-simplelogin-lists-an-aliass-activity = Somente o SimpleLogin lista a atividade de um alias

sync-forwarding-reading-the-aliass-activity-failed = Falha ao ler a atividade do alias

sync-forwarding-only-simplelogin-contacts-can-be-blocked = Somente contatos do SimpleLogin podem ser bloqueados

sync-forwarding-simplelogin-did-not-say-whether-the = O SimpleLogin não informou se o contato está bloqueado

sync-forwarding-only-simplelogin-contacts-can-be-deleted = Somente contatos do SimpleLogin podem ser excluídos

sync-forwarding-simplelogin-did-not-give-an-address = O SimpleLogin não forneceu um endereço para o contato

sync-forwarding-firefox-relay-aliases-have-no-display = Os aliases do Firefox Relay não têm nome de exibição

sync-forwarding-firefox-relay-aliases-cant-be-pinned = Os aliases do Firefox Relay não podem ser fixados

sync-forwarding-an-alias-needs-somewhere-to-forward = Um alias precisa de um lugar para onde encaminhar.

sync-forwarding-firefox-relay-forwards-to-your-accounts = O Firefox Relay encaminha para o endereço da sua conta

sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = Somente o SimpleLogin criptografa e-mails encaminhados por alias

sync-forwarding-simplelogin-did-not-give-an-address-2 = O SimpleLogin não forneceu um endereço para escrever para { $contact }

sync-gss-kerberos-sign-in-failed-get-a = O login por Kerberos falhou: { $detail }. Obtenha primeiro um tíquete para o seu realm (kinit, ou entre no seu domínio) e tente novamente.

sync-gss-this-computer-has-no-kerberos-gss = Este computador não tem biblioteca Kerberos (GSS-API){ $detail }. Instale o pacote Kerberos do seu sistema (krb5 ou heimdal).

sync-gss-the-kerberos-library-lacks = A biblioteca Kerberos não tem { $function }

sync-gss-the-kerberos-library-doesnt-name-host = A biblioteca Kerberos não nomeia serviços baseados em host

sync-gss-the-kerberos-library-has-no-host = A biblioteca Kerberos não tem tipo de nome de serviço baseado em host.

sync-gss-the-kerberos-sign-in-was-already = O login por Kerberos já estava concluído.

sync-gss-the-servers-kerberos-answer-was-replayed = A resposta Kerberos do servidor foi repetida ou fora de ordem; não conectado.

sync-gss-the-server-didnt-prove-it-is = O servidor não provou ser o serviço que afirma ser (sem autenticação mútua Kerberos); não conectado.

sync-gss-the-kerberos-sign-in-has-no = O login por Kerberos não tem proteção de integridade; não conectado.

sync-gss-the-kerberos-sign-in-isnt-complete = O login por Kerberos não está concluído.

sync-gss-the-servers-kerberos-message-couldnt-be = Não foi possível ler a mensagem Kerberos do servidor: { $error }

sync-gss-picacho-couldnt-sign-its-kerberos-answer = O Picacho não conseguiu assinar a resposta Kerberos dele: { $error }

sync-gss-the-servers-kerberos-message-couldnt-be-2 = Não foi possível ler a mensagem Kerberos do servidor (SSPI { $status }).

sync-gss-the-servers-kerberos-message-couldnt-be-3 = Não foi possível ler a mensagem Kerberos do servidor.

sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = O Picacho não conseguiu assinar a resposta Kerberos dele (SSPI { $status }).

sync-gss-kerberos-sign-in-isnt-available-on = O login por Kerberos não está disponível em telefones e tablets.

sync-gss-windows-has-no-kerberos-credentials-for = O Windows não tem credenciais Kerberos para você (SSPI { $status })

sync-gss-sspi-refused = O SSPI recusou ({ $status })

sync-ical-this-invitation-has-no-identifier-to = Este convite não tem identificador para responder.

sync-ical-this-invitation-doesnt-say-who-to = Este convite não informa a quem responder.

sync-ical-the-time-proposed-ends-before-it = O horário proposto termina antes de começar.

sync-ical-accepted = Aceito

sync-ical-tentatively-accepted = Aceito provisoriamente

sync-ical-declined = Recusado

sync-ical-invitation = Convite

sync-ical-delegated = Delegado

sync-ical-completed = Concluído

sync-ical-in-progress = Em andamento
sync-ical-failed = Falhou

sync-ical-join = Participar
sync-ical-join-meeting = Entrar na reunião
sync-ical-join-service = Entrar: { $service }

sync-ical-where = Onde

sync-ical-categories = Categorias

sync-ical-privacy = Privacidade

sync-ical-confidential = Confidencial

sync-ical-private = Privado

sync-ical-min-before = { $how ->
        [email] e-mail { $minutes } min antes
        [sound] som { $minutes } min antes
       *[other] outro { $minutes } min antes
    }

sync-ical-min-after = { $how ->
        [email] e-mail { $minutes } min depois
        [sound] som { $minutes } min depois
       *[other] outro { $minutes } min depois
    }

sync-ical-more-every-min = { $reminder }, mais { $repeat } a cada { $minutes } min

sync-ical-reminders = Lembretes

sync-ical-all-day = { $date }, o dia todo

sync-ical-every = { $unit ->
        [day] { $interval ->
            [1] Todo dia
           *[other] A cada { $interval } dias
        }
        [week] { $interval ->
            [1] Toda semana
           *[other] A cada { $interval } semanas
        }
        [month] { $interval ->
            [1] Todo mês
           *[other] A cada { $interval } meses
        }
       *[year] { $interval ->
            [1] Todo ano
           *[other] A cada { $interval } anos
        }
    }

sync-ical-month-name = { $month ->
        [1] janeiro
        [2] fevereiro
        [3] março
        [4] abril
        [5] maio
        [6] junho
        [7] julho
        [8] agosto
        [9] setembro
        [10] outubro
        [11] novembro
       *[12] dezembro
    }

sync-ical-in-months = em { $months }

sync-ical-on-the-nth-kind-of-day = no { $pos ->
        [-1] último
        [1] primeiro
        [2] segundo
        [3] terceiro
        [4] quarto
       *[other] { $pos }º
    } { $kind ->
        [weekday] dia útil
       *[weekend] dia de fim de semana
    }

sync-ical-weekday-name = { $day ->
        [0] segunda-feira
        [1] terça-feira
        [2] quarta-feira
        [3] quinta-feira
        [4] sexta-feira
        [5] sábado
       *[6] domingo
    }

sync-ical-nth-weekday = { $pos ->
        [0] { $day }
        [-1] última { $day }
        [1] primeira { $day }
        [2] segunda { $day }
        [3] terceira { $day }
        [4] quarta { $day }
       *[other] { $day } nº { $pos }
    }

sync-ical-month-day = { $kind ->
        [last] o último dia
        [before-end] { $before_end ->
            [one] { $before_end } dia antes do fim
           *[other] { $before_end } dias antes do fim
        }
       *[day] dia { $day }
    }

sync-ical-on-days = em { $days }

sync-ical-times = { $count ->
        [one] { $count } vez
       *[other] { $count } vezes
    }

sync-ical-until = até { $date }

sync-ical-repeat-detail = { $repeat } { $detail }

sync-ical-repeat-end = { $repeat }, { $end }

sync-imap-imap-tls-handshake-failed = Falha no handshake TLS do IMAP: { $error }

sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } não oferece login por Kerberos (AUTH=GSSAPI). Desative o Kerberos desta conta para usar uma senha.

sync-imap-offers-no-sign-in-method-picacho = { $host } não oferece método de login que o Picacho aceite.

sync-imap-imap-authentication-failed = Falha na autenticação IMAP
sync-imap-session-cant-send-command = Não é possível enviar esse comando ao servidor.
sync-imap-session-idle-refused = O servidor se recusou a aguardar novos e-mails (IDLE).
sync-imap-session-cant-send-sign-in = Não é possível enviar o nome de login ou a senha a este servidor.
sync-imap-session-sign-in-too-many-steps = O login exigiu etapas demais.

sync-imap-the-server-refused-the-token = O servidor recusou o token ({ $reason })

sync-imap-imap-server-rejected-connection = O servidor IMAP rejeitou a conexão

sync-imap-the-imap-server-refused-capability = O servidor IMAP recusou CAPABILITY

sync-imap-the-imap-servers-reply-is-too = A resposta do servidor IMAP é longa demais

sync-imap-the-imap-server-closed-the-connection = O servidor IMAP fechou a conexão

sync-imap-is-no-longer-on-the-server = “{ $name }” não está mais no servidor.

sync-imap-is-one-of-the-mailboxs-standard = “{ $name }” é uma das pastas padrão da caixa de correio e não pode ser excluída.

sync-imap-has-folders-inside-it-delete-those = “{ $name }” tem pastas dentro dela. Exclua-as primeiro.

sync-imap-enter-a-name-for-the-folder = Informe um nome para a pasta.

sync-imap-folder-names-cant-contain-line-breaks = Nomes de pasta não podem conter quebras de linha nem caracteres de controle.

sync-imap-folder-names-cant-contain-or = Nomes de pasta não podem conter * nem %.

sync-imap-folder-names-cant-contain = Nomes de pasta não podem conter “{ $delimiter }”.

sync-imap-that-folder-name-is-too-long = Esse nome de pasta é longo demais.

sync-imap-is-the-name-of-a-standard = “{ $label }” é o nome de uma pasta padrão. Escolha outro nome.

sync-imap-theres-already-a-folder-named-there = Já existe uma pasta chamada “{ $label }” lá.

sync-imap-is-no-longer-on-the-server-2 = “{ $folder }” não está mais no servidor.

sync-imap-folders-cant-be-made-inside = Não é possível criar pastas dentro de “{ $folder }”.

sync-imap-the-server-doesnt-allow-folders-inside = O servidor não permite pastas dentro de “{ $folder }”.

sync-imap-is-one-of-the-mailboxs-standard-2 = “{ $folder }” é uma das pastas padrão da caixa de correio e não pode ser renomeada.

sync-imap-all-mail-is-not-a-folder = Todos os e-mails não é uma pasta no servidor.

sync-imap-the-server-has-no-folder = O servidor não tem pasta { $label }.

sync-imap-invalid-imap-starttls-response = Resposta STARTTLS do IMAP inválida

sync-imap-imap-starttls-was-rejected-credentials-were = O STARTTLS do IMAP foi recusado; sua senha não foi enviada

sync-imap-unexpected-data-following-starttls = Dados inesperados após o STARTTLS

sync-imap-rights-are-written-as-letters-rfc = Os direitos são escritos como letras (RFC 4314 §2.1), como “lrs”.

sync-imap-enter-a-name-for-the-label = Informe um nome para a etiqueta.

sync-imap-labels-on-this-server-cant-contain = As etiquetas neste servidor não podem conter espaços, acentos nem ( ) {"{"} {"}"} % * " \ ]. Tente “{ $suggestion }”.

sync-imap-is-used-by-mail-apps-themselves = “{ $label }” é usada pelos próprios apps de e-mail. Escolha outro nome.

sync-imap-is-one-of-gmails-own-labels = “{ $label }” é uma das etiquetas próprias do Gmail.

sync-imap-invalid-mailbox-name-from-the-server = Nome de caixa de correio inválido vindo do servidor

sync-imap-the-server-did-not-supply-a = O servidor não enviou um UIDVALIDITY válido; os e-mails daqui são mantidos.

sync-imap-invalid-imap-fetch = FETCH do IMAP inválido

sync-imap-invalid-imap-response = Resposta IMAP inválida

sync-imap-the-message-is-too-large-for = A mensagem é grande demais para este servidor.

sync-imap-a-folder-with-that-name-already = Já existe uma pasta com esse nome.

sync-imap-that-folder-doesnt-exist-on-the = Essa pasta não existe mais no servidor.

sync-imap-the-folder-doesnt-exist-on-the = A pasta não existe no servidor; crie-a primeiro.

sync-imap-this-account-isnt-allowed-to-do = Esta conta não tem permissão para fazer isso aqui.

sync-imap-someone-or-something-else-is-using = Alguém ou algo mais está usando essa pasta agora; tente novamente em instantes.

sync-imap-the-server-cant-do-that-its = O servidor não consegue fazer isso (as regras dele não permitem).

sync-imap-that-goes-past-one-of-the = Isso ultrapassa um dos limites do servidor.

sync-imap-some-of-those-messages-were-deleted = Algumas dessas mensagens foram excluídas nesse meio-tempo.

sync-imap-the-server-says-that-folder-is = O servidor diz que essa pasta está danificada; pergunte ao administrador dele.

sync-imap-the-server-failed-try-again-later = O servidor falhou; tente novamente mais tarde.

sync-imap-the-server-wants-an-encrypted-connection = O servidor exige uma conexão criptografada para isso.

sync-imap-the-server-asks-you-to-contact = O servidor pede que você entre em contato com o administrador dele.

sync-imap-delete-the-folders-inside-it-first = Exclua primeiro as pastas dentro dela.

sync-imap-that-folder-can-only-be-read = Essa pasta só pode ser lida, não alterada.

sync-imap-this-folder-cant-keep-message-numbers = Esta pasta não consegue manter números de mensagem; ela pode ser lida de novo por inteiro.

sync-imap-the-server-cant-search-for-text = O servidor não consegue buscar texto nesse alfabeto.

sync-imap-ext-the-server-only-accepts-utf-8 = O servidor só aceita sessões UTF-8 e se recusou a ativar uma.

sync-imap-ext-the-server-only-accepts-utf-8-2 = O servidor só aceita sessões UTF-8 e não ativou uma.

sync-imap-ext-invalid-imap-sequence-set = Conjunto de sequência IMAP inválido

sync-imap-ext-invalid-imap-uid-0 = UID 0 do IMAP inválido

sync-imap-ext-the-servers-search-result-is-too = O resultado da busca do servidor é grande demais

sync-imap-ext-invalid-imap-search = Busca IMAP inválida

sync-imap-ext-invalid-imap-uid-in-search-response = UID do IMAP inválido na resposta da busca

sync-imap-ext-invalid-imap-sort-response = Resposta SORT do IMAP inválida

sync-imap-ext-invalid-imap-thread-response = Resposta THREAD do IMAP inválida

sync-imap-ext-invalid-metadata-entry = Entrada METADATA inválida

sync-imap-ext-the-server-didnt-describe-this-messages = O servidor não descreveu as partes desta mensagem.

sync-imap-ext-invalid-imap-section = Seção IMAP inválida

sync-imap-ext-this-part-is-larger-than-picacho = Esta parte é maior do que o Picacho baixa ({ $megabytes } MB).

sync-imap-ext-the-message-no-longer-exists-on = A mensagem não existe mais no servidor

sync-imap-ext-the-server-named-an-invalid-transfer = O servidor indicou uma codificação de transferência inválida.

sync-imap-ext-this-connection-cant-send-text-with = Esta conexão não consegue enviar texto com acentos para a busca do servidor.
sync-imap-extra-this-connection-cant-send-this-note = Esta conexão não consegue enviar ao servidor uma nota de várias linhas ou com acentos.

sync-jmap-the-jmap-server-sent-picacho-on = O servidor JMAP enviou o Picacho para { $target } sem https://, então não foi seguido.

sync-jmap-the-jmap-server-sent-picacho-on-2 = O servidor JMAP enviou o Picacho para { $target }; informe esse endereço como servidor em vez disso.

sync-jmap-jmap-failed = { $what ->
        [sign-in] O login JMAP falhou
        [download] O download JMAP falhou
        [upload] O envio JMAP falhou
        [event-stream] O fluxo de eventos JMAP falhou
       *[request] A solicitação JMAP falhou
    }

sync-jmap-the-jmap-server-answered = O servidor JMAP respondeu { $status }: { $detail }

sync-jmap-enter-your-password-or-api-token = Informe sua senha ou token de API.

sync-jmap-your-sign-in-expired-reconnect-the = Seu login expirou. Reconecte a conta.

sync-jmap-the-jmap-server-redirected-without-saying = O servidor JMAP redirecionou sem dizer para onde.

sync-jmap-the-jmap-server-didnt-accept-the = O servidor JMAP não aceitou o login. Verifique a senha, ou use um token de API se o servidor pedir um.

sync-jmap-doesnt-offer-jmap-no-well-known = { $host } não oferece JMAP (sem /.well-known/jmap).

sync-jmap-couldnt-read-the-jmap-servers-session = Não foi possível ler a sessão do servidor JMAP.

sync-jmap-the-jmap-servers-session-isnt-json = A sessão do servidor JMAP não é um JSON que o Picacho consiga ler.

sync-jmap-the-jmap-server-redirected-too-many = O servidor JMAP redirecionou vezes demais.

sync-jmap-this-jmap-server-doesnt-offer-mail = Este servidor JMAP não oferece e-mail.

sync-jmap-this-jmap-account-has-no-mail = Esta conta JMAP não tem e-mail.

sync-jmap-this-shared-mail-account-is-no = Esta conta de e-mail compartilhada não é mais compartilhada com você.

sync-jmap-the-jmap-session-has-no = A sessão JMAP não tem { $key }.

sync-jmap-the-jmap-sessions-isnt-an-address = { $key } da sessão JMAP não é um endereço.

sync-jmap-the-jmap-servers-doesnt-use-https = { $key } do servidor JMAP não usa https://.

sync-jmap-this-jmap-server-takes-only-method = { $max_calls ->
        [one] Este servidor JMAP aceita apenas uma chamada de método por vez.
       *[other] Este servidor JMAP aceita apenas { $max_calls } chamadas de método por vez.
    }

sync-jmap-this-request-is-larger-than-the = Esta solicitação é maior do que o servidor JMAP aceita (no máximo { $max_request } bytes).

sync-jmap-the-jmap-server-no-longer-accepts = O servidor JMAP não aceita mais o login.

sync-jmap-couldnt-read-the-jmap-servers-reply = Não foi possível ler a resposta do servidor JMAP.

sync-jmap-the-jmap-servers-reply-isnt-json = A resposta do servidor JMAP não é JSON.

sync-jmap-the-jmap-servers-reply-has-no = A resposta do servidor JMAP não tem respostas de método.

sync-jmap-the-jmap-server-didnt-answer = O servidor JMAP não respondeu { $name }.

sync-jmap-the-jmap-servers-mailboxes-arent-in = As caixas de correio do servidor JMAP não estão em um formato que o Picacho consiga ler.

sync-jmap-this-server-takes-folder-names-of = Este servidor aceita nomes de pasta de até { $max_size_mailbox_name } bytes.

sync-jmap-this-server-makes-new-folders-only = Este servidor cria novas pastas somente dentro de outras.

sync-jmap-you-may-not-make-folders-inside = Você não pode criar pastas dentro de “{ $name }”.

sync-jmap-this-server-takes-folders-only-deep = Este servidor aceita pastas com apenas { $most } níveis de profundidade.

sync-jmap-the-server-didnt-make-the-folder = O servidor não criou a pasta: { $error }

sync-jmap-the-server-didnt-say-which-folder = O servidor não informou qual pasta criou.

sync-jmap-you-may-not-the-folder = { $what ->
        [rename] Você não pode renomear a pasta “{ $name }”.
        [move] Você não pode mover a pasta “{ $name }”.
       *[subscribe] Você não pode assinar a pasta “{ $name }”.
    }

sync-jmap-the-server-didnt-the-folder = { $what ->
        [rename] O servidor não renomeou a pasta: { $error }
        [move] O servidor não moveu a pasta: { $error }
       *[subscribe] O servidor não assinou a pasta: { $error }
    }

sync-jmap-you-may-not-delete-the-folder = Você não pode excluir a pasta “{ $name }”.

sync-jmap-the-folder-still-has-mail-in = A pasta ainda tem e-mails. Mova ou exclua primeiro os e-mails dela.

sync-jmap-the-folder-has-folders-inside-it = A pasta tem pastas dentro dela. Exclua-as primeiro.

sync-jmap-the-server-didnt-delete-the-folder = O servidor não excluiu a pasta: { $error }

sync-jmap-the-jmap-server-didnt-answer-the = O servidor JMAP não respondeu à consulta.

sync-jmap-the-jmap-servers-messages-arent-in = As mensagens do servidor JMAP não estão em um formato que o Picacho consiga ler.

sync-jmap-you-may-not-put-messages-in = Você não pode colocar mensagens na pasta “{ $name }”.

sync-jmap-the-server-didnt-change = O servidor não alterou { $count ->
        [one] { $count } mensagem
       *[other] { $count } mensagens
    }: { $reasons }

sync-jmap-the-server-didnt-delete = O servidor não excluiu { $count ->
        [one] { $count } mensagem
       *[other] { $count } mensagens
    }: { $reasons }

sync-jmap-message-no-longer-exists-on-the = A mensagem não existe mais no servidor

sync-jmap-message-exceeds-the-download-limit = A mensagem excede o limite de download.

sync-jmap-jmap-download-failed = O download JMAP falhou

sync-jmap-the-jmap-download-address-isnt-an = O endereço de download JMAP não é um endereço.

sync-jmap-the-jmap-server-redirected-the-download = O servidor JMAP redirecionou o download sem dizer para onde.

sync-jmap-the-jmap-server-redirected-the-download-2 = O servidor JMAP redirecionou o download para um endereço que não é https://.

sync-jmap-the-jmap-server-redirected-the-download-3 = O servidor JMAP redirecionou o download vezes demais.

sync-jmap-the-message-is-larger-than-the = A mensagem é maior do que o servidor aceita.

sync-jmap-couldnt-read-the-jmap-servers-answer = Não foi possível ler a resposta do servidor JMAP ao envio.

sync-jmap-the-jmap-uploads-reply-isnt-json = A resposta do envio JMAP não é JSON.

sync-jmap-the-jmap-server-didnt-say-where = O servidor JMAP não informou para onde o envio foi.

sync-jmap-this-server-keeps-a-message-in = { $most ->
        [one] Este servidor guarda uma mensagem em no máximo { $most } pasta.
       *[other] Este servidor guarda uma mensagem em no máximo { $most } pastas.
    }

sync-jmap-the-attachments-are-larger-than-this = Os anexos são maiores do que este servidor envia (no máximo { $megabytes } MB).

sync-jmap-this-jmap-server-doesnt-send-mail = Este servidor JMAP não envia e-mails.

sync-jmap-the-jmap-servers-identities-arent-in = As identidades do servidor JMAP não estão em um formato que o Picacho consiga ler.

sync-jmap-this-jmap-server-cant-promise-this = Este servidor JMAP não consegue prometer que esta mensagem permanece criptografada até o fim (ele não oferece REQUIRETLS), então ela não foi enviada. Desative Exigir criptografia em trânsito (Ajustes → Envio) para enviá-la mesmo assim.

sync-jmap-this-jmap-server-cant-hold-a = Este servidor JMAP não consegue reter uma mensagem por tanto tempo antes de enviá-la.

sync-jmap-the-time-to-send-is-out = O horário de envio está fora do intervalo.

sync-jmap-the-account-has-neither-a-drafts = A conta não tem pasta Rascunhos nem Enviados a partir da qual enviar.

sync-jmap-the-jmap-server-didnt-answer-the-2 = O servidor JMAP não respondeu ao envio.

sync-jmap-the-server-didnt-send-the-message = O servidor não enviou a mensagem.

sync-jmap-the-server-didnt-send-the-message-2 = O servidor não enviou a mensagem: { $error }

sync-jmap-the-server-didnt-say-whether-it = O servidor não informou se enviou a mensagem.

sync-jmap-the-server-kept-its-record-of = O servidor manteve o registro do envio: { $error }

sync-jmap-the-server-couldnt-take-the-message = O servidor não conseguiu recolher a mensagem: { $error }

sync-jmap-the-server-didnt-change-the-sending = O servidor não alterou o endereço de envio: { $error }

sync-jmap-the-server-doesnt-let-this-account = O servidor não permite que esta conta envie como { $email }.

sync-jmap-the-server-didnt-add-the-sending = O servidor não adicionou o endereço de envio: { $error }

sync-jmap-the-server-didnt-say-which-sending = O servidor não informou qual endereço de envio adicionou.

sync-jmap-the-server-didnt-remove-the-sending = O servidor não removeu o endereço de envio: { $error }

sync-jmap-the-jmap-servers-reading-of-the = A leitura da mensagem pelo servidor JMAP não está em um formato que o Picacho consiga ler.

sync-jmap-the-server-didnt-take-the-data = O servidor não aceitou os dados: { $error }

sync-jmap-the-server-didnt-say-where-it = O servidor não informou onde guardou os dados.

sync-jmap-the-servers-data-isnt-base64 = Os dados do servidor não são base64.

sync-jmap-the-servers-data-doesnt-match-its = Os dados do servidor não correspondem ao digest dele; foram alterados no caminho.

sync-jmap-this-jmap-server-cant-send-read = Este servidor JMAP não consegue enviar confirmações de leitura.

sync-jmap-the-server-didnt-send-the-read = O servidor não enviou a confirmação de leitura: { $error }

sync-jmap-the-jmap-servers-away-reply-isnt = A resposta de ausência do servidor JMAP não está em um formato que o Picacho consiga ler.

sync-jmap-this-jmap-server-doesnt-offer-an = Este servidor JMAP não oferece resposta automática de ausência.

sync-jmap-the-server-didnt-save-the-away = O servidor não salvou a resposta de ausência: { $error }

sync-jmap-this-jmap-server-doesnt-push-changes = Este servidor JMAP não envia alterações por push.

sync-jmap-the-jmap-event-stream-answered = O fluxo de eventos JMAP respondeu { $status }.

sync-jmap-the-jmap-event-stream-sent-more = O fluxo de eventos JMAP enviou mais do que um evento pode ser.

sync-jmap-this-jmap-server-doesnt-offer-server = Este servidor JMAP não oferece filtros de servidor (JMAP for Sieve Scripts).

sync-jmap-the-jmap-servers-filter-scripts-arent = Os scripts de filtro do servidor JMAP não estão em um formato que o Picacho consiga ler.

sync-jmap-these-filters-are-larger-than-the = Estes filtros são maiores do que o servidor guarda (no máximo { $most } bytes). Remova algumas regras.

sync-jmap-this-server-takes-filter-names-of = Este servidor aceita nomes de filtro de até { $most } bytes.

sync-jmap-the-filter-server-rejected-the-filters = O servidor de filtros rejeitou os filtros: { $error }

sync-jmap-the-server-keeps-at-most-filter = O servidor guarda no máximo { $most } scripts de filtro, e já tem essa quantidade. Remova um primeiro.

sync-jmap-the-server-didnt-save-the-filters = O servidor não salvou os filtros: { $error }

sync-jmap-the-server-didnt-take-the-message = O servidor não aceitou a mensagem: { $error }

sync-jmap-the-server-didnt-say-where-the = O servidor não informou para onde a mensagem foi.

sync-jmap-the-jmap-server-didnt-answer-2 = O servidor JMAP não respondeu { $method }.

sync-jmap-another-server = outro servidor

sync-jmap-couldnt-reach-the-jmap-server = Não foi possível acessar o servidor JMAP: { $error }

sync-jmap-the-server-didnt-copy-message = O servidor não copiou a mensagem { $id }: { $error }

sync-jmap-the-jmap-event-stream-went-silent = O fluxo de eventos JMAP ficou em silêncio.

sync-jmap-the-jmap-server-is-limiting-requests = O servidor JMAP está limitando as solicitações ({ $status }); a sincronização em segundo plano aguarda um pouco.

sync-jmap-the-jmap-server-refused-the-request = O servidor JMAP recusou a solicitação

sync-jmap-the-jmap-server-refused-method = O servidor JMAP recusou { $method }

sync-jmap-this-account-is-shared-with-you = Esta conta é compartilhada com você somente para leitura, então não pode ser alterada ({ $method }).

sync-jmap-the-jmap-server-cant-say-what = O servidor JMAP não consegue informar o que mudou ({ $method }), então tudo é lido de novo.

sync-jscal-this-jmap-server-has-no-calendars = Este servidor JMAP não tem agendas.

sync-jscal-this-jmap-server-doesnt-keep-those = Este servidor JMAP não guarda isso.

sync-jscal-only-calendars-and-address-books-are = Somente agendas, listas de tarefas e listas de contatos são compartilhadas dessa forma.

sync-jscal-the-server-didnt-share-it = O servidor não compartilhou: { $error }

sync-jscal-this-jmap-server-has-no-directory = Este servidor JMAP não tem diretório de pessoas.

sync-jscal-this-jmap-server-doesnt-share = Este servidor JMAP não compartilha agendas, listas de tarefas nem listas de contatos: ele não tem um diretório de pessoas.

sync-jscal-not-an-id-the-server-gave = Esse não é um id que este servidor forneceu.

sync-jscal-address-books-have-no-free-busy = Listas de contatos são compartilhadas para leitura, ou para leitura e escrita; livre/ocupado é de agenda.

sync-jscal-the-server-no-longer-has-it = O servidor não o tem mais. Leia suas agendas ou listas de contatos novamente.

sync-jscal-its-yours-already = Já é seu: compartilhe-o com outra pessoa.

sync-jscal-the-server-didnt-change-the-event = O servidor não alterou o evento: { $error }

sync-jscal-the-server-didnt-add-the-event = O servidor não adicionou o evento: { $error }

sync-jscal-the-server-didnt-say-which-event = O servidor não informou qual evento adicionou.

sync-jscal-the-server-didnt-remove-the-event = O servidor não removeu o evento.

sync-jscal-the-server-didnt-make-the-calendar = O servidor não criou a agenda: { $error }

sync-jscal-no-calendar-id = Nenhum id de agenda.

sync-jscal-this-jmap-server-has-no-contacts = Este servidor JMAP não tem contatos.

sync-jscal-the-server-didnt-change-the-contact = O servidor não alterou o contato: { $error }

sync-jscal-no-address-book-on-the-server = Nenhuma lista de contatos no servidor aceita novos contatos.

sync-jscal-the-server-didnt-add-the-contact = O servidor não adicionou o contato: { $error }

sync-jscal-no-contact-id = Nenhum id de contato.

sync-jscal-this-contact-isnt-on-the-jmap = Este contato não está no servidor JMAP.

sync-jscal-the-server-didnt-remove-the-contact = O servidor não removeu o contato.

sync-jscal-the-server-didnt-make-the-address = O servidor não criou a lista de contatos: { $error }

sync-jscal-no-address-book-id = Nenhum id de lista de contatos.

sync-jscal-your-calendar-server-cant-say-when = Seu servidor de agenda não consegue informar quando os outros estão livres.

sync-jscal-the-server-didnt-rename-the-calendar = O servidor não renomeou a agenda: { $error }

sync-jscal-the-server-didnt-delete-the-calendar = O servidor não excluiu a agenda: { $error }

sync-jscal-the-server-didnt-rename-the-address = O servidor não renomeou a lista de contatos: { $error }

sync-jscal-the-server-didnt-delete-the-address = O servidor não excluiu a lista de contatos: { $error }

sync-jscal-this-jmap-server-doesnt-offer-calendars = Este servidor JMAP não oferece agendas.

sync-jscal-this-jmap-server-doesnt-offer-contacts = Este servidor JMAP não oferece contatos.

sync-jscal-someone = Alguém

sync-jscal-a-calendar = uma agenda

sync-jscal-stopped-sharing-with-you = { $who } parou de compartilhar { $name } com você.

sync-jscal-shared-with-you = { $who } compartilhou { $name } com você.

sync-jscal-changed-what-you-may-do-with = { $who } alterou o que você pode fazer com { $name }.

sync-jscal-an-event = um evento

sync-jscal-added = { $who } adicionou { $title }.

sync-jscal-removed = { $who } removeu { $title }.

sync-jscal-changed = { $who } alterou { $title }.

sync-jscal-refused = recusado

sync-jscal-this-jmap-server-has-no-tasks = Este servidor JMAP não tem tarefas.

sync-jscal-the-server-didnt-make-the-task-list = O servidor não criou a lista de tarefas: { $error }
sync-jscal-the-server-didnt-rename-the-task-list = O servidor não renomeou a lista de tarefas: { $error }
sync-jscal-the-server-didnt-delete-the-task-list = O servidor não excluiu a lista de tarefas: { $error }

sync-jscal-no-task-list-id = Nenhum id de lista de tarefas.

sync-jscal-the-server-didnt-change-the-task = O servidor não alterou a tarefa: { $error }

sync-jscal-the-server-didnt-add-the-task = O servidor não adicionou a tarefa: { $error }

sync-jscal-the-server-didnt-say-which-task = O servidor não informou qual tarefa adicionou.

sync-jscal-the-server-didnt-remove-the-task = O servidor não removeu a tarefa.

sync-jscal-you-may-not-make-task-lists = Esta conta não permite que você crie listas de tarefas.

sync-jscal-a-task = uma tarefa

sync-keys-the-key-found-is-too-large = A chave encontrada é grande demais.

sync-keys-keys-openpgp-org-couldnt-be-reached = Não foi possível acessar keys.openpgp.org.

sync-keys-keys-openpgp-org-answered = keys.openpgp.org respondeu { $status }.

sync-keys-enter-a-keyserver-address = Informe o endereço de um servidor de chaves.

sync-keys-that-isnt-a-valid-keyserver-address = Esse não é um endereço de servidor de chaves válido.

sync-keys-keyservers-must-use-https-or-hkps = Servidores de chaves devem usar HTTPS (ou hkps://).

sync-keys-keyserver-address-has-no-host = O endereço do servidor de chaves não tem host.

sync-keys-couldnt-be-reached = Não foi possível acessar { $host }.

sync-keys-answered = { $host } respondeu { $status }.

sync-keys-no-email-addresses-on-your-keys = Nenhum endereço de e-mail das suas chaves pôde ser exportado para WKD.

sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org respondeu { $status }: { $why }

sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org não respondeu como esperado.

sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org não conseguiu enviar o e-mail de confirmação ({ $status }).

sync-keys-a-whole-fingerprint-is-needed-to = É preciso uma impressão digital inteira para procurar uma chave.

sync-keys-the-addresss-own-domain-wkd = o próprio domínio do endereço (WKD)

sync-keys-the-addresss-domains-dnssec-signed-dns = o DNS assinado com DNSSEC do domínio do endereço (OPENPGPKEY)

sync-keys-the-addresss-domains-dns-openpgpkey-unverified = o DNS do domínio do endereço (OPENPGPKEY, não verificado)

sync-keys-it-refused-the-key = ele recusou a chave

sync-mime-end-to-end-encryption = Criptografia de ponta a ponta

sync-mime-encrypted-but-not-decrypted-here = Criptografada, mas não descriptografada aqui

sync-mime-standard-encryption-tls = Criptografia padrão (TLS)

sync-mime-not-encrypted-in-transit = Não criptografada em trânsito

sync-mime-not-recorded = Não registrada

sync-mime-attachment-deleted-note = O anexo "{ $name }" ({ $size }, { $kind }) foi excluído desta mensagem em { $date }.

sync-mime-attachment-detached-note = O anexo "{ $name }" ({ $size }, { $kind }) foi separado desta mensagem em { $date } e salvo como: { $path }

sync-mime-choose-attachments-to-remove = Escolha os anexos a remover.

sync-mime-the-attachment-is-no-longer-in = O anexo não está mais nesta mensagem. Abra a mensagem novamente.

sync-mime-only-attachments-can-be-removed = Somente anexos podem ser removidos de uma mensagem, não o texto dela.

sync-mime-the-message-couldnt-be-rewritten = Não foi possível reescrever a mensagem sem os anexos; ela foi deixada como estava.

sync-mime-still-holds-files = { $name } também contém { $files }. Remova-os também ou mantenha o arquivo.

sync-mime-formatted-version-differs = { $name } não é igual na versão em texto e na versão formatada, então não pode ser removido.

sync-mime-line-endings-cant-be-kept = A remoção alteraria outro arquivo desta mensagem, então nada foi removido.

sync-mime-saved-file-is-incomplete = Faltaria algo no arquivo salvo, então este fica na mensagem. Você ainda pode salvá-lo ou excluí-lo.

sync-models-couldnt-reach-the-model-download = Não foi possível acessar o download do modelo

sync-models-the-model-download-answered = O download do modelo respondeu { $status }

sync-models-the-model-download-is-larger-than = O download do modelo é maior do que o esperado

sync-models-the-model-download-was-interrupted = O download do modelo foi interrompido

sync-msg-this-msg-file-couldnt-be-read = Não foi possível ler este arquivo .msg.

sync-msg-this-msg-file-is-too-large = Este arquivo .msg é grande demais para abrir.

sync-msg-embedded-msg-files-are-nested-too = Os arquivos .msg incorporados estão aninhados fundo demais.

sync-msg-unexpected-end-of-msg-file = Fim inesperado do arquivo .msg

sync-msg-not-a-valid-outlook-msg-file = Não é um arquivo .msg do Outlook válido (cabeçalho OLE2 ausente).

sync-msg-unsupported-msg-sector-size = Tamanho de setor do .msg não compatível.

sync-msg-unsupported-msg-mini-sector-size = Tamanho de minissetor do .msg não compatível.

sync-msg-empty-msg-directory = Diretório .msg vazio.

sync-msg-missing-msg-stream = Fluxo .msg ausente

sync-msg-this-msg-file-is-larger-than = Este arquivo .msg é maior do que ele diz.

sync-msg-sector-overflow = Estouro de setor

sync-msg-truncated-msg-sector = Setor .msg truncado

sync-msg-mini-sector-overflow = Estouro de minissetor

sync-msg-an-embedded-message-in-this-msg = Uma mensagem incorporada neste arquivo .msg volta a si mesma em um ciclo.

sync-msg-truncated-compressed-rtf = RTF compactado truncado

sync-msg-compressed-rtf-too-large = RTF compactado grande demais

sync-msg-unsupported-compressed-rtf-magic = Número mágico de RTF compactado não compatível

sync-mta-sts-the-policy-gives-twice = a política informa { $key } duas vezes

sync-mta-sts-unknown-policy-mode = modo de política desconhecido { $mode }

sync-mta-sts-max-age-isnt-a-number = max_age não é um número

sync-mta-sts-not-an-stsv1-policy = não é uma política STSv1

sync-mta-sts-the-policy-has-no-mode = a política não tem modo

sync-mta-sts-the-policy-names-no-mail-servers = a política não indica servidores de e-mail

sync-mta-sts-the-policy-has-no-max-age = a política não tem max_age

sync-mta-sts-the-policys-max-age-is-too = o max_age da política é grande demais

sync-mta-sts-isnt-a-domain-name-that-can = { $domain } não é um nome de domínio que possa publicar uma política

sync-mta-sts-couldnt-fetch = não foi possível buscar { $url }

sync-mta-sts-answered = { $url } respondeu { $status }

sync-mta-sts-isnt-plain-text = { $url } não é texto simples

sync-mta-sts-couldnt-read = não foi possível ler { $url }

sync-mta-sts-is-too-large = { $url } é grande demais

sync-mta-sts-isnt-a-domain-name = { $domain } não é um nome de domínio

sync-oauth-the-servers-sign-in-keys-jwks = As chaves de login do servidor (jwks_uri) não são servidas por https.

sync-oauth-the-servers-sign-in-doesnt-support = O login do servidor não é compatível com PKCE com S256, que o Picacho exige.

sync-oauth-the-servers-sign-in-settings-have = Os ajustes de login do servidor não têm endpoint de autorização https.

sync-oauth-the-servers-sign-in-settings-have-2 = Os ajustes de login do servidor não têm endpoint de token https.

sync-oauth-doesnt-offer-browser-sign-in-for = { $host } não oferece login pelo navegador para apps de e-mail{ $detail }. Use uma senha ou um token de API.

sync-oauth-the-sign-in-services-address-isnt = O endereço do serviço de login não é válido.

sync-oauth-the-sign-in-services-address-must = O endereço do serviço de login deve começar com https://.

sync-oauth-its-sign-in-settings-are-for = os ajustes de login dele são para { $named }, não para { $issuer }

sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } não é um serviço de login que o Picacho possa usar{ $detail }. Verifique o endereço com a sua organização.

sync-oauth-its-sign-in-settings-name-no = os ajustes de login dele não informam emissor

sync-oauth-its-sign-in-settings-are-for-2 = os ajustes de login dele são para { $issuer }, não para { $origin }

sync-oauth-the-server-registered-picacho-without-a = O servidor registrou o Picacho sem um ID de cliente.

sync-oauth-couldnt-reach-the-server-to-register = Não foi possível acessar o servidor para registrar o Picacho para login.

sync-oauth-the-server-didnt-register-picacho-for = O servidor não registrou o Picacho para login pelo navegador.

sync-oauth-tokens-are-only-given-up-over = Os tokens só são entregues por https.

sync-oauth-unexpected-profile-picture-address = Endereço de foto de perfil inesperado

sync-oauth-could-not-open-the-system-browser = Não foi possível abrir o navegador do sistema

sync-oauth-sign-in-cancelled = Login cancelado.

sync-oauth-sign-in-timed-out-please-try = O login expirou. Tente novamente.

sync-oauth-the-sign-in-answered-for-another = O login respondeu por outro servidor ({ $given }); ninguém foi conectado.

sync-oauth-the-sign-ins-id-token-couldnt = Não foi possível ler o token de ID do login.

sync-oauth-the-sign-ins-id-token-came = O token de ID do login veio de outro servidor ({ $issuer }).

sync-oauth-the-sign-ins-id-token-was = O token de ID do login foi emitido para outro app.

sync-oauth-the-sign-ins-id-token-doesnt = O token de ID do login não informa para qual dos apps dele foi emitido.

sync-oauth-the-sign-ins-id-token-has = O token de ID do login não tem validade.

sync-oauth-the-sign-ins-id-token-has-2 = O token de ID do login expirou. Verifique o relógio deste dispositivo.

sync-oauth-the-sign-ins-id-token-doesnt-2 = O token de ID do login não pertence a este login.

sync-oauth-the-sign-ins-id-token-names = O token de ID do login não indica conta.

sync-oauth-only-google-accounts-are-asked-for = Somente contas Google, e contas Outlook que usam o Microsoft Graph, são solicitadas a dar mais acesso dessa forma.

sync-oauth-doesnt-let-mail-apps-sign-in = { $host } não deixa apps de e-mail entrarem pelo navegador sem registrá-los antes. Use uma senha ou um token de API.

sync-oauth-your-organizations-sign-in-doesnt-let = O login da sua organização não deixa apps de e-mail se registrarem sozinhos. Peça ao seu administrador um ID de cliente para o Picacho (um cliente público com redirecionamento http://127.0.0.1) e informe-o em Ajustes do servidor.

sync-oauth-the-sign-in-didnt-allow-everything = O login não permitiu tudo o que o Picacho pediu ({ $scopes } não foi concedido). Entre novamente e permita.

sync-oauth-could-not-reach-pinal-accounts-check = Não foi possível acessar a Pinal Accounts. Verifique sua conexão.

sync-oauth-pinal-accounts-is-not-answering-sign = A Pinal Accounts não está respondendo a solicitações de login.

sync-oauth-pinal-accounts-is-misconfigured = A Pinal Accounts está mal configurada

sync-oauth-pinal-accounts-returned-an-unexpected-sign = A Pinal Accounts retornou um endereço de login inesperado.

sync-oauth-pinal-accounts-answered-for-another-account = A Pinal Accounts respondeu por outra conta.

sync-oauth-has-no-pinal-mail-address-pinal = { $account } não tem endereço do Pinal Mail. O Pinal Mail é para contas criadas com um endereço @{ $domain }.

sync-oauth-pinal-did-not-let-picacho-stay = A Pinal não deixou o Picacho permanecer conectado. Tente novamente.

sync-oauth-sign-in-failed-at-the-token = O login falhou na etapa do token ({ $status }: { $code }{ $aadsts }). Tente novamente.

sync-oauth-provider-did-not-return-an-access = O provedor não retornou um token de acesso

sync-oauth-the-sign-in-issued-a-token = O login emitiu { $kind ->
        [untyped] um token sem tipo
       *[other] um token { $kind }
    }, que o Picacho não pode usar; ele precisa de um token bearer.

sync-oauth-your-sign-in-expired-reconnect-the = Seu login expirou. Reconecte a conta.

sync-oauth-no-issuer = sem emissor

sync-oauth-sign-in-was-cancelled = O login foi cancelado.

sync-oauth-sign-in-was-declined = O login foi recusado: { $error }

sync-oauth-sign-in-complete-you-can-return = Login feito. Volte ao Picacho.

sync-oauth-sign-in-could-not-be-completed = O login falhou. Volte ao Picacho e tente novamente.

sync-oauth-none-named = nenhum indicado

sync-oauth-this-pinal-account = Esta conta Pinal

sync-pop-incomplete-or-oversized-pop3-status = Status POP3 incompleto ou grande demais

sync-pop-invalid-pop3-status = Status POP3 inválido

sync-pop-invalid-pop3-message-number = Número de mensagem POP3 inválido

sync-pop-invalid-pop3-command = Comando POP3 inválido

sync-pop-the-server-refused-the-token = O servidor recusou o token ({ $reason })

sync-pop-invalid-pop3-sign-in-reply = Resposta de login POP3 inválida

sync-pop-pop3-connection-closed-unexpectedly = A conexão POP3 foi fechada inesperadamente

sync-pop-incomplete-pop3-response-line = Linha de resposta POP3 incompleta

sync-pop-pop3-response-exceeds-the-download-limit = A resposta POP3 excede o limite de download

sync-pop-invalid-pop3-stat-reply = Resposta STAT do POP3 inválida

sync-pop-invalid-pop3-uidl-encoding = Codificação UIDL do POP3 inválida

sync-pop-invalid-pop3-uidl = UIDL do POP3 inválido

sync-pop-invalid-pop3-uidl-entry = Entrada UIDL do POP3 inválida

sync-pop-invalid-pop3-uidl-identity = Identidade UIDL do POP3 inválida

sync-pop-duplicate-pop3-uidl-identity-or-message = Identidade UIDL do POP3 ou número de mensagem duplicado

sync-pop-doesnt-offer-encryption-stls-on-port = { $host } não oferece criptografia (STLS) na porta { $port }; o Picacho não fará login nele. Use a porta 995 com TLS desde o início.

sync-pop-the-pop3-server-refused-to-start = O servidor POP3 se recusou a iniciar a criptografia (STLS); sua senha não foi enviada

sync-pop-unexpected-data-from-the-pop3-server = Dados inesperados do servidor POP3 antes de a criptografia começar

sync-pop-pop3-tls-handshake-failed = Falha no handshake TLS do POP3: { $error }

sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } não aceita tokens de login (SASL OAUTHBEARER ou XOAUTH2). Pergunte à sua organização se o servidor POP3 dela oferece suporte a login único.

sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } não oferece login por Kerberos (SASL GSSAPI). Desative o Kerberos desta conta para usar uma senha.

sync-pop-offers-no-sign-in-method-picacho = { $host } não oferece método de login que o Picacho aceite.

sync-pop-cant-take-a-sign-in-name = { $host } não aceita nome de login ou senha com caracteres não ASCII (POP3 UTF8 USER).

sync-pop-the-pop3-mailbox-is-in-use = A caixa de correio POP3 está em uso por outra sessão

sync-pop-the-pop3-server-limits-how-often-this = O servidor POP3 limita a frequência com que esta conta entra

sync-pop-the-pop3-server-has-a-temporary = O servidor POP3 tem um problema temporário

sync-pop-the-pop3-server-has-a-lasting = O servidor POP3 tem um problema duradouro

sync-pop-the-pop3-server-cant-handle-utf-8 = O servidor POP3 não consegue lidar com UTF-8 aqui

sync-pop-pop3-server-rejected-the-request = O servidor POP3 rejeitou a solicitação

sync-proton-proton-ended-this-session-sign-in = O Proton encerrou esta sessão. Entre novamente para continuar usando esta conta.

sync-proton-this-build-has-no-pass-registration = Esta cópia do Picacho foi criada sem um registro do Proton Pass (PICACHO_PROTON_PASS_APP_TOKEN).

sync-proton-proton-wants-to-check-that-its = O Proton quer verificar que é você, e a verificação não foi concluída. Tente de novo para vê-la.

sync-proton-proton-didnt-accept-this-app-proton = O Proton não aceitou este app ({ $message }). O Proton Mail Bridge ainda funciona com esta conta.

sync-proton-proton-refused-this-sign-in-start = O Proton recusou este login { $step } ({ $error }). Comece novamente com sua senha.

sync-proton-protons-check-was-closed-before-it = A verificação do Proton foi fechada antes de terminar. Entre novamente para tentar de novo.

sync-proton-proton-wants-to-check-that-its-2 = O Proton quer verificar que é você, o que exige o Microsoft Edge WebView2. Instale-o em go.microsoft.com/fwlink/p/?LinkId=2124703 e entre novamente.

sync-proton-couldnt-find-picacho-to-show-protons = Não foi possível encontrar o Picacho para mostrar a verificação do Proton

sync-proton-couldnt-open-a-window-for-protons = Não foi possível abrir uma janela para a verificação do Proton

sync-proton-sign-in-cancelled = Login cancelado.

sync-proton-proton-wants-to-check-that-its-3 = O Proton quer verificar que é você, mas a verificação não pôde ser exibida aqui. Use o Proton Mail Bridge, ou entre uma vez em account.proton.me e tente novamente.

sync-proton-proton-still-asks-to-check-that = O Proton ainda pede para verificar que é você após { $checks } tentativas. Aguarde um pouco e entre novamente.

sync-proton-proton-didnt-accept-this-email-address = O Proton não aceitou este endereço de e-mail e senha.

sync-proton-protons-sign-in-couldnt-be-verified = Não foi possível verificar o login do Proton ({ $why }). Nada foi enviado; tente novamente.

sync-proton-couldnt-sign-in-to-proton = Não foi possível entrar no Proton

sync-proton-enter-the-code-from-your-authenticator = Informe o código do seu app autenticador.

sync-proton-proton-didnt-accept-that-code-enter = O Proton não aceitou esse código. Informe o atual do seu app autenticador.

sync-proton-proton-didnt-accept-that-security-key = O Proton não aceitou essa chave de segurança ou chave de acesso. Use uma registrada nesta conta.

sync-proton-enter-the-mailbox-password = Informe a senha da caixa de correio.

sync-proton-sign-in-to-proton-again = Entre no Proton novamente.

sync-proton-this-accounts-keys-changed-at-proton = As chaves desta conta mudaram no Proton (uma nova senha?). Entre novamente.

sync-proton-this-message-is-no-longer-at = Esta mensagem não está mais no Proton.

sync-proton-the-keys-of-the-address-this = As chaves do endereço para o qual esta mensagem foi enviada estão bloqueadas ou não existem mais.

sync-proton-that-attachment-is-no-longer-at = Esse anexo não está mais no Proton.

sync-proton-proton-sent-an-attachment-key-that = O Proton enviou uma chave de anexo que não pôde ser lida.

sync-proton-that-folder-no-longer-exists-at = Essa pasta não existe mais no Proton.

sync-proton-this-proton-account-has-no-address = Esta conta Proton não tem endereço a partir do qual escrever.

sync-proton-the-message-couldnt-be-read-to = Não foi possível ler a mensagem para salvá-la no Proton.

sync-proton-proton-didnt-say-whether-it-kept = O Proton não informou se guardou a mensagem.

sync-proton-isnt-one-of-this-proton-accounts = { $from } não é um dos endereços desta conta Proton.

sync-proton-couldnt-reach-proton = Não foi possível acessar o Proton: { $why }

sync-proton-proton-said-http-code = O Proton recusou este login { $step }. O Proton disse: “{ $message }” (HTTP { $status }, código { $code }). Comece novamente com sua senha.

sync-proton-http-code = O Proton recusou este login { $step } (HTTP { $status }, código { $code }). Comece novamente com sua senha.

sync-proton-at-the-password = na senha

sync-proton-at-the-authenticator-code = no código do autenticador

sync-proton-at-the-security-key = na chave de segurança

sync-proton-that-mailbox-password-didnt-unlock-this = Essa senha da caixa de correio não desbloqueou as chaves desta conta.

sync-proton-the-password-signed-in-but-didnt = A senha fez o login, mas não desbloqueou as chaves desta conta.

sync-proton-while-unlocking-the-account = ao desbloquear a conta

sync-proton-this-sign-in-has-ended = Este login terminou. Comece novamente com sua senha.

sync-proton-push-this-copy-of-picacho-has-no = Esta cópia do Picacho não tem projeto Firebase para push.

sync-proton-push-couldnt-make-the-push-device-key = Não foi possível criar a chave do dispositivo de push: { $error }

sync-proton-push-couldnt-start-receiving-pushes = Não foi possível começar a receber pushes: { $error }

sync-public-net-the-address-leads-to-a-local = O endereço leva a uma rede local.

sync-public-net-the-servers-answer-is-too-large = A resposta do servidor é grande demais.

sync-sasl-the-server-kept-asking-for-more = O servidor continuou pedindo mais durante o login.

sync-sasl-the-connections-channel-binding-isnt-known = O channel binding da conexão não é conhecido.

sync-sasl-the-servers-kerberos-sign-in-didnt = O login por Kerberos do servidor não ofereceu as camadas de segurança dele.

sync-sasl-the-servers-kerberos-security-layer-offer = A oferta de camada de segurança Kerberos do servidor está malformada.

sync-sasl-the-server-requires-a-kerberos-security = O servidor exige uma camada de segurança Kerberos que o Picacho não usa (ele não oferece nenhuma sem uma).

sync-sasl-the-servers-scram-reply-isnt-text = A resposta SCRAM do servidor não é texto.

sync-sasl-the-server-refused-the-sign-in = O servidor recusou o login ({ $error }).

sync-sasl-the-servers-scram-reply-has-no = A resposta SCRAM do servidor não tem assinatura.

sync-sasl-the-servers-scram-signature-isnt-base64 = A assinatura SCRAM do servidor não é base64.

sync-sasl-the-server-couldnt-prove-it-knows = O servidor não conseguiu provar que conhece sua senha (assinatura SCRAM incompatível); não conectado.

sync-sasl-the-server-sent-an-unexpected-challenge = O servidor enviou um desafio { $name } inesperado.

sync-sasl-the-server-didnt-prove-it-knows = O servidor não provou que conhece sua senha (sem assinatura SCRAM); não conectado.

sync-sasl-the-server-accepted-the-kerberos-sign = O servidor aceitou o login por Kerberos antes de provar quem é; não conectado.

sync-sasl-the-server-accepted-before-the-sign-in-ended = O servidor aceitou o login antes de ele terminar, sem provar quem é; não conectado.

sync-sasl-kerberos-made-a-malformed-first-token = O Kerberos criou um primeiro token malformado.

sync-sasl-the-servers-scram-challenge-isnt-text = O desafio SCRAM do servidor não é texto.

sync-sasl-the-server-refused-the-sign-in-2 = O servidor recusou o login ({ $error }).

sync-sasl-the-server-asked-for-a-scram = O servidor pediu uma extensão SCRAM que o Picacho não conhece.

sync-sasl-the-servers-scram-challenge-has-no = O desafio SCRAM do servidor não tem nonce.

sync-sasl-the-servers-scram-nonce-doesnt-extend = O nonce SCRAM do servidor não estende o do Picacho; não conectado.

sync-sasl-the-servers-scram-challenge-has-no-2 = O desafio SCRAM do servidor não tem salt.

sync-sasl-the-servers-scram-salt-isnt-base64 = O salt SCRAM do servidor não é base64.

sync-sasl-the-servers-scram-challenge-has-no-3 = O desafio SCRAM do servidor não tem contagem de iterações.

sync-sasl-the-servers-scram-iteration-count-isnt = A contagem de iterações SCRAM do servidor não é um número.

sync-sasl-the-server-asked-for-scram-iterations = O servidor pediu { $iterations } iterações SCRAM; o Picacho permite até { $max_iterations }.

sync-sasl-the-password-has-a-character-scram = A senha tem um caractere que o login SCRAM não consegue usar.

sync-sasl-the-servers-sign-in-challenge-isnt = O desafio de login do servidor não é base64.

sync-sasl-it-needs = { $status }; ele precisa de: { $scope }

sync-sieve-the-server-named-a-filter-script = O servidor nomeou um script de filtro com uma quebra de linha.

sync-sieve-this-server-cant-run-another-script = Este servidor não consegue executar outro script além do Picacho.

sync-sieve-this-server-cant-send-vacation-replies = Este servidor não consegue enviar respostas de férias.

sync-sieve-write-the-vacation-replys-message = Escreva a mensagem da resposta de férias.

sync-sieve-enter-dates-like-2026-12-24 = Informe datas como 2026-12-24.

sync-sieve-this-server-cant-limit-vacation-replies = Este servidor não consegue limitar respostas de férias a datas.

sync-sieve-enter-the-time-zone-like-0100 = Informe o fuso horário como +0100.

sync-sieve-this-server-cant-send-vacation-replies-2 = Este servidor não consegue enviar respostas de férias com mais frequência que diária.

sync-sieve-enter-the-address-the-vacation-reply = Informe o endereço de onde vem a resposta de férias.

sync-sieve-this-server-cant-keep-copies-of = Este servidor não consegue guardar cópias de respostas de férias.

sync-sieve-each-filter-needs-something-to-look = Cada filtro precisa de algo para procurar.

sync-sieve-this-server-cant-match-patterns-in = Este servidor não consegue corresponder padrões em filtros.

sync-sieve-this-server-cant-filter-on = Este servidor não consegue filtrar por { $label } ({ $ext }).

sync-sieve-enter-a-size-in-kilobytes-such = Informe um tamanho em quilobytes, como 5000.

sync-sieve-name-the-header-the-filter-looks = Informe o cabeçalho que o filtro examina.

sync-sieve-this-server-cant-file-mail-into = Este servidor não consegue arquivar e-mails em pastas.

sync-sieve-isnt-a-folder-filters-can-use = “{ $folder }” não é uma pasta que os filtros possam usar.

sync-sieve-this-server-cant-mark-mail-read = Este servidor não consegue marcar e-mails como lidos a partir de um filtro.

sync-sieve-this-server-cant-star-mail-from = Este servidor não consegue marcar e-mails com estrela a partir de um filtro.

sync-sieve-enter-the-one-address-mail-is = Informe o único endereço para o qual o e-mail é encaminhado.

sync-sieve-this-server-cant-send-a-copy = Este servidor não consegue enviar uma cópia e manter a mensagem também.

sync-sieve-this-server-cant-refuse-mail-from = Este servidor não consegue recusar e-mails a partir de um filtro.

sync-sieve-this-server-cant-label-mail-from = Este servidor não consegue etiquetar e-mails a partir de um filtro.

sync-sieve-the-filter-server-closed-the-connection = O servidor de filtros fechou a conexão.

sync-sieve-the-filter-servers-reply-is-too = A resposta do servidor de filtros é longa demais.

sync-sieve-the-filter-server-sent-too-much = O servidor de filtros enviou demais.

sync-sieve-the-filter-server-refused-to = { $what ->
        [start-encryption] O servidor de filtros se recusou a iniciar a criptografia: { $explain }
        [list-scripts] O servidor de filtros se recusou a listar os scripts de filtro: { $explain }
        [read-filters] O servidor de filtros se recusou a ler os filtros do Picacho: { $explain }
        [turn-off] O servidor de filtros se recusou a desativar os filtros: { $explain }
        [remove] O servidor de filtros se recusou a remover os filtros: { $explain }
       *[turn-on] O servidor de filtros se recusou a ativar os filtros: { $explain }
    }

sync-sieve-offers-no-filter-server-managesieve-on = { $host } não oferece servidor de filtros (ManageSieve) na porta { $port }

sync-sieve-the-filter-server-refused-the-connection = O servidor de filtros recusou a conexão: { $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = O servidor de filtros de { $host } não oferece criptografia (STARTTLS); o Picacho não fará login nele.

sync-sieve-unexpected-data-from-the-filter-server = Dados inesperados do servidor de filtros antes de a criptografia começar.

sync-sieve-tls-with-s-filter-server-failed = O TLS com o servidor de filtros de { $host } falhou: { $error }

sync-sieve-the-filter-server-failed-after-starttls = O servidor de filtros falhou após o STARTTLS: { $text }

sync-sieve-the-filter-server-offers-no-sign = O servidor de filtros não oferece método de login que o Picacho aceite.

sync-sieve-the-filter-server-is-busy-try = O servidor de filtros está ocupado; tente novamente mais tarde.

sync-sieve-the-filter-server-refused-the-sign = O servidor de filtros recusou o login: { $reply }

sync-sieve-the-filter-server-isnt-answering = O servidor de filtros não está respondendo: { $explain }

sync-sieve-the-filter-server-sends-this-account = O servidor de filtros envia esta conta para { $host }, fora do domínio dela; o Picacho não fará login lá.

sync-sieve-this-accounts-filters-are-kept-on = Os filtros desta conta são guardados em { $authority }; defina-o como servidor de filtros.

sync-sieve-the-filter-server-didnt-say-what = O servidor de filtros não informou o que os filtros dele podem fazer.

sync-sieve-the-filter-server-cant-take-the = O servidor de filtros não consegue aceitar os filtros: { $explain }

sync-sieve-the-filter-server-rejected-the-filters = O servidor de filtros rejeitou os filtros: { $explain }

sync-sieve-the-filter-server-refused-to-save = O servidor de filtros se recusou a salvar os filtros: { $explain }

sync-sieve-from = De

sync-sieve-to = Para

sync-sieve-to-or-cc = Para ou Cc

sync-sieve-cc = Cc

sync-sieve-bcc = Cco

sync-sieve-subject = Assunto

sync-sieve-mailing-list = Lista de e-mails

sync-sieve-text = Texto

sync-sieve-larger-than-kb = Maior que (KB)

sync-sieve-header = Cabeçalho

sync-sieve-delivered-to = Entregue a

sync-sieve-contains = contém

sync-sieve-is = é

sync-sieve-matches = corresponde a

sync-sieve-matches-the-pattern = corresponde ao padrão

sync-sieve-address-book = catálogo de endereços

sync-sieve-this-server-cant-look-in-lists = Este servidor não consegue consultar catálogos de endereços nem listas com este filtro.

sync-sieve-isnt-a-list-filters-can-use = “{ $list }” não é uma lista que os filtros possam usar.

sync-sieve-this-server-cant-notify = Este servidor não consegue avisar ninguém a partir de um filtro.

sync-sieve-this-server-cant-leave-out-failure-notices = Este servidor não consegue desativar os avisos de falha do e-mail que um filtro encaminha.

sync-sieve-enter-the-address-notified = Informe o único endereço a avisar.

sync-sieve-the-account-has-no-room-for = a conta não tem espaço para mais filtros

sync-sieve-the-server-is-busy-try-again = o servidor está ocupado; tente novamente mais tarde

sync-sieve-the-script-doesnt-exist = o script não existe

sync-sieve-a-script-by-that-name-already = já existe um script com esse nome

sync-sieve-the-script-is-in-use = o script está em uso

sync-sieve-the-accounts-filters-are-kept-on = os filtros da conta são guardados em outro servidor ({ $server })

sync-sieve-the-accounts-filters-are-kept-on-unnamed = os filtros da conta são guardados em outro servidor (sem nome)

sync-sieve-parse-a-comment-in-the-script-isnt = Um comentário no script não está fechado.

sync-sieve-parse-a-string-in-the-script-isnt = Uma string no script não está fechada.

sync-sieve-parse-a-text-string-in-the-script = Uma string text: no script não está fechada.

sync-sieve-parse-the-script-has-a-character-sieve = O script tem um caractere que o Sieve não usa: { $character }

sync-sieve-parse-the-script-nests-too-deeply = O script tem aninhamento profundo demais.

sync-sieve-parse-line = Linha { $line }

sync-sieve-parse-require-comes-first = “require” vem antes de todos os outros comandos, fora de qualquer bloco.

sync-sieve-parse-require-names-extensions = “require” recebe os nomes das extensões que o script usa, como uma string ou uma lista de strings.

sync-sieve-parse-this-server-doesnt-have = Este servidor não tem a extensão “{ $extension }”.

sync-sieve-parse-comes-only-after-an-if = “{ $command }” só vem logo após um “if” ou “elsif”.

sync-sieve-parse-needs-a-test-and-a-block = “{ $command }” não está escrito como o Sieve o define: “if” e “elsif” recebem um teste e um bloco, “else” apenas um bloco.

sync-sieve-parse-takes-no-test = “{ $command }” não recebe teste: falta um “;” no fim dele?

sync-sieve-parse-needs-the-extension = “{ $command }” precisa da extensão “{ $extension }” em “require”.

sync-sieve-parse-ihave-names-extensions = “ihave” recebe nomes de extensões, como uma string ou uma lista de strings.

sync-sieve-parse-error-takes-a-message = “error” recebe uma única mensagem.

sync-sieve-parse-environment-takes = “environment” recebe o nome de um item e os valores com que compará-lo.

sync-sieve-parse-convert-takes = “convert” recebe o tipo a converter, o tipo a gerar e uma lista de parâmetros.

sync-sieve-parse-argument-doesnt-fit = “{ $command }” não pode ter “{ $argument }” aqui.

sync-sieve-parse-write-it-like = Escreva “{ $argument }” assim: { $example }

sync-sieve-parse-needs-a-time-limit = “{ $argument }” também precisa de “:bytimerelative” ou “:bytimeabsolute”.

sync-sieve-the-script-is-too-long = O script é longo demais: o Picacho envia scripts de até { $kb } KB.

sync-sieve-the-script-has-a-control-character = O script tem um caractere de controle, que o Sieve não permite.

sync-sieve-parse-the-script-has-something-where-a = O script tem algo onde deveria haver um comando.

sync-sieve-parse-a-block-in-the-script-isnt = Um bloco no script não está fechado.

sync-sieve-parse-a-command-in-the-script-doesnt = Um comando no script não termina com ; nem com um bloco.

sync-sieve-parse-a-list-in-the-script-isnt = Uma lista no script não está escrita corretamente.

sync-sieve-parse-a-test-list-in-the-script = Uma lista de testes no script não está escrita corretamente.

sync-sieve-parse-the-script-has-something-where-a-2 = O script tem algo onde deveria haver um teste.

sync-sieve-parse-the-script-has-an-unmatched-closing = O script tem uma chave de fechamento sem par.

sync-smtp-the-address-this-message-is-from = O endereço de onde esta mensagem sai foi removido de { $email } (Ajustes → Envio). Escolha outro em De.

sync-smtp-the-address-in-from-isnt-valid = O endereço em De não é válido.

sync-smtp-add-at-least-one-recipient = Adicione pelo menos um destinatário.

sync-smtp-isnt-a-valid-address = “{ $to }” não é um endereço válido.

sync-smtp-enter-a-valid-reply-to-address = Informe um endereço Responder para válido.

sync-smtp-the-picture-cant-be-read = Não é possível ler a imagem { $path }.

sync-smtp-attachments-are-too-large-to-send = Os anexos são grandes demais para enviar por e-mail. Compartilhe-os por link.

sync-smtp-the-attachment-cant-be-read = Não é possível ler o anexo { $path }.

sync-smtp-the-outgoing-server-closed-the-connection = O servidor de saída fechou a conexão.

sync-smtp-the-outgoing-server-sent-an-invalid = O servidor de saída enviou uma resposta inválida.

sync-smtp-invalid-smtp-command = Comando SMTP inválido

sync-smtp-offers-no-sign-in-method-picacho = { $host } não oferece método de login que o Picacho aceite.

sync-smtp-offers-no-sign-in-method-it-offers = { $host } não oferece método de login que o Picacho aceite (ele oferece { $methods }).

sync-smtp-no-reply-to-the-message = Sem resposta à mensagem

sync-smtp-tls-with-failed = O TLS com { $host } falhou: { $error }

sync-smtp-refused-the-connection = { $host } recusou a conexão: { $explained }

sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } não oferece STARTTLS na porta { $port }; o Picacho só envia por conexões criptografadas. Se este servidor usa TLS desde o início, ative "TLS desde o início" para ele.

sync-smtp-refused-starttls = { $host } recusou o STARTTLS: { $explained }

sync-smtp-unexpected-data-from-before-encryption-started = Dados inesperados de { $host } antes de a criptografia começar; nada foi enviado.

sync-smtp-the-message-went-to-its-other = A mensagem foi para os outros destinatários, mas não para { $address }.

sync-smtp-this-message-is-with-its-attachments = Esta mensagem tem { $size } com os anexos; { $host } aceita até { $limit }. Remova um anexo ou compartilhe-o por link.

sync-smtp-cant-promise-this-message-stays-encrypted = { $host } não consegue prometer que esta mensagem permanece criptografada até o fim (ele não oferece REQUIRETLS), então ela não foi enviada. Desative Exigir criptografia em trânsito (Ajustes → { $email } → Envio) para enviá-la mesmo assim.

sync-smtp-cant-send-to-or-from-addresses = { $host } não consegue enviar para nem a partir de endereços com acentos ou letras não latinas (sem SMTPUTF8).

sync-smtp-the-message-went-to-some-recipients = A mensagem foi apenas para alguns destinatários.

sync-smtp-refused-to-start-another-message = { $host } recusou iniciar outra mensagem: { $explained }

sync-smtp-the-server-refused-the-recipient = O servidor recusou o destinatário { $to }.

sync-smtp-the-message-went-to-some-recipients-2 = A mensagem foi para alguns destinatários, mas o servidor recusou { $to }.

sync-smtp-took-none-of-this-messages-recipients = { $host } não aceitou nenhum dos destinatários desta mensagem (são demais).

sync-smtp-isnt-a-valid-address-2 = “{ $address }” não é um endereço válido.

sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } não consegue prometer que esta mensagem permanece criptografada até o fim (sem REQUIRETLS), então ela não foi enviada.

sync-smtp-this-message-is-accepts-up-to = Esta mensagem tem { $size }; { $host } aceita até { $limit }.

sync-smtp-cant-send-to-this-address-no = { $host } não consegue enviar para este endereço (sem SMTPUTF8).

sync-smtp-cant-take-this-messages-8-bit = { $host } não consegue aceitar o conteúdo de 8 bits desta mensagem (sem 8BITMIME).

sync-smtp-isnt-a-valid-address-3 = “{ $address }” não é um endereço válido.

sync-smtp-the-server-refused-to-send-from = O servidor recusou enviar a partir de { $address }: { $explained }

sync-smtp-the-server-refused-the-recipient-2 = O servidor recusou o destinatário { $address }: { $explained }

sync-smtp-enter-valid-recipient-email-addresses-separated = Informe endereços de e-mail de destinatários válidos, separados por vírgulas

sync-smtp-the-outgoing-server-cant-hold-this = O servidor de saída não consegue reter esta mensagem até o vencimento.

sync-smtp-mb = { $megabytes } MB

sync-smtp-that-mailbox-doesnt-exist = Essa caixa de correio não existe

sync-smtp-that-domain-doesnt-exist-or-takes = Esse domínio não existe ou não recebe e-mails

sync-smtp-that-address-isnt-valid = Esse endereço não é válido

sync-smtp-that-person-has-moved-and-no = Essa pessoa se mudou e não recebe mais e-mails lá

sync-smtp-the-server-wont-send-from-this = O servidor não envia a partir deste endereço

sync-smtp-that-domain-takes-no-mail-null = Esse domínio não recebe e-mails (null MX)

sync-smtp-that-mailbox-isnt-taking-mail-now = Essa caixa de correio não está recebendo e-mails agora

sync-smtp-that-mailbox-is-full = Essa caixa de correio está cheia

sync-smtp-the-message-is-too-large = A mensagem é grande demais

sync-smtp-the-servers-storage-is-full = O armazenamento do servidor está cheio

sync-smtp-the-recipients-server-couldnt-be-reached = Não foi possível acessar o servidor do destinatário

sync-smtp-the-recipients-domain-couldnt-be-routed = Não foi possível rotear para o domínio do destinatário

sync-smtp-too-many-recipients-for-one-message = Destinatários demais para uma mensagem

sync-smtp-the-server-cant-take-this-messages = O servidor não consegue aceitar o formato desta mensagem

sync-smtp-the-server-refused-this-by-its = O servidor recusou isto por causa da política dele

sync-smtp-the-sign-in-wasnt-accepted = O login não foi aceito

sync-smtp-this-account-is-disabled = Esta conta está desativada

sync-smtp-spf-says-this-server-may-not = O SPF diz que este servidor não pode enviar para este endereço

sync-smtp-the-message-failed-the-receiving-servers = A mensagem falhou nas verificações de remetente do servidor receptor

sync-smtp-the-server-cant-keep-the-message = O servidor não consegue manter a mensagem criptografada até o fim

sync-smtp-the-server-cant-take-this-now = O servidor não consegue aceitar isto agora; talvez depois

sync-smtp-the-outgoing-server-refused-ehlo = O servidor de saída recusou o EHLO: { $explained }

sync-smtp-refused-the-sign-in-with = { $host } recusou o login com { $name }: { $why }

sync-smtp-the-server-refused-the-message = O servidor recusou a mensagem: { $explained }

sync-smtp-the-server-couldnt-fetch-the-message = O servidor não conseguiu buscar a mensagem para enviar: { $explained }

sync-smtp-smtp-delivery-failed-your-draft-has = O envio SMTP falhou. Seu rascunho está mantido; verifique os ajustes do servidor e da conta.

sync-smtp-the-server-refused-to-send-from-2 = O servidor recusou enviar a partir de { $from }: { $explained }

sync-smtp-encrypted-mail-with-bcc-cant-be = E-mails criptografados com Cco não podem ser enviados por { $service } sem mostrar quem recebeu um Cco. Envie a eles separadamente, ou desative Criptografar.

sync-stream-mail-server-response-exceeds-the-32 = A resposta do servidor de e-mail excede o limite de 32 MB de comandos da sessão


sync-stream-compressed-imap-stream = Fluxo IMAP compactado: { $error }

sync-stream-the-server-ended-compression = o servidor encerrou a compactação

sync-websocket-the-jmap-server-agreed-to-more = O servidor JMAP concordou com mais de uma extensão WebSocket.

sync-websocket-the-jmap-server-turned-on-a = O servidor JMAP ativou uma extensão WebSocket que não foi solicitada.

sync-websocket-the-jmap-server-asked-for-a = O servidor JMAP pediu uma janela de compactação menor do que o Picacho usa.

sync-websocket-the-jmap-server-agreed-to-websocket = O servidor JMAP concordou com a compactação WebSocket com um ajuste que o Picacho não conhece.

sync-websocket-the-jmap-server-agreed-to-websocket-2 = O servidor JMAP concordou com a compactação WebSocket sem o que foi solicitado.

sync-websocket-the-jmap-server-sent-a-websocket = O servidor JMAP enviou uma mensagem WebSocket que não se expande.

sync-websocket-the-jmap-server-sent-too-large = O servidor JMAP enviou uma mensagem WebSocket grande demais.

sync-websocket-the-websocket-address-isnt-valid = O endereço WebSocket não é válido.

sync-websocket-the-websocket-address-doesnt-use-wss = O endereço WebSocket não usa wss://.

sync-websocket-the-websocket-address-has-no-host = O endereço WebSocket não tem host.

sync-websocket-tls-with-failed = O TLS com { $host } falhou: { $error }

sync-websocket-the-jmap-servers-websocket-address-isnt = O endereço WebSocket do servidor JMAP não é válido.

sync-websocket-the-jmap-server-no-longer-accepts = O servidor JMAP não aceita mais o login.

sync-websocket-the-jmap-server-didnt-open-the = O servidor JMAP não abriu o WebSocket: { $reply }

sync-websocket-the-jmap-servers-websocket-answer-is = A resposta WebSocket do servidor JMAP é longa demais.

sync-websocket-the-jmap-servers-answer-didnt-upgrade = A resposta do servidor JMAP não passou para um WebSocket.

sync-websocket-the-jmap-servers-websocket-answer-doesnt = A resposta WebSocket do servidor JMAP não corresponde à solicitação.

sync-websocket-the-jmap-server-didnt-agree-to = O servidor JMAP não concordou em falar JMAP pelo WebSocket.

sync-websocket-the-jmap-server-sent-a-websocket-2 = O servidor JMAP enviou um quadro WebSocket com bits reservados definidos.

sync-websocket-the-jmap-server-sent-a-masked = O servidor JMAP enviou um quadro WebSocket mascarado.

sync-websocket-the-jmap-server-sent-an-invalid = O servidor JMAP enviou um quadro de controle WebSocket inválido.

sync-websocket-the-jmap-server-sent-a-websocket-3 = O servidor JMAP enviou uma continuação WebSocket sem uma mensagem.

sync-websocket-the-jmap-server-started-a-websocket = O servidor JMAP iniciou uma mensagem WebSocket dentro de outra.

sync-websocket-the-jmap-server-sent-a-binary = O servidor JMAP enviou uma mensagem WebSocket binária.

sync-websocket-the-jmap-server-sent-text-that = O servidor JMAP enviou texto que não é UTF-8.

sync-websocket-the-jmap-server-sent-an-unknown = O servidor JMAP enviou um quadro WebSocket desconhecido.

sync-wire-mail-server-response-exceeds-the-32 = A resposta do servidor de e-mail excede o limite de 32 MB de comandos da sessão

sync-wire-mail-server-command-timed-out = O comando do servidor de e-mail expirou

sync-rest-it-no-longer-exists-at-the = Ele não existe mais no servidor.

sync-rest-your-sign-in-expired-reconnect-the = Seu login expirou. Reconecte a conta em Ajustes.

sync-rest-the-server-pointed-elsewhere = { $service } apontou para outro lugar; a solicitação não foi enviada.

sync-rest-couldnt-reach = Não foi possível acessar { $service }. Verifique sua conexão.

sync-rest-didnt-accept-the-sign-in = { $service } não aceitou o login: { $message }

sync-rest-is-limiting-requests = { $service } está limitando as solicitações ({ $status }); o Picacho tentará novamente mais tarde.

sync-rest-answered = { $service } respondeu { $status }: { $message }

sync-rest-the-answer-was-too-large = A resposta do servidor foi grande demais.

sync-gmail-gmail-left-a-request-unanswered = O Gmail deixou parte de uma solicitação sem resposta. Tente novamente.

sync-gmail-gmail-sent-no-source = O Gmail não enviou o código-fonte da mensagem.

sync-gmail-gmail-answered-a-batch-in-a = O Gmail respondeu em um formato que o Picacho não lê.

sync-graph-signed-or-encrypted-mail-this-large = E-mails assinados ou criptografados tão grandes não podem ser enviados inteiros pelo Microsoft 365: desative a formatação (ele então vai como PGP em linha), envie os arquivos separadamente, ou desative Assinar e Criptografar.

sync-graph-microsoft-gave-nowhere-to-upload = O Microsoft 365 não deu onde enviar o anexo.

sync-graph-the-message-is-too-large-to = A mensagem é grande demais para ser salva de uma vez no Microsoft 365.

sync-ews-couldnt-reach-the-exchange-server = Não foi possível acessar o servidor Exchange em { $url }. Verifique sua conexão.

sync-ews-exchange-didnt-accept-the-sign-in = O Exchange não aceitou o login. Verifique o nome de usuário (DOMINIO\nome ou nome@dominio) e a senha.

sync-ews-this-server-accepts-only-basic-sign-in = Este servidor Exchange aceita apenas login Basic, que envia a sua própria senha em vez de uma prova dela. Se você confia no servidor, ative “Permitir login Basic” e tente novamente.

sync-ews-basic-sign-in-is-only-sent-over-https = O login Basic envia a sua própria senha, então o Picacho só o usa com o servidor Exchange da própria conta por HTTPS.

sync-ews-exchange-wont-hold-the-stream-open = O Exchange (ou algo no caminho até ele) continua encerrando de imediato a espera por novos e-mails; a caixa de entrada é verificada a cada meio minuto.

sync-ews-exchange-answered = O Exchange respondeu { $status }: { $message }
sync-activesync-folders-changed = As pastas do servidor mudaram. Tente de novo.
sync-activesync-device-not-allowed = O Exchange não deixou o Picacho sincronizar esta caixa. Sua organização talvez precise permitir este dispositivo.
sync-activesync-wipe-requested = Sua organização pediu para apagar este dispositivo. O Picacho não apagou e parou de sincronizar esta conta.
sync-activesync-policy-refused = Sua organização exige uma senha de dispositivo ou criptografia que o Picacho não aplica.
# $status: a number the server answered with
sync-activesync-answered = O Exchange ActiveSync respondeu com o status { $status }.
sync-activesync-not-offered = Este servidor não oferece o Exchange ActiveSync.

sync-feed-isnt-a-calendar-address = { $url } não é o endereço de uma agenda: ele começa com webcal://, https:// ou http://.

sync-feed-couldnt-reach = Não foi possível acessar { $host }

sync-feed-answered = { $host } respondeu { $status }

sync-feed-is-too-large = A agenda em { $host } é grande demais para assinar.

sync-feed-isnt-a-calendar = O que { $host } enviou não é uma agenda.

sync-feed-proton-booking-page = Essa é uma página de agendamento do Proton Calendar, para marcar um horário em um navegador, não uma agenda para assinar. O link público de uma agenda do Proton termina em calendar.ics.

sync-google-youre-not-a-guest-of-this-event = O Google não lista você como convidado deste evento.

sync-google-photo-too-large = A foto deste contato é grande demais para enviar ao Google. Use uma menor.

sync-google-photo-unreadable = A foto deste contato não é uma imagem que o Picacho consiga ler, então não é enviada ao Google.

sync-proton-pim-proton-answered = O Proton respondeu { $status } (código { $code }): { $message }

sync-proton-pim-this-contact-couldnt-be-read-whole = Parte deste contato do Proton não pôde ser lida ou verificada aqui, então ele não é alterado aqui: salvá-lo perderia essa parte. Edite-o no Proton Mail.

sync-proton-pim-proton-didnt-take-the-contact = O Proton não aceitou o contato: { $message }

sync-proton-pim-proton-didnt-take-the-event = O Proton não aceitou o evento: { $message }

sync-proton-pim-this-calendars-keys-couldnt-be = Não foi possível desbloquear as chaves desta agenda.

sync-proton-pim-this-proton-calendar-is-read-only = Esta agenda do Proton é somente leitura.

sync-proton-pim-proton-didnt-delete-the-contact = O Proton não excluiu o contato.

sync-proton-calendar-not-a-proton-id = O Proton respondeu com um identificador que o Picacho não aceita.

sync-proton-calendar-name-too-long = O nome de uma agenda do Proton tem no máximo { $most } caracteres.

sync-proton-calendar-no-address-for-a-calendar = Esta conta Proton não tem endereço que possa ter uma agenda.

sync-proton-calendar-not-an-address = O Proton não aceita { $email } como endereço de convidado.

sync-proton-calendar-too-many-guests = Um evento do Proton Calendar tem no máximo { $most } convidados.

sync-proton-calendar-uid-unusable = O identificador deste evento não pode ser guardado no Proton Calendar.

sync-proton-calendar-not-an-answer = O Proton Calendar aceita aceitar, talvez e recusar como respostas.

sync-proton-calendar-not-a-guest = O Proton Calendar não lista você como convidado deste evento.

sync-proton-aliases-this-sign-in-has-no-pass-access = O Proton não deu ao login do Picacho acesso ao Proton Pass, onde o Proton guarda os aliases dele (ausente: { $missing }).

sync-proton-aliases-pass-has-an-extra-password = O Proton recusou o Proton Pass para esta sessão (código 9108): ele precisa da senha extra do Pass da conta (informe-a com a conta Proton em Ajustes → Encaminhamento) ou, sem uma, de um registro ao qual o Proton dê acesso ao Pass.

sync-proton-aliases-the-pass-extra-password-is-wrong = O Proton não aceitou a senha extra do Proton Pass.

sync-proton-aliases-pass-is-locked = O Proton Pass está bloqueado com um PIN para esta sessão. Desbloqueie-o no Proton Pass e tente novamente.

sync-proton-aliases-this-registration-has-no-pass-access = O Proton não dá acesso ao Pass à sessão que o Picacho usa para o Proton Pass ({ $app }), e a conta não tem senha extra do Pass que daria. Escopos dela: { $scopes }.

sync-proton-aliases-sign-in-to-proton-pass = Entre no Proton Pass para gerenciar estes aliases.

sync-proton-aliases-proton-ended-the-pass-session = O Proton encerrou a sessão do Proton Pass. Entre no Proton Pass novamente para gerenciar estes aliases.

sync-proton-aliases-addresses-dont-have-that = { $email } é um dos endereços Proton próprios da conta, que não têm isso; somente os aliases do Proton Pass têm.

sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = O Proton não deixa esta conta excluir endereços. Desative-o em vez disso.

sync-proton-aliases-not-a-proton-alias = { $email } não é um dos aliases desta conta Proton.

sync-proton-aliases-not-a-proton-contact = Esse contato não é de um alias do Proton.

sync-proton-aliases-not-a-proton-mailbox = Essa não é uma das caixas de correio de alias do Proton.

sync-proton-aliases-a-pass-key-wouldnt-open = Não foi possível abrir uma chave do Proton Pass com as chaves desta conta.

sync-proton-aliases-proton-wont-make-more-aliases = O Proton não criará mais aliases neste plano.

sync-proton-aliases-proton-no-longer-offers-that-domain = O Proton não oferece mais esse domínio. Escolha outro.

sync-proton-aliases-proton-has-no-mailbox-to-forward = O Proton não tem caixa de correio para a qual encaminhar o alias.

sync-proton-aliases-the-new-alias-was-made-but = O novo alias foi criado, mas não foi possível ler a resposta do Proton. Atualize para vê-lo.

sync-proton-aliases-proton-didnt-give-a-reverse-alias = O Proton não forneceu um endereço para escrever para { $contact }.

sync-sieve-smaller-than-kb = Menor que (KB)

sync-sieve-has-attachments = Tem anexos

sync-dav-the-server-didnt-add-it = O servidor não o adicionou.
sync-dav-the-server-didnt-say-where-it = O servidor não informou onde o colocou.
sync-dav-that-name-cant-be-used = Esse nome não pode ser usado.
sync-dav-the-server-didnt-change-the-binding = O servidor não o moveu nem o vinculou.
sync-dav-that-would-put-a-collection-inside = Isso colocaria uma coleção dentro de si mesma.
sync-dav-something-already-has-that-name = Algo lá já tem esse nome.

sync-dav-acl-that-conflicts-with-access-the = Isso conflita com um acesso que o servidor mantém fixo.
sync-dav-acl-the-server-only-takes-simpler = O servidor só aceita um compartilhamento mais simples que esse.
sync-dav-acl-the-server-doesnt-offer-that = O servidor não oferece esse tipo de acesso.
sync-dav-acl-the-server-doesnt-know-that = O servidor não conhece essa pessoa.
sync-dav-acl-the-server-requires-an-entry = O servidor exige um acesso que ele guarda para si.
sync-dav-acl-the-server-didnt-change-who = O servidor não alterou quem tem acesso.

sync-jcal-the-data-is-malformed = Os dados da agenda ou do contato estão malformados.

sync-tzdist-the-answer-is-too-large = A resposta do serviço de fusos horários é grande demais.
sync-tzdist-the-address-isnt-valid = O endereço do serviço de fusos horários não é válido.
sync-tzdist-the-address-must-start-with-https = O endereço do serviço de fusos horários deve começar com https://.
sync-tzdist-the-service-pointed-elsewhere = O serviço de fusos horários apontou para outro site.
sync-tzdist-couldnt-reach-the-time-zone-service = Não foi possível acessar o serviço de fusos horários.
sync-tzdist-the-service-doesnt-have-that-zone = O serviço de fusos horários não tem esse fuso horário.
sync-tzdist-the-service-answered = O serviço de fusos horários respondeu { $status }.
sync-tzdist-the-services-answer-couldnt-be-read = Não foi possível ler a resposta do serviço de fusos horários.
sync-tzdist-the-service-doesnt-offer-time-zones = O serviço de fusos horários não oferece fusos horários.

sync-caldav-share-type-a-name-or-address = Digite um nome ou endereço.
sync-caldav-share-the-server-didnt-keep-your-hours = O servidor de agenda não guardou o seu horário de trabalho.

sync-ical-participants = Participantes
sync-ical-places = Locais
sync-ical-resources = Recursos
sync-ical-links = Links
sync-ical-about = Sobre

sync-ical-in-the-calendar = { $calendar ->
    [hebrew] no calendário hebraico
    [chinese] no calendário chinês
    [dangi] no calendário coreano
    [ethiopic] no calendário etíope
    [ethioaa] no calendário etíope
    [coptic] no calendário copta
    [persian] no calendário persa
    [indian] no calendário nacional indiano
    [buddhist] no calendário budista
    [japanese] no calendário japonês
    [roc] no calendário Minguo
    [julian] no calendário juliano
    [islamic] no calendário islâmico
    [islamic-civil] no calendário islâmico
    [islamic-tbla] no calendário islâmico
    [islamic-rgsa] no calendário islâmico
    [islamic-umalqura] no calendário islâmico (Umm al-Qura)
   *[other] no calendário { $calendar }
}
sync-caldav-this-calendar-cant-repeat-events-in = Esta agenda não consegue repetir eventos pelo calendário { $calendar }.

sync-webpush-the-push-message-is-malformed = Uma mensagem push do servidor está malformada.
sync-webpush-the-push-message-couldnt-be-decrypted = Não foi possível descriptografar uma mensagem push do servidor.
sync-jmap-push-the-push-address-isnt-valid = O endereço de push não é um endereço https:// válido.
sync-jmap-push-the-server-refused-the-subscription = O servidor JMAP recusou a assinatura de push: { $reason }

sync-imap-extra-that-filter-name-cant-be-used = Esse nome não pode ser usado.
sync-imap-extra-the-server-didnt-sign-out = O servidor IMAP não encerrou a sessão.
sync-imap-extra-the-server-wont-run-scripts-for = O servidor não executa filtros para esta pasta.
sync-imap-this-accounts-mail-is-on = Os e-mails desta conta estão em { $host }. Altere o servidor de entrada para ele.
sync-imap-that-folder-is-kept-on-another = Essa pasta é guardada em outro servidor.

sync-smtp-thats-not-a-domain-name = Isso não é um nome de domínio.
sync-smtp-the-server-cant-start-delivering-queued = Não é possível pedir a { $host } que entregue e-mails em espera (sem ETRN).
sync-smtp-the-server-refused-to-deliver-queued = O servidor se recusou a entregar os e-mails em espera: { $explained }
sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } não retransmite e-mails sob demanda (sem ATRN).
sync-smtp-odmr-the-relay-refused = O relay se recusou a entregar os e-mails: { $explained }
sync-smtp-odmr-the-relay-closed-the-connection = O relay fechou a conexão.
sync-smtp-odmr-a-relayed-message-is-too-large = Uma mensagem retransmitida é grande demais.
sync-smtp-odmr-the-relay-sent-too-many-messages = O relay enviou mensagens demais de uma vez.
sync-ical-related-to = Relacionado a
sync-ical-related = { $kind } { $target }
sync-ical-related-with-gap = { $kind } { $target } ({ $minutes } min)
sync-ical-groups = Grupos
sync-ical-data = Dados

sync-smtp-mtqp-not-a-tracking-server = O servidor não respondeu como um servidor de rastreamento de mensagens.

sync-smtp-mtqp-the-server-closed-the-connection = O servidor de rastreamento fechou a conexão.

sync-smtp-mtqp-the-answer-is-too-long = A resposta do servidor de rastreamento é longa demais.

sync-smtp-mtqp-refused = { $host } se recusou a rastrear e-mails: { $explained }

sync-smtp-mtqp-wouldnt-say = { $host } não quis informar o que aconteceu com a mensagem: { $explained }

sync-smtp-mtqp-data-before-encryption = { $host } enviou dados antes de a criptografia começar.

sync-smtp-mtqp-couldnt-find = Não foi possível encontrar o servidor de rastreamento { $host }.

sync-smtp-mtqp-couldnt-connect = Não foi possível conectar ao servidor de rastreamento { $host }: { $error }

sync-smtp-mtqp-not-tracked = Esta mensagem não foi enviada com rastreamento.

sync-ldap-the-directory-sent-an-answer = O diretório enviou uma resposta que não pôde ser lida.

sync-ldap-an-answer-from-the-directory-was-too-large = Uma resposta do diretório foi grande demais para ser lida.

sync-ldap-isnt-a-search-filter = “{ $filter }” não é um filtro de busca, como (objectClass=person).

sync-ldap-isnt-an-ldap-address = “{ $url }” não é um endereço de diretório, como ldaps://ldap.exemplo.com/dc=exemplo,dc=com.

sync-ldap-the-address-asks-for-an-extension = O endereço do diretório exige a extensão { $name }, que o Picacho não aceita.

sync-ldap-the-directory-didnt-accept-the-user = O diretório não aceitou o nome de usuário ou a senha.

sync-ldap-the-directory-wants-a-stronger-sign = O diretório exige um login mais forte do que uma senha por esta conexão.

sync-ldap-the-directory-has-no-entry = O diretório não tem a entrada { $base }. Verifique o DN base no endereço dele.

sync-ldap-the-directory-doesnt-let-this-user = O diretório não permite que este usuário leia as pessoas dele.

sync-ldap-the-directory-sent-picacho-to-another = O diretório encaminhou o Picacho para outro servidor ({ $to }). Use o endereço desse servidor em vez disso.

sync-ldap-the-directory-is-busy-or-unavailable = O diretório está ocupado ou indisponível: { $message }

sync-ldap-the-directory-answered = O diretório respondeu com o erro { $code }: { $message }

sync-ldap-the-directory-closed-the-connection = O diretório fechou a conexão. { $message }

sync-ldap-couldnt-connect-securely-to-the-directory = Não foi possível conectar com segurança ao diretório: { $error }

sync-ldap-a-client-certificate-needs-tls = Entrar com um certificado de cliente exige uma conexão criptografada: um endereço ldaps://, ou um diretório que ofereça StartTLS.

sync-ldap-the-directory-doesnt-offer-starttls = O diretório não oferece StartTLS, então a conexão dele não pode ser criptografada. Use um endereço ldaps:// se ele tiver um. { $message }

sync-ldap-sign-in-with-both-a-user-and = Informe um usuário (um DN, ou usuario@dominio para o Active Directory) e uma senha, ou nenhum dos dois para ler o diretório sem fazer login.

sync-ldap-the-directory-didnt-say-where-its = O diretório não informou onde estão as pessoas dele. Adicione um DN base ao endereço dele, como ldaps://ldap.exemplo.com/dc=exemplo,dc=com.

sync-ldap-type-part-of-a-name-or-address = Digite parte de um nome ou endereço para buscar no diretório.

sync-ldap-no-directory-server-was-found = Nenhum servidor de diretório foi encontrado.

sync-ldap-name-the-directorys-server-or-its = Informe o servidor do diretório (ldaps://ldap.exemplo.com), ou um DN base com o domínio dele (ldap:///dc=exemplo,dc=com) ou entre como usuario@dominio para que ele possa ser encontrado.

sync-ldap-the-current-password-is-wrong = A senha atual está incorreta.

sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] O diretório recusou a nova senha.
       *[why] O diretório recusou a nova senha: { $message }
    }

sync-ldap-the-directory-doesnt-let-you-change = O diretório não permite que você altere esta senha.

sync-ldap-changing-the-password-needs-encryption = A senha só pode ser alterada por uma conexão criptografada.

sync-ldap-the-directory-doesnt-change-passwords = O diretório não oferece alteração de senhas.

sync-ldap-the-directory-didnt-say-whether-the-password = O diretório não informou se a senha foi alterada. Se a antiga parar de funcionar, use a nova.

sync-ldap-write-a-new-password = Digite uma nova senha.

sync-google-share-not-someone-to-share-with = Isso não é alguém com quem compartilhar: digite o endereço da pessoa.

sync-google-share-its-yours-already = Já é seu; compartilhe-o com outra pessoa.

sync-google-share-anyone = Qualquer pessoa (público)

sync-google-share-everyone-at = Todos em { $domain }

sync-google-share-contacts-arent-delegated = O Google não permite que esta conta delegue seus contatos: o Google Workspace só deixa contas que os administradores dele permitem fazer isso, e outras contas Google não podem.

sync-graph-share-exchange-doesnt-allow-that-access = O Exchange não permite esse acesso para eles.

sync-graph-share-your-organization = Sua organização

sync-graph-share-its-yours-already = Já é seu; compartilhe-o com outra pessoa.

sync-graph-share-not-an-address = Digite o endereço da pessoa com quem compartilhar.

sync-ews-share-only-calendars-have-free-busy = Somente agendas são compartilhadas como livre/ocupado; compartilhe isto para leitura, ou para leitura e escrita.

sync-ews-share-no-such-folder = O Exchange não encontrou essa pasta.

sync-ews-share-this-folder-isnt-shared = Somente agendas e pastas de contatos são compartilhadas daqui.

sync-ews-share-too-many-entries = Esta pasta é compartilhada com mais de { $most } pessoas e grupos; altere o compartilhamento dela no Outlook.

sync-ews-share-an-entry-names-no-one = O Exchange listou alguém com quem esta pasta é compartilhada sem dizer quem, então o compartilhamento dela não é alterado aqui; altere-o no Outlook.

sync-ews-share-everyone-in-your-organization = Todos na sua organização

sync-ews-share-people-outside-your-organization = Pessoas fora da sua organização

sync-ews-share-its-yours-already = Já é seu; compartilhe-o com outra pessoa.

sync-ews-share-not-an-address = Digite o endereço da pessoa com quem compartilhar.

sync-oauth-dropbox-port-busy = Outro app está usando a porta { $port }, para onde o Dropbox envia o login de volta. Feche-o e tente novamente.

sync-oauth-dropbox-not-registered = Esta versão do Picacho não tem chave de app do Dropbox (PICACHO_DROPBOX_APP_KEY em Ajustes → Desenvolvedor → Configuração).

sync-proton-drive-no-access = O Proton não dá acesso ao Proton Drive à sessão com a qual o Picacho entrou ({ $app }). Escopos dela: { $scopes }.

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = Esta chave de segurança não está configurada para isso. Use outra, ou configure esta em Ajustes → Privacidade.

fido-secret-this-security-key-has-no-hmac-secret = Esta chave de segurança não consegue guardar um segredo para o Picacho (falta a extensão hmac-secret do FIDO2). A maioria das chaves FIDO2 tem; as antigas, só U2F, não.

fido-secret-this-security-key-no-longer-verifies = Esta chave de segurança foi configurada com o PIN, mas agora não tem nenhum (ela foi redefinida?). Defina um PIN nela de novo, ou use outra chave.

fido-secret-the-security-key-didnt-answer = A chave de segurança não respondeu. Tente de novo.

sync-smtp-the-plus-address-tag-isnt-valid = “{ $tag }” não pode ser uma tag de endereço com +: use letras, números, “-”, “_” ou “.”, até 40, em um endereço sem “+” próprio.

sync-dav-server-collections-made-elsewhere = Agendas, listas de tarefas, cadernos e catálogos de endereços são criados no Picacho ou na conta deles.
sync-dav-server-collections-deleted-elsewhere = Agendas, listas de tarefas, cadernos e catálogos de endereços são excluídos no Picacho ou na conta deles.
sync-dav-server-read-only = Esta coleção é somente leitura para este app.
sync-dav-server-utf8 = Os itens são enviados como texto UTF-8.
sync-dav-server-wrong-kind = Isso não é um item do tipo desta coleção.
sync-dav-server-report-of-collection = Relatórios são pedidos a uma agenda ou catálogo de endereços.
sync-dav-server-report-not-offered = Esse relatório não é oferecido.
sync-dav-server-this-device-only = Somente apps deste dispositivo podem se conectar.
sync-dav-server-no-web-pages = Páginas da web não podem se conectar.
sync-dav-server-sign-in = Entre com o nome de usuário e a senha de app que o Picacho deu a este app.
sync-dav-server-too-large = É grande demais.
sync-dav-server-wrong-password = Essa não é uma senha de app dada pelo Picacho, ou ela foi revogada.
sync-dav-server-not-answered = Não foi possível responder à solicitação.

sync-tuta-tuta-ended-this-session-sign-in = O Tuta encerrou esta sessão. Entre novamente.
sync-tuta-couldnt-reach-tuta = Não foi possível acessar o Tuta: { $why }
sync-tuta-tuta-doesnt-accept-this-version = O Tuta não aceita esta versão do Picacho. Atualize o Picacho.
sync-tuta-tuta-says-this-account-cant = Segundo o Tuta, esta conta não pode ser usada agora.
sync-tuta-tuta-didnt-accept-that-email = O Tuta não aceitou esse e-mail e essa senha.
sync-tuta-this-sign-in-has-ended = Este login terminou. Comece de novo.
sync-tuta-enter-the-code-from-your = Digite o código do seu app autenticador.
sync-tuta-tuta-didnt-accept-that-code = O Tuta não aceitou esse código. Digite o código atual.
sync-tuta-this-tuta-account-has-no = Esta conta do Tuta não tem caixa de correio.
sync-tuta-that-folder-no-longer-exists = Essa pasta não existe mais no Tuta.
sync-tuta-that-attachment-is-no-longer = Esse anexo não está mais no Tuta.
sync-tuta-the-message-couldnt-be-read = Não foi possível ler a mensagem.
sync-tuta-isnt-one-of-this-tuta = { $from } não é um dos endereços desta conta do Tuta.
sync-tuta-these-addresses-dont-exist = Estes endereços não existem: { $addresses }
sync-tuta-this-message-is-no-longer = Esta mensagem não está mais no Tuta.

sync-proton-unavailable = Esta cópia do Picacho não tem registro de app do Proton, então o Proton Mail só se conecta pelo Proton Mail Bridge. Adicione um em Configurações → Desenvolvedor.
sync-tuta-unavailable = Esta cópia do Picacho não tem versão de cliente do Tuta, então o Tuta Mail não pode ser adicionado. Defina uma em Configurações → Desenvolvedor.

sync-tuta-the-contact-couldnt-be-read = Não foi possível ler o contato.
sync-tuta-that-calendar-no-longer-exists = Esse calendário não existe mais no Tuta.
sync-tuta-the-event-couldnt-be-read = Não foi possível ler o evento.

sync-tuta-only-shares-with-tuta-users = { $address } não é um endereço do Tuta. O Tuta compartilha calendários só com usuários do Tuta.

sync-fido-use-a-security-key-here = Use uma chave de segurança aqui.

sync-ical-travel-time = Tempo de deslocamento

sync-ical-travel-minutes = { $minutes } min

sync-ical-location-reminders = Lembretes em um local

sync-ical-on-arriving = Ao chegar a { $places }

sync-ical-on-leaving = Ao sair de { $places }

sync-ical-on-connecting = Ao conectar ao carro

sync-ical-on-disconnecting = Ao sair do carro

sync-ical-reminder = Lembrete

sync-ical-formatted-notes = Notas formatadas

sync-ical-not-a-description = Esse endereço não fornece uma descrição para mostrar.

sync-imap-preauth-before-starttls = O servidor IMAP pulou o STARTTLS (PREAUTH), então o Picacho fechou a conexão sem criptografia

sync-imap-context-no-result = O servidor IMAP não enviou resultado para uma busca que ele mantém atualizada

sync-imap-context-invalid-update = Atualização de busca IMAP inválida

sync-jmap-this-server-cant-sort-mail-so = Este servidor não consegue ordenar e-mails assim.

sync-jmap-this-folder-is-no-longer-on = Esta pasta não está mais no servidor.

sync-jmap-this-jmap-server-doesnt-share-folders = Este servidor JMAP não compartilha pastas: ele não tem diretório de pessoas.

sync-jmap-the-server-didnt-share-the-folder = O servidor não compartilhou a pasta: { $error }

sync-jmap-this-jmap-server-takes-no-uploads = Este servidor JMAP não aceita envios.

sync-jmap-this-jmap-server-offers-no-downloads = Este servidor JMAP não oferece downloads.

sync-jmap-this-jmap-server-keeps-no-files = Este servidor JMAP não guarda arquivos.

sync-jmap-the-server-didnt-keep-the-file = O servidor não guardou o arquivo: { $error }

sync-jmap-the-server-has-no-place-for-files = O servidor não tem uma pasta onde o Picacho possa colocar arquivos.

sync-jmap-the-file-is-too-large-to-attach = O arquivo é grande demais para anexar.

sync-jmap-this-jmap-server-doesnt-snooze = Este servidor JMAP não adia e-mails por conta própria.

sync-jmap-the-server-didnt-snooze = O servidor não adiou a mensagem: { $error }

sync-jmap-it-changed-on-the-server-meanwhile = Isso mudou no servidor nesse meio-tempo. Veja de novo e tente mais uma vez.

sync-jscal-task-lists-have-no-free-busy = As listas de tarefas são compartilhadas para leitura, ou leitura e escrita; livre/ocupado é coisa de agenda.

sync-jscal-enter-an-email-address = Digite um endereço de e-mail.

sync-jscal-the-server-didnt-add-the-invitation-address = O servidor não adicionou o endereço: { $error }

sync-jscal-the-server-didnt-change-the-invitation-address = O servidor não alterou o endereço: { $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = O servidor não removeu o endereço: { $error }

sync-jscal-a-shared-calendar-cant-be-the-default = Uma agenda compartilhada com você não pode ser a sua padrão no servidor.

sync-jscal-the-server-didnt-keep-the-default = O servidor não guardou o padrão: { $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = As configurações de login do servidor precisam ser lidas por https.

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = As configurações de login do servidor são de outro servidor.

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = O servidor não aceita os tokens de login do jeito que o Picacho os envia.

sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } não oferece login pelo navegador. Use uma senha.

sync-oauth-dav-doesnt-let-apps-register = O login do servidor não deixa apps se registrarem. Digite o ID do cliente que o administrador dele forneceu para o Picacho, ou use uma senha.

sync-oauth-dav-sign-in-to-the-server-again = Seu login expirou. Entre no servidor de novo.

sync-proton-kt-data-old = Os dados de Key Transparency desta versão são de { $date }, antigos demais para conferir. Atualize o Picacho.

sync-proton-kt-recipient-failed = { $count ->
    [one] Não enviado: o Key Transparency não conseguiu verificar as chaves que o Proton deu para { $address } ({ $why }).
   *[other] Não enviado: o Key Transparency não conseguiu verificar as chaves que o Proton deu para { $address } e mais { $count } ({ $why }).
}

sync-proton-pin-mismatch = { $host } respondeu com um certificado que não é do Proton, então o Picacho não conectou. Algo nesta rede pode estar lendo suas conexões. ({ $why })

sync-sasl-no-sign-in-can-act-as = { $host } não oferece nenhum método de login que possa agir como { $name }.

sync-proton-calendar-not-a-repeat = Este evento não se repete nesse horário.

sync-proton-share-not-an-address = { $address } não é um endereço de e-mail.

sync-proton-share-purpose-too-long = Mantenha o rótulo em até { $most } caracteres.

sync-proton-share-only-your-own = Só as suas próprias agendas do Proton podem ser compartilhadas ou ter links.

sync-proton-share-not-with-yourself = Este é um dos seus próprios endereços.

sync-proton-share-too-many = Uma agenda do Proton pode ser compartilhada com no máximo { $most } pessoas.

sync-proton-share-not-a-proton-user = { $address } não é usuário do Proton. As agendas do Proton só são compartilhadas com usuários do Proton.

sync-proton-share-too-many-links = Uma agenda do Proton pode ter no máximo { $most } links.

sync-proton-share-invitation-gone = Este convite não existe mais.

sync-proton-share-not-your-address = Esta agenda foi compartilhada com um endereço que não é desta conta.

sync-proton-share-not-verified = A assinatura do convite não confere com a chave fixada para { $from }, então ele não foi aceito.

sync-proton-meet-not-made = O Proton Meet não criou a reunião.

sync-proton-busy-bad-range = O período consultado termina antes de começar.

sync-proton-group-needs-a-name = Dê um nome ao grupo.

sync-proton-group-name-too-long = Mantenha o nome do grupo em até { $most } caracteres.

sync-proton-group-not-a-contact = O Proton guarda os grupos separados dos contatos. Crie um novo contato para o grupo.

sync-proton-group-gone = O Proton não tem mais este grupo. Leia seus contatos de novo.

sync-proton-group-exists = Já existe um grupo chamado { $name }.

sync-proton-group-only-proton-contacts = Um grupo do Proton só pode conter seus contatos do Proton.

sync-proton-group-not-changed = O Proton não alterou o grupo: { $message }

sync-ical-numbered-month = { $leap ->
    [yes] mês bissexto { $month }
   *[no] mês { $month }
}

sync-ical-skip = { $skip ->
    [backward] (antes, quando a data não existe)
   *[forward] (depois, quando a data não existe)
}

sync-dav-server-not-kept = As propriedades não são guardadas aqui.

sync-dav-server-gone = Esse item não existe mais.

sync-dav-server-not-bound = Aqui os itens não podem estar em mais de uma coleção.

sync-dav-server-sharing-off = Os apps não podem compartilhar coleções. Ative isso nos ajustes do Picacho.

sync-dav-server-no-free-busy = Os horários livres e ocupados não são respondidos aqui.

sync-dav-server-no-attachments = Os arquivos dos itens não são guardados aqui.

sync-dav-server-items-only = Só itens são copiados, movidos e vinculados. As agendas e listas de contatos ficam onde estão.

sync-tuta-no-security-key-picacho-can-use = Nenhuma das chaves de segurança desta conta pode ser usada aqui. Aprove o login em outro dispositivo.

sync-tuta-tuta-didnt-accept-that-security-key = O Tuta não aceitou essa chave de segurança.

sync-tuta-not-approved-in-time = O login não foi aprovado a tempo. Tente de novo.

sync-tuta-the-sign-in-was-declined = O login foi recusado ou terminou. Comece de novo.

sync-tuta-shared-folder-fixed = As pastas próprias de uma caixa compartilhada não podem ser renomeadas nem excluídas.

sync-tuta-too-many-rules = O Tuta guarda no máximo { $most } regras da caixa de entrada.

sync-tuta-cant-leave-own-calendar = Esta agenda é sua. Exclua-a.

sync-tuta-list-not-an-address = { $address } não é um endereço de e-mail.

sync-tuta-list-too-long = Uma lista de contatos comporta no máximo { $most } endereços.

sync-tuta-list-name-it = Dê um nome à lista de contatos.

sync-tuta-list-gone = Essa lista de contatos não existe mais.

sync-tuta-list-read-only = Esta lista de contatos foi compartilhada com você somente para leitura.

sync-tuta-template-name-it = Dê um título.

sync-tuta-template-too-long = É longo demais para guardar no Tuta.

sync-tuta-template-tag = O atalho não pode ter espaços e tem no máximo 64 caracteres.

sync-tuta-template-language = Use um código de idioma como en ou de, uma vez cada.

sync-tuta-template-write-it = Escreva primeiro o texto.

sync-tuta-template-gone = Não existe mais no Tuta.

sync-tuta-template-group-gone = Esse grupo de modelos não existe mais.

sync-tuta-template-read-only = Este grupo de modelos foi compartilhado com você somente para leitura.

sync-tuta-template-not-yours-to-share = Só o dono, ou alguém a quem ele permitir, pode compartilhar este grupo de modelos.

sync-proton-address-invalid = Esse não é um endereço válido.

sync-proton-already-sent = O Proton já enviou esta mensagem.

sync-proton-color-invalid = Escolha uma cor como #3366ff.

sync-proton-domain-invalid = Esse não é um nome de domínio válido.

sync-proton-eo-too-large = Esta mensagem protegida por senha é grande demais para abrir aqui.

sync-proton-eo-unreadable = Não foi possível ler esta mensagem protegida por senha.

sync-proton-expiration-too-soon = Escolha uma expiração a pelo menos 15 minutos a partir de agora.

sync-proton-hint-too-long = Mantenha a dica da senha com menos de { $most } caracteres.

sync-proton-import-host-invalid = Esse não é um nome de servidor válido.

sync-proton-import-refused = O Proton não iniciou a importação.

sync-proton-no-such-recipient = { $address } não existe.

sync-proton-password-too-short = Use uma senha de pelo menos { $least } caracteres.

sync-proton-reply-too-long = A resposta automática é longa demais.

sync-proton-schedule-in-the-past = Escolha um horário no futuro.

sync-proton-signature-too-long = A assinatura é longa demais.

sync-proton-undo-too-late = Tarde demais para desfazer: a mensagem foi enviada.

sync-proton-wrong-password = Senha incorreta.

sync-proton-eo-reply-empty = Escreva uma resposta primeiro.

sync-proton-eo-reply-too-long = Essa resposta é longa demais.

sync-proton-eo-too-many-replies = O Proton não aceita mais respostas a esta mensagem.

sync-proton-sieve-problem = Linha { $line }, coluna { $column }: { $message }

sync-proton-security-needs-password = O Proton quer sua senha para isso. Digite-a no campo de senha e tente de novo.

sync-proton-security-wrong-password = O Proton não aceitou essa senha.

sync-proton-security-needs-code = O Proton quer o código do seu app autenticador para isso. Digite-o ao lado da senha e tente de novo.

sync-proton-security-no-such-level = Isso não é uma configuração do registro de logins.

sync-proton-security-not-this-session = Esta é a sessão do próprio Picacho. Remova a conta para encerrá-la.

sync-proton-security-no-such-session = Essa sessão não existe mais.

sync-proton-security-no-such-address = Esse endereço não pertence mais a esta conta.

sync-proton-security-key-not-usable = O Picacho não pode usar essa chave. Desbloqueie-a antes nos ajustes do Proton.

sync-proton-security-compromised-not-primary = Uma chave marcada como comprometida não pode ser a chave principal.

sync-proton-security-primary-stays = A chave principal não pode ser marcada nem excluída. Torne outra chave a principal primeiro.

sync-proton-security-not-a-private-key = Cole uma chave privada OpenPGP em formato armored.

sync-proton-security-key-passphrase-wrong = Essa frase secreta não desbloqueia a chave.

sync-proton-security-key-unreadable = Não foi possível ler a chave: { $why }

sync-proton-security-encryption-fixed = O Proton não deixa alterar a criptografia deste endereço.

sync-proton-aliases-pass-has-no-pgp = Os aliases do Proton Pass não têm configuração de PGP: o e-mail deles fica guardado criptografado na sua caixa do Proton.

sync-proton-drive-no-such-item = Esse item não está mais no Proton Drive.

sync-proton-drive-bad-name = Esse nome não pode ser usado no Proton Drive.

sync-proton-drive-not-a-file = Só arquivos podem ser enviados.

sync-proton-drive-download-failed = O download falhou.

sync-proton-drive-damaged = O arquivo chegou danificado, então não foi salvo.

sync-proton-pass-vault = Cofre

sync-proton-pass-username = Nome de usuário

sync-proton-pass-email = E-mail

sync-proton-pass-password = Senha

sync-proton-pass-passkeys = Passkeys

sync-proton-pass-cardholder = Titular

sync-proton-pass-card-number = Número do cartão

sync-proton-pass-expires = Validade

sync-proton-pass-security-code = Código de segurança

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = Nome completo

sync-proton-pass-phone = Telefone

sync-proton-pass-birthdate = Data de nascimento

sync-proton-pass-organization = Organização

sync-proton-pass-address = Endereço

sync-proton-pass-postal-code = CEP

sync-proton-pass-city = Cidade

sync-proton-pass-region = Estado ou região

sync-proton-pass-country = País

sync-proton-pass-company = Empresa

sync-proton-pass-job-title = Cargo

sync-proton-pass-website = Site

sync-proton-pass-social-security = Número do seguro social

sync-proton-pass-passport = Número do passaporte

sync-proton-pass-license = Número da licença

sync-proton-pass-public-key = Chave pública

sync-proton-pass-private-key = Chave privada

sync-proton-pass-network = Rede

sync-proton-pass-alias = Alias

sync-proton-pass-too-long = Longo demais para salvar.

sync-proton-pass-needs-title = Dê um título.

sync-proton-pass-no-such-item = Esse item não está mais no Proton Pass.

sync-proton-pass-change-in-pass = Altere este tipo de item no Proton Pass.

sync-tuta-bad-calendar-address = Esse não é um endereço de agenda que o Picacho consiga ler.

sync-tuta-calendar-name-too-long = Dê à agenda um nome mais curto.

sync-tuta-too-many-reminders = Uma agenda guarda no máximo 10 lembretes padrão.

sync-tuta-not-a-domain = { $domain } não é um nome de domínio.

sync-tuta-not-an-alias = { $local } não pode iniciar um endereço. Use letras, dígitos, pontos, hifens e sublinhados.

sync-tuta-alias-not-available = { $address } não está disponível.

sync-tuta-no-more-aliases = Seu plano do Tuta não tem mais aliases.

sync-tuta-primary-stays = O endereço principal não pode ser desligado.

sync-tuta-name-too-long = Use um nome mais curto.

sync-tuta-name-the-signature = Dê um nome à assinatura.

sync-tuta-signature-too-long = Essa assinatura é longa demais.

sync-tuta-choose-a-signature = Escolha uma assinatura para e-mails novos.

sync-tuta-bad-reminder = O Tuta guarda os lembretes em minutos inteiros antes do início.

sync-tuta-password-too-short = Use uma senha de pelo menos { $least } caracteres.

sync-tuta-password-too-long = Essa senha é longa demais.

sync-tuta-recipient-keys-changed = Nada foi enviado. As chaves destes destinatários mudaram desde que você as verificou: { $addresses }

sync-tuta-message-too-large = Esta mensagem é grande demais para o Tuta.

sync-tuta-too-many-failed-sends = Houve envios demais com falha. Tente de novo mais tarde.

sync-tuta-no-passwords-from-shared = Uma caixa compartilhada não pode enviar e-mail protegido por senha. Remova a senha ou envie do seu próprio endereço.

sync-tuta-too-late-to-take-back = Tarde demais: o Tuta já enviou.

sync-tuta-wrong-external-password = O Tuta não aceitou essa senha.

sync-tuta-link-outdated = Este link está desatualizado. Abra o mais recente que você recebeu.

sync-tuta-not-a-protected-link = Isso não é um link para uma mensagem do Tuta protegida por senha.

sync-tuta-reply-empty = Escreva uma resposta primeiro.

sync-tuta-reply-too-long = Essa resposta é longa demais.

sync-reply-too-many-files = Uma resposta leva no máximo { $most } arquivos.

sync-reply-files-too-large = Os arquivos de uma resposta somam no máximo { $most } MB.

sync-tuta-cant-reply-from-here = Esta mensagem não pode ser respondida pela caixa do Tuta dela.

sync-tuta-drive-none = Esta conta Tuta não tem Tuta Drive.

sync-tuta-drive-unreadable = Não foi possível descriptografar as pastas do Tuta Drive.

sync-tuta-drive-link-gone = Esse arquivo não é mais compartilhado pelo Tuta Drive.

sync-tuta-drive-link-password-empty = Digite uma senha para os links.

sync-tuta-drive-link-password-invalid = Use uma senha de link mais curta, sem tabulações nem quebras de linha.

sync-proton-kt-key-failed = O Key Transparency não conseguiu verificar as chaves que o Proton deu para { $address } ({ $why }).

sync-proton-drive-cant-move-there = Os itens só podem ser movidos para outra pasta do mesmo drive.

sync-proton-pass-totp = Segredo do código de uso único

sync-proton-pass-bad-date = Escreva a data como AAAA-MM-DD.

sync-proton-pass-bad-totp = Isso não é um segredo de código de uso único nem um endereço otpauth://.

sync-proton-pass-file-too-large = Esse arquivo é grande demais para baixar aqui.

sync-tuta-label-name = Digite um nome de rótulo sem “/”.

sync-tuta-not-a-label = Isso é uma pasta, não um rótulo.

sync-tuta-label-exists = Já existe um rótulo chamado { $name }.

sync-tuta-other-mailbox = Uma pasta só pode ser movida dentro da própria caixa.

sync-tuta-folder-holds-no-folders = Essa pasta não pode conter outras pastas.

sync-tuta-unsubscribe-link = Esse link de cancelamento de inscrição não é um link web seguro.

sync-tuta-too-many-reported = Denuncie menos mensagens de uma vez.

sync-tuta-this-session = Essa é a sessão do próprio Picacho. Remova a conta para encerrá-la.

sync-tuta-wrong-password = Senha incorreta.

sync-tuta-code-doesnt-match = Esse código não confere. Confira a chave no seu app e tente de novo.

sync-tuta-identity-key-not-made = O Tuta não guardou a nova chave de identidade. Tente de novo.

sync-tuta-not-an-address = Digite um único endereço de e-mail.

sync-tuta-fingerprint-changed = A chave mudou enquanto você a comparava. Procure-a de novo.

sync-tuta-no-identity-key = O Tuta não tem chave de identidade para { $address }.

sync-caldav-journal-not-repeating = Esta nota não se repete.

sync-dav-sharing-the-server-didnt-share-it = O servidor não alterou com quem está compartilhado.

sync-dav-sharing-invitation-gone = Esse convite não está mais no servidor.

sync-dav-sharing-the-server-didnt-take-the-answer = O servidor não aceitou sua resposta.

sync-dav-sharing-invited = { $name } (convidado)

sync-dav-sharing-declined = { $name } (recusou)

sync-dav-sharing-unknown = { $name } (desconhecido do servidor)

sync-dav-sharing-free-busy-isnt-shared-here = Este servidor compartilha agendas para ler ou alterar, não apenas livre/ocupado.

sync-dav-push-the-push-couldnt-be-read = Não foi possível ler o push do servidor de agenda.

sync-dav-push-the-server-didnt-subscribe = O servidor não assinou os pushes.

sync-caldav-proxy-the-server-has-no-delegates = Este servidor de agenda não tem delegados.

sync-caldav-proxy-not-your-own-delegate = Você não pode ser seu próprio delegado.

sync-caldav-proxy-the-server-didnt-change-it = O servidor não alterou seus delegados.

sync-dav-edit-that-collection-has-it-already = Já está nela.

sync-fido-the-key-made-an-odd-credential = Não foi possível ler a resposta da chave. Tente outra chave.

sync-fido-the-key-made-a-credential-for-another-site = A chave respondeu para outro site.

sync-fido-the-key-cant-make-the-kind-of = O Tuta precisa de uma chave P-256, e esta chave criou outro tipo.

sync-tuta-new-key-not-asked-for = O Tuta não pediu a nova chave.

sync-tuta-new-key-removed = A chave não foi mantida, pois não conseguiu fazer login: { $why }

sync-tuta-new-key-not-removed = A chave não conseguiu fazer login e não pôde ser removida de novo. Remova-a em Login em duas etapas. { $why }

sync-dav-out-of-time = Não houve tempo para terminar de ler o servidor.

sync-dns-address-invalid = Esse não é um endereço de DNS por HTTPS.

sync-dns-address-not-https = O endereço precisa começar com https://.

sync-dns-not-found = O nome não foi encontrado.

sync-dns-address-not-tls = Informe o nome do serviço, como dns.example, ou um endereço tls://.

sync-dns-tls-address-invalid = Esse não é um endereço de DNS sobre TLS.

sync-dns-address-not-quic = Informe o nome do serviço, como dns.example, ou um endereço quic://.

sync-dns-quic-address-invalid = Esse não é um endereço de DNS sobre QUIC.

sync-dns-quic-port-refused = DNS sobre QUIC não pode usar a porta 53.

sync-dns-service-without-quic = Este serviço não oferece DNS sobre QUIC.

sync-dns-encrypted-unavailable = Não é possível usar o serviço de DNS criptografado.

sync-dns-encrypted-timed-out = O serviço de DNS criptografado não respondeu a tempo.
sync-dns-service-records-unavailable = O serviço de DNS criptografado não conseguiu descobrir como chegar a { $host }.

sync-oauth-signed-request-needs-key = Este login só aceita solicitações assinadas. Informe a chave privada do app no lugar do segredo do cliente.

sync-oauth-exchange-not-an-access-token = O servidor de login não deu um token de acesso para este servidor.

sync-oauth-key-kind-unsupported = O Picacho aceita chaves RSA de 2048 bits ou mais e chaves P-256, Ed25519 e Ed448.

sync-oauth-key-alg-not-taken = O serviço de login não aceita chaves { $alg }. Peça ao administrador uma chave RSA ou P-256.

sync-oauth-token-bound-to-another-certificate = O serviço de login vinculou o token a outro certificado.

sync-oauth-key-unreadable = O arquivo não tem uma chave privada que o Picacho consiga ler. Chaves protegidas por frase secreta não são aceitas.

sync-oauth-pushed-request-refused = O serviço de login não aceitou o pedido de login.

sync-oauth-service-account-unreadable = Esse não é um arquivo de chave de conta de serviço.

sync-oauth-service-account-google-only = Chaves de conta de serviço funcionam só com contas do Google.

sync-oauth-service-account-needs-address = Digite o endereço em nome do qual a conta de serviço age.

sync-oauth-device-unreadable = O serviço de login enviou um código que o Picacho não consegue usar.

sync-oauth-device-expired = O código expirou. Tente de novo.

sync-oauth-device-not-offered = Esta conta não pode entrar em outro dispositivo.

sync-oauth-step-up-sign-in-again = O servidor pede um login mais recente ou mais forte. Entre de novo.

sync-oauth-step-up-still-refused = O servidor ainda não aceita este login. Pergunte ao administrador dele o que é preciso.

sync-oauth-step-up-unmet = O serviço de login não consegue fazer o login que o servidor pede. Fale com seu administrador.

sync-sieve-this-server-cant-add-invitations = Este servidor não consegue adicionar convites à agenda a partir de um filtro.

sync-sieve-only-one-filter-can-add = Só um filtro pode adicionar convites à agenda.

sync-sieve-a-filter-that-refuses-mail = Os filtros não podem recusar e-mails e adicionar convites à agenda ao mesmo tempo.

sync-sieve-enter-the-time-mail-comes-back = Digite a hora em que o e-mail volta, como 08:00.

sync-sieve-this-server-cant-snooze = Este servidor não pode adiar e-mails por um filtro.

sync-sieve-a-filter-cant-refuse-and-snooze = Um filtro não pode recusar e adiar o mesmo e-mail.

sync-sieve-parse-snooze-takes-times = “snooze” recebe uma única lista de horas.
