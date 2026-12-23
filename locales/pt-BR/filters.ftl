# Picacho in Brazilian Portuguese: a community translation of locales/en/filters.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

filters-text-to-look-for = Texto a procurar

filters-header-name = Nome do cabeçalho

filters-address-reason-or-label = Endereço, motivo ou etiqueta

filters-out-of-office = Fora do escritório

filters-im-away-until-monday-and-will = Estou ausente até segunda-feira e responderei quando voltar.

filters-2026-12-20-optional = 2026-12-20 (opcional)

filters-2026-12-31-optional = 2026-12-31 (opcional)

filters-type-what-the-filter-looks-for = Digite o que o filtro procura.

filters-choose-what-the-filter-does = Escolha o que o filtro faz.

filters-name-the-header-the-filter-looks = Informe o cabeçalho que o filtro examina.

filters-enter-the-address-mail-is-sent = Informe o endereço para o qual o e-mail é encaminhado.

filters-write-why-mail-is-refused = Escreva por que o e-mail é recusado.

filters-name-the-label = Dê um nome à etiqueta.

filters-filters-saved-on-the-server = Filtros salvos no servidor

filters-from-the-server = Do servidor: { $t }

filters-server-administrator = Administrador do servidor: { $t }

filters-this-server-also-offers-this-mailbox = Este servidor também oferece esta caixa de correio por JMAP ({ $host }), que sincroniza mais rápido e recebe alterações por push.

filters-made-while-offline-will-reach-the = { $count ->
        [one] Uma alteração feita
       *[other] { $shown } alterações feitas
    } offline chegará ao servidor na próxima conexão.

filters-asking-the-server = Consultando o servidor…

filters-asking-the-server-for-its-filters = Pedindo os filtros ao servidor…

filters-this-server-doesnt-offer-filters-managesieve = Este servidor não oferece filtros (ManageSieve).

filters-try-again = Tentar novamente

filters-archive = Arquivo

filters-spam = Spam

filters-trash = Lixeira

filters-keep-in-the-inbox = manter na caixa de entrada

filters-move-to = mover para { $folder }

filters-mark-as-read = marcar como lida

filters-send-a-copy-to = enviar uma cópia para { $to }

filters-send-on-to = encaminhar para { $to }

filters-label = etiquetar “{ $l }”

filters-header = Cabeçalho { $header }

filters-has-picacho-can-show = “{ $other }” tem { $n ->
        [one] { $n } filtro
       *[other] { $n } filtros
    } que o Picacho consegue mostrar{ $left_out ->
        [0] {""}
       *[other] , e mais { $left_out } que ele não consegue
    }.

filters-edit-them-here = Editar aqui

filters-keep-running = Continuar executando “{ $other }”

filters-another-apps-filters-are-on-picachos = Os filtros de outro app estão ativos. Os filtros do Picacho podem executá-los primeiro, então ambos se aplicam.

filters-another-apps-filters-are-on-this = Os filtros de outro app (“{ $other }”) estão ativos. Este servidor só consegue executar um conjunto, então salvar os do Picacho desativa aqueles.

filters-no-filters-yet-mail-arriving-on = Nenhum filtro ainda. Os e-mails que chegam ao servidor são organizados por eles, mesmo com o Picacho fechado.

filters-then-stop = Depois parar

filters-then-continue = Depois continuar

filters-remove-filter = @Remover filtro

filters-filters = Filtros

filters-delete = Excluir

filters-star = Estrela

filters-mark-read = Marcar como lida

filters-label-2 = Etiquetar

filters-send-on = Encaminhar

filters-refuse = Recusar

filters-move-to-folder = Mover para a pasta

filters-new-filter-when = Novo filtro: quando

filters-make-a-folder-in-the-sidebar = Crie primeiro uma pasta na barra lateral; os filtros movem e-mails para as pastas da própria conta.

filters-add-filter = Adicionar filtro

filters-vacation-reply = Resposta de férias

filters-the-server-answers-mail-to-this = O servidor responde aos e-mails desta conta enquanto você estiver ausente, uma vez por remetente.

filters-the-server-answers-mail-to-this-2 = O servidor responde aos e-mails dos endereços desta conta enquanto você estiver ausente, uma vez por remetente nos dias escolhidos abaixo.

filters-subject = Assunto

filters-message = Mensagem

filters-answer-each-sender-once-every = Responder a cada remetente uma vez a cada

filters-day = Dia

filters-3-days = 3 dias

filters-week = Semana

filters-2-weeks = 2 semanas

filters-only-between = Somente entre

filters-leave-empty-to-answer-from-now = Deixe vazio para responder de agora até você desativar.

filters-picachos-filters-are-on-for-this = Os filtros do Picacho estão ativos para esta conta.

filters-save-to-turn-these-filters-on = Salve para ativar estes filtros.

filters-saving = Salvando…

filters-save-filters = Salvar filtros

filters-act-star = marcar com estrela

filters-act-delete = excluir

filters-act-refuse = recusar

filters-kept-as-they-are = { $n ->
        [one] { $n } filtro feito em outro lugar tem mais do que os filtros do Picacho conseguem expressar; ele é mantido como está.
       *[other] { $n } filtros feitos em outro lugar têm mais do que os filtros do Picacho conseguem expressar; eles são mantidos como estão.
    }

filters-test = { $field } { $negate ->
        [yes] { $matching ->
            [contains] não contém
            [is] não é igual a
            [matches] não corresponde a
           *[pattern] não corresponde ao padrão
        }
       *[no] { $matching ->
            [contains] contém
            [is] é
            [matches] corresponde a
           *[pattern] corresponde ao padrão
        }
    } “{ $text }”

filters-test-larger = { $negate ->
        [yes] não é maior que { $kb } KB
       *[no] é maior que { $kb } KB
    }

filters-test-smaller = { $negate ->
        [yes] não é menor que { $kb } KB
       *[no] é menor que { $kb } KB
    }

filters-test-attachment = { $negate ->
        [yes] não tem anexos
       *[no] tem anexos
    }

filters-rule = { $tests }: { $what }

filters-and = e

filters-or = ou

filters-then = então

filters-add-test = Adicionar teste

filters-add-action = Adicionar ação

filters-all-tests = Todos os testes correspondem

filters-any-test = Qualquer teste corresponde

filters-remove-part = Remover “{ $part }”

filters-one-folder-per-filter = Um filtro pode mover e-mails para uma única pasta

filters-two-folders = mover e-mails para duas pastas

filters-two-redirects = encaminhar e-mails para dois endereços

filters-these-tests-together = estes testes juntos

filters-any-of-these-tests = qualquer um destes testes

filters-write-filters-as = Escrever filtros como

filters-write-filters-as-caption = As regras são criadas aqui. Um script é Sieve escrito à mão, para o que as regras não conseguem expressar: variáveis, notificações, pontuações de spam e as outras extensões do servidor.

filters-mode-rules = Regras

filters-mode-script = Script

filters-script = Script

filters-script-caption = Sieve (RFC 5228). O Picacho verifica a gramática e as extensões que ele exige; o servidor verifica o restante quando é verificado ou salvo.

filters-script-placeholder = require "fileinto";

filters-server-extensions = Extensões Sieve deste servidor: { $list }

filters-server-didnt-list-extensions = Este servidor não informou quais extensões Sieve tem.

filters-script-replaces-other = “{ $other }” está ativo. Salvar este script o desativa, a menos que o script o inclua.

filters-start-from = Começar a partir de “{ $other }”

filters-check-script = Verificar script

filters-checking-script = Verificando…

filters-script-checked = O servidor não encontrou erros no script.

filters-script-checked-with-warnings = O servidor não encontrou erros no script, com avisos: { $warnings }

filters-script-checked-here = O Picacho não encontrou erros no script. Este servidor não consegue verificar scripts por conta própria; salvar mostra o que ele entende dele.

filters-script-saved-with-warnings = O servidor salvou o script, com avisos: { $warnings }

filters-script-cant-be-read-as-rules = O script não pode ser lido como regras. Mudar para regras começa sem nenhuma.

filters-script-parts-would-be-lost = { $n ->
        [one] Uma parte do script não pode ser mostrada como regra e será perdida.
       *[other] { $n } partes do script não podem ser mostradas como regras e serão perdidas.
    }

filters-keep-the-script = Manter o script

filters-switch-anyway = Mudar mesmo assim

filters-not-made-from-what-was-done-offline = Não concluído do que foi feito offline:

filters-dismiss = Dispensar

filters-filters-will-be-saved-on-the-server = Os filtros serão salvos no servidor na próxima conexão

filters-switch-to-jmap = Mudar para JMAP

filters-server-reply = Resposta de ausência definida no servidor

filters-server-reply-on = Ativada.

filters-server-reply-between = Ativada de { $from } até { $until }.

filters-server-reply-until = Ativada até { $until }.

filters-server-reply-subject = Assunto: { $subject }

filters-server-reply-edit-here = Editar aqui

filters-server-reply-turn-off = Desativar

filters-vacation-formatted = Versão formatada

filters-vacation-formatted-caption = Enviada no lugar do texto por apps de e-mail que mostram formatação. Altere só o texto e ela é refeita a partir dele; esvazie-a para enviar só o texto.

filters-vacation-html-placeholder = <p>Estou fora até segunda-feira.</p>

filters-add-to-calendar = Adicionar à agenda

filters-act-calendar = adicionar os convites à agenda

filters-act-calendar-with = adicionar os convites à agenda ({ $options })

filters-act-calendar-updates-only = só eventos que já existem

filters-act-calendar-public-events = também eventos sem convite

filters-act-calendar-delete-cancelled = eventos cancelados removidos

filters-calendar-updates-only = Atualizar só eventos que já existem

filters-calendar-public-events = Também eventos sem convite

filters-calendar-delete-cancelled = Remover eventos cancelados

filters-calendar-caption = Só para remetentes de confiança: o servidor altera sua agenda sem perguntar.

filters-test-address-book = { $negate ->
        [yes] { $field } não está no catálogo de endereços
       *[no] { $field } está no catálogo de endereços
    }

filters-test-list = { $negate ->
        [yes] { $field } não está na lista “{ $list }”
       *[no] { $field } está na lista “{ $list }”
    }

filters-address-book-caption = O catálogo de endereços que o seu servidor de e-mail mantém para esta conta. Ele pode ser diferente dos contatos do Picacho.

filters-notify = Avisar

filters-act-notify = avisar { $to }

filters-act-notify-with = avisar { $to } com “{ $text }”

filters-notify-subject = Assunto (opcional)

filters-notify-caption = O servidor envia a este endereço um e-mail curto para cada mensagem. Sem um assunto próprio, ele leva o da mensagem.

filters-no-failure-notices = Sem avisos de falha

filters-no-failure-notices-caption = Se o e-mail não puder ser entregue a este endereço, ninguém é avisado.

filters-act-without-failure-notices = { $action }, sem avisos de falha

filters-snooze = Adiar

filters-snooze-time = Hora, como 08:00

filters-snooze-caption = O e-mail espera em Snoozed até essa hora em um dos dias escolhidos, ou em qualquer dia se nenhum for escolhido. Se houver também uma pasta, ele volta para ela.

filters-act-snooze = adiar até { $time }

filters-act-snooze-days = adiar até { $time } ({ $days })
