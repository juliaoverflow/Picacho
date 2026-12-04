# Picacho in Brazilian Portuguese: a community translation of locales/en/summarize.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

summarize-summarize = Resumir

summarize-catch-me-up = Atualize-me

summarize-offer = Receba um resumo curto, escrito neste dispositivo.

summarize-working-message = Resumindo esta mensagem…

summarize-working-thread = Resumindo esta conversa…

summarize-stop = Parar

summarize-label-message = Resumo

summarize-label-thread = Resumo da conversa

summarize-written-by = Escrito neste dispositivo por { $service }. Os resumos podem deixar passar ou entender mal algumas coisas e repetir o que um remetente afirma: confira o que importa no próprio e-mail.

summarize-hide = Ocultar

summarize-short-message = Esta mensagem é curta o bastante para ser lida como está.

summarize-short-thread = Esta conversa é curta o bastante para ser lida como está.

summarize-needs-download = Resumos em { $language } precisam de { $model } ({ $size }), baixado uma vez e executado neste dispositivo.

summarize-download = Baixar

summarize-downloading = Baixando { $model }… { $percent }%

summarize-couldnt = Não foi possível resumir: { $error }

summarize-try-again = Tentar novamente

summarize-unavailable = Nada neste dispositivo escreve resumos em { $language }.

summarize-summaries = Resumos

summarize-summarize-mail = Resumir e-mails

summarize-summarize-mail-caption = Resumos curtos de uma mensagem, de uma conversa ou dos e-mails do dia, no seu idioma, escritos neste dispositivo. Os e-mails nunca saem dele.

summarize-who = Quem resume

summarize-checking = Verificando…

summarize-ready = { $service } escreve seus resumos, em { $language }.

summarize-plan-download = Baixe { $model } para resumir e-mails em { $language }.

summarize-order = Tentados nesta ordem: { $services }.

summarize-local-downloaded = Baixado · { $size }

summarize-local-not-downloaded = Não baixado · download de { $size }

summarize-local-downloading = Baixando… { $percent }% de { $size }

summarize-delete = Excluir

summarize-local-first = Usar { $model } primeiro

summarize-local-first-caption = Consulta-o antes do modelo do sistema, onde houver um, depois de baixado.

summarize-arrivals = Resumir novos e-mails ao chegarem

summarize-arrivals-caption = Novas conversas e conversas com uma nova mensagem são resumidas em segundo plano, para que os resumos apareçam assim que você as abrir. Somente com um modelo já neste dispositivo.

summarize-digest = Resumo diário

summarize-digest-where = O Resumo de cada caixa de entrada tem um Resumo diário: um resumo dos e-mails do dia, escrito nos horários que você definir ali e mantido por uma semana. O Resumo de Todas as contas tem um para cada caixa de entrada.

summarize-digest-yesterday = E-mails de ontem

summarize-digest-today = E-mails de hoje até agora

summarize-digest-add = Adicionar horário

summarize-digest-remove = Remover

summarize-digest-no-schedule = Nenhum horário definido: nenhum resumo diário é escrito para esta caixa de entrada.

summarize-digest-schedule = Quando é escrito

summarize-digest-every-inbox = (todas as caixas de entrada)

summarize-digest-not-set-up = Um resumo dos e-mails do dia: o que precisa de você, uma linha por conversa em Principal (VIPs primeiro), compras, contas e viagens, e quantas newsletters e promoções chegaram. E-mails aguardando na Triagem ficam de fora.

summarize-digest-set-up = Configurar

summarize-digest-first = O primeiro resumo diário é escrito no próximo horário definido.

summarize-digest-next = Próximo: { $when }

summarize-digest-next-today = Hoje, { $time }

summarize-digest-next-tomorrow = Amanhã, { $time }

summarize-digest-next-on = { $day }, { $time }

summarize-digest-named-today = Hoje

summarize-digest-named-yesterday = Ontem

summarize-digest-up-to = Até { $time }

summarize-digest-so-far = Até agora

summarize-digest-whole-day = Dia inteiro

summarize-digest-older = Resumo anterior

summarize-digest-newer = Resumo posterior

summarize-digest-customize = Personalizar

summarize-digest-includes = O que inclui

summarize-digest-include-counts = Quantos outros e-mails chegaram

summarize-digest-length = Conversas em Principal

summarize-digest-notify-title = Notificações

summarize-digest-notify = Avisar quando for escrito

summarize-digest-stat-needs-you = { $count ->
    [one] 1 precisa de você
   *[other] { $count } precisam de você
}

summarize-digest-stat-primary = { $count ->
    [one] 1 conversa
   *[other] { $count } conversas
}

summarize-digest-stat-other = { $count ->
    [one] 1 outra mensagem
   *[other] { $count } outras mensagens
}

summarize-digest-open-inbox = Abrir caixa de entrada

summarize-digest-view-more = Ver mais…

summarize-digest-length-brief = Breve

summarize-digest-length-standard = Padrão

summarize-digest-length-full = Completo

summarize-digest-all-inboxes = Todas as caixas de entrada

summarize-digest-removed-inbox = Uma caixa de entrada removida

summarize-digest-day-whole = { $date }

summarize-digest-day-so-far = { $date }, até agora

summarize-digest-needs-you = Precisa de você

summarize-digest-primary = Principal

summarize-digest-transactions = Compras e entregas

summarize-digest-finance = Banco e contas

summarize-digest-travel = Viagens

summarize-digest-other = Também

summarize-digest-more = { $count ->
    [one] E mais 1 conversa.
   *[other] E mais { $count } conversas.
}

summarize-digest-vip = VIP

summarize-digest-needs-line = { $sender } pede: { $what }

summarize-digest-line-mail = { $sender }: { $subject }

summarize-digest-line-parcel = { $sender }: { $status } · { $parcel }

summarize-digest-line-receipt = { $merchant }: recibo de { $amount }

summarize-digest-line-refund = { $merchant }: reembolso de { $amount }

summarize-digest-overview-empty = Nada novo chegou à sua caixa de entrada.

summarize-digest-overview-template = { $conversations ->
    [one] 1 conversa
   *[other] { $conversations } conversas
} em Principal, { $needs ->
    [0] nenhuma aguardando você
    [one] 1 aguardando você
   *[other] { $needs } aguardando você
}, e { $others ->
    [one] 1 outra mensagem.
   *[other] { $others } outras mensagens.
}

summarize-digest-no-inbox = Essa caixa de entrada não existe mais.

summarize-digest-busy = Este resumo diário já está sendo escrito.

summarize-digest-none = Nenhum resumo diário ainda. Um é escrito nos horários acima, ou agora com Escrever um agora.

summarize-digest-none-unscheduled = Nenhum resumo diário ainda. Adicione um horário acima para que um seja escrito todos os dias, ou escreva um agora com Escrever um agora.

summarize-digest-off = Ative Resumos em Ajustes → IA local para que um resumo diário seja escrito todos os dias.

summarize-digest-build-now = Escrever um agora

summarize-digest-rebuild = Escrever novamente

summarize-digest-writing = Escrevendo o resumo diário…

summarize-digest-partial = Algumas linhas são modelos: não houve tempo para escrevê-las todas. Escreva novamente para terminá-las.

summarize-digest-memory-only = Este resumo diário continha e-mails criptografados, então foi mantido somente enquanto o Picacho esteve em execução. Escreva-o novamente para vê-lo.

summarize-digest-encrypted = Contém e-mails criptografados: mantido somente na memória, nunca no disco.

summarize-digest-written-by = Linhas e visão geral escritas neste dispositivo por { $service }. Cada linha abre a conversa dela. Os resumos podem deixar passar ou entender mal algumas coisas e repetir o que um remetente afirma.

summarize-digest-templates = Escrito a partir do que o Picacho já encontrou nos seus e-mails. Cada linha abre a conversa dela.

summarize-digest-couldnt = Não foi possível escrever o resumo diário: { $error }

summarize-deleted-model = { $model } excluído

summarize-delete-sheet-note = Os resumos continuam com o modelo do sistema, onde houver um; caso contrário, pedem para baixar este de novo.
