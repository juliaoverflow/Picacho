# Picacho in Brazilian Portuguese: a community translation of locales/en/organize.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

organize-mark-read = Marcar como lida

organize-star = Estrela

organize-archive = Arquivar

organize-spam = Spam

organize-trash = Lixeira

organize-move-to-folder = Mover para a pasta

organize-label = Etiquetar

organize-text-to-look-for-as-newsletter = Texto a procurar, como newsletter@loja.exemplo

organize-folder-or-label-name = Nome da pasta ou etiqueta

organize-copy-to-folder = Copiar para a pasta

organize-forward = Encaminhar

organize-redirect = Redirecionar

organize-reply-with-template = Responder com modelo

organize-delete-permanently = Excluir permanentemente

organize-play-sound = Reproduzir som

organize-run-command = Executar comando

organize-addresses-to-send-to = Endereços, como ana@exemplo.com, equipe@exemplo.com

organize-command-to-run = Comando, como notify-send "Nova fatura"

organize-command-not-allowed-here = O comando dela não é executado neste computador até você permitir

organize-allow-command = Permitir comando

organize-when-mail-arrives = Quando um e-mail chega

organize-after-sending = Após enviar

organize-no-templates-yet = Escreva primeiro um modelo em Ajustes → Escrita e escolha-o aqui.

organize-forward-caption = Enviado da conta como encaminhamento, com o texto e os anexos dele. E-mails criptografados continuam criptografados, ou não são encaminhados.

organize-redirect-caption = Enviado sem alterações, como se tivesse sido entregue a eles. Onde a conta envia pela API do provedor (Gmail, Outlook, Exchange, Proton, JMAP), ele é encaminhado como anexo.

organize-reply-caption = Cada remetente recebe no máximo uma vez por semana. Listas de e-mails, e-mails automáticos e endereços no-reply nunca recebem.

organize-delete-caption = Excluído permanentemente, não movido para a lixeira. O Gmail só exclui a partir da lixeira, então lá ele vai para a lixeira.

organize-command-caption = Executa sem shell. O código-fonte da mensagem está na entrada dele, e PICACHO_FROM, PICACHO_TO, PICACHO_SUBJECT, PICACHO_MESSAGE_ID, PICACHO_DATE, PICACHO_ACCOUNT e PICACHO_DIRECTION no ambiente. Ele é interrompido após um minuto.

organize-copy-caption = Uma cópia vai para a pasta; a mensagem permanece onde está.

organize-address-or-domain-to-block = Endereço ou @domínio a bloquear

organize-already-in-all-mail = Já está em Todos os e-mails

organize-started-in-drafts = { $n ->
        [one] { $n } rascunho iniciado em Rascunhos
       *[other] { $n } rascunhos iniciados em Rascunhos
    }

organize-moving-to = { $n ->
        [one] Movendo { $n } mensagem para { $name }…
       *[other] Movendo { $n } mensagens para { $name }…
    }

organize-unpin = Desafixar

organize-pin-to-top = Fixar no topo

organize-unmute-conversation = Reativar conversa

organize-mute-conversation = Silenciar conversa

organize-watch-conversation = Acompanhar conversa

organize-stop-watching-conversation = Parar de acompanhar conversa

organize-watched-conversation = Conversa acompanhada

organize-print = Imprimir…

organize-unblock = Desbloquear { $from }

organize-block = Bloquear { $from }

organize-group-by-conversation = Agrupar por conversa

organize-comfortable-rows = Linhas confortáveis

organize-compact-rows = Linhas compactas

organize-reader-beside-list = Leitor ao lado da lista

organize-reader-below-list = Leitor abaixo da lista

organize-conversation-unmuted = Conversa reativada

organize-conversation-muted-new-messages-in-it = Conversa silenciada: novas mensagens nela são marcadas como lidas e não anunciadas

organize-conversation-watched-new-messages-in-it = Acompanhando a conversa: novas mensagens nela são destacadas e sempre anunciadas

organize-stopped-watching-conversation = Parou de acompanhar a conversa

organize-blocked-their-mail-goes-to-trash = { $from } bloqueado: os e-mails dele vão para a lixeira

organize-unblocked = { $from } desbloqueado

organize-type-an-address-or-and-a = Digite um endereço, ou @ e um domínio

organize-saved-its-in-the-sidebar-under = Salvo: está na barra lateral em Buscas salvas

organize-type-the-folder-or-labels-name = Digite o nome da pasta ou etiqueta

organize-a-rule-couldnt-be-applied = Não foi possível aplicar uma regra: { $e }

organize-add-a-rule-or-block-a = Adicione primeiro uma regra ou bloqueie um remetente

organize-no-mail-in-your-inboxes-matches = Nenhum e-mail nas suas caixas de entrada corresponde às regras

organize-rules-applied-to-1-message = Regras aplicadas a 1 mensagem

organize-rules-applied-to-messages = { $count ->
        [one] Regras aplicadas a { $shown } mensagem
       *[other] Regras aplicadas a { $shown } mensagens
    }

organize-rules-couldnt-be-applied-everywhere = Não foi possível aplicar as regras em todos os lugares: { $e }

organize-searching-message-text = Buscando no texto das mensagens…

organize-asking-the-server-about-mail-not = Consultando o servidor sobre e-mails ainda não baixados…

organize-save-search = Salvar busca

organize-search-all-mail-on-this-computer = Buscar em todos os e-mails deste dispositivo

organize-search-in-folder = Buscar em { $folder }

organize-back-to-where-you-were = @Voltar para onde você estava

organize-results-on-this-computer = Resultados neste dispositivo

organize-no-messages-found-in-every-accounts = Nenhuma mensagem encontrada nos e-mails de todas as contas

organize-1-message-from-every-accounts-mail = 1 mensagem, dos e-mails de todas as contas

organize-messages-from-every-accounts-mail = { $count ->
        [one] { $shown } mensagem, dos e-mails de todas as contas
       *[other] { $shown } mensagens, dos e-mails de todas as contas
    }

organize-saved-searches = BUSCAS SALVAS

organize-open = Abrir

organize-remove-saved-search = Remover busca salva

organize-comfortable = Confortável

organize-compact = Compacta

organize-beside-the-list = Ao lado da lista

organize-below-the-list = Abaixo da lista

organize-layout = Layout

organize-rows = Linhas

organize-reader = Leitor

organize-group-by-conversation-2 = Agrupar por conversa

organize-saved-searches-2 = Buscas salvas

organize-search-then-choose-save-search-beside = Busque e depois escolha Salvar busca ao lado do campo de busca.

organize-blocked-senders = Remetentes bloqueados

organize-unblock-2 = Desbloquear

organize-block-2 = Bloquear

organize-rules = Regras

organize-remove-rule = @Remover regra

organize-when = Quando

organize-applying = Aplicando…

organize-apply-rules-now = Aplicar regras agora

organize-add-rule = Adicionar regra

organize-dont-notify = Não avisar

organize-header-name = Cabeçalho, como X-Mailer

organize-then-stop = As regras seguintes não se aplicam ao que ela corresponde

organize-being-changed-below = Sendo alterada abaixo

organize-move-up = @Mover para cima

organize-edit-rule = Editar

organize-remove-part = Remover “{ $part }”

organize-attachment-condition = E-mails com anexos (ative “Não corresponde” para e-mails sem)

organize-new-rule = Nova regra

organize-change-rule = Alterar regra

organize-all-conditions = Todas as condições

organize-any-condition = Qualquer condição

organize-doesnt-match = Não corresponde

organize-add-condition = Adicionar condição

organize-then = então

organize-add-action = Adicionar ação

organize-stop-other-rules = Parar após esta regra

organize-stop-other-rules-caption = As regras seguintes não se aplicam aos e-mails que esta corresponde

organize-cancel = Cancelar

organize-save-rule = Salvar regra

organize-favorites = FAVORITAS

organize-favorites-label = Pastas favoritas

organize-add-to-favorites = Adicionar às favoritas

organize-remove-from-favorites = Remover das favoritas

organize-too-many-favorites = Você pode manter até { $n } pastas favoritas.

organize-sidebar-move-up = Mover para cima

organize-sidebar-move-down = Mover para baixo

organize-new-virtual-folder = Nova pasta virtual…

organize-new-virtual-folder-with-this = Nova pasta virtual com esta pasta…

organize-new-virtual-folder-title = Nova pasta virtual

organize-edit-virtual-folder = Editar pasta virtual

organize-edit-saved-search = Editar…

organize-virtual-folder-name = Nome (opcional)

organize-virtual-folder-name-label = Nome

organize-virtual-folder-query = Deixe vazio para tudo nas pastas

organize-virtual-folder-query-label = Busca

organize-virtual-folder-query-caption = O que listar das pastas escolhidas, como digitado no campo de busca: is:unread, from:ana, has:attachment…

organize-virtual-folder-folders = Pastas

organize-virtual-folder-folders-caption = Escolha as pastas em que procurar. Elas podem ser de contas diferentes.

organize-virtual-folder-folders-chosen = { $n ->
        [one] 1 pasta escolhida
       *[other] { $n } pastas escolhidas
    }

organize-virtual-folder-save = Salvar pasta virtual

organize-virtual-folder-choose-folders = Escolha pelo menos uma pasta em que a pasta virtual deve procurar.

organize-virtual-folder-too-many-folders = Uma pasta virtual pode procurar em até { $n } pastas.

organize-virtual-folder-folders-gone = As pastas em que esta pasta virtual procurava não existem mais.

organize-too-many-saved-searches = Há buscas salvas demais. Remova uma para salvar outra.

organize-virtual-folder-and-more = { $names } e mais { $n }

organize-virtual-folder-tip = { $query }, em { $folders }

organize-virtual-folder-tip-all = Tudo em { $folders }

organize-virtual-folder-in = Em { $folders }

organize-virtual-folder-everything = Tudo

organize-saved-search-everywhere = Nos e-mails de todas as contas

organize-saved-search-found-nothing = Nenhuma mensagem encontrada

organize-saved-search-found = { $count ->
        [one] { $shown } mensagem
       *[other] { $shown } mensagens
    }

organize-favorites-2 = Pastas favoritas

organize-favorites-empty = Escolha Adicionar às favoritas no menu de uma pasta para mantê-la no topo da barra lateral.

organize-favorite-not-here = Não exibida: a conta ou a pasta dela não está aqui, ou não está neste espaço de trabalho

organize-favorite-move-down = @Mover para baixo

organize-includes-mail-similar-in-meaning = Inclui também e-mails de significado parecido

organize-run-extension = Enviar à extensão

organize-no-extensions-yet = Nenhuma extensão está instalada neste computador ainda: veja Extensões abaixo.

organize-extension-caption = A extensão recebe o remetente, os destinatários, o assunto e a data da mensagem, e o que o extension.json dela permite ler. A resposta dela só pode marcar, destacar com estrela, etiquetar ou acrescentar uma nota, conforme o extension.json permitir.

organize-extension-not-installed-here = A extensão dela não está instalada neste computador

organize-extension-not-allowed-here = A extensão dela não roda neste computador até você permitir
organize-run-plugin = Enviar a um plugin
organize-no-plugin-rules = Nenhum plugin permitido oferece algo para regras ainda: veja Configurações → Plugins.
organize-plugin-caption = O plugin recebe o remetente, os destinatários, o assunto e a data da mensagem, e o que Configurações → Plugins o deixa ler. A resposta dele só pode marcar, pôr estrela, adicionar marcadores ou uma nota, como você permitiu.
organize-plugin-not-installed-here = O plugin dela não está instalado neste dispositivo
organize-plugin-not-allowed-here = O plugin dela não está permitido neste dispositivo: veja Configurações → Plugins

organize-extensions-title = Extensões

organize-extensions-none = Nenhuma extensão ainda. Uma extensão é uma pasta em { $path } com um extension.json que indica seu programa e o que ela pode ler e fazer: um app de notas, um rastreador de problemas ou um CRM pode então receber mensagens de regras e do menu de uma mensagem, como JSON tipado.

organize-extensions-intro = As extensões são pastas em { $path }. Cada uma só roda depois de permitida aqui, e pergunta de novo se o extension.json dela mudar o que ela executa ou pode fazer.

organize-extensions-confined = Neste computador, uma extensão escreve apenas na própria pasta e nas que o extension.json dela indica, e só usa a rede se o extension.json disser "network": true.

organize-extensions-confined-files = Neste computador, uma extensão escreve apenas na própria pasta e nas que o extension.json dela indica; este sistema não consegue impedir que ela use a rede.

organize-extensions-not-confined = Este sistema não consegue manter uma extensão em suas próprias pastas nem longe da rede: ela roda com os seus direitos, como qualquer programa que você instala.

organize-extensions-uses-network = Usa a rede.

organize-extensions-writes-to = Escreve em { $places }.

organize-extensions-show-folder = Mostrar pasta

organize-extensions-not-allowed = Não permitida neste computador: regras e menus não a executam.

organize-extensions-reads-envelope = remetente, destinatários, assunto e data

organize-extensions-reads-text = o texto da mensagem

organize-extensions-reads-source = a mensagem inteira

organize-extensions-writes-mark = marcar como lida ou não lida

organize-extensions-writes-star = marcar com estrela

organize-extensions-writes-label = adicionar etiquetas

organize-extensions-writes-note = acrescentar à nota

organize-extensions-permissions = Recebe { $reads }. Pode { $writes }.

organize-extensions-permissions-read-only = Recebe { $reads }. Não altera nada.

organize-extensions-send-to = Enviar a { $name }

organize-extensions-sending = Enviando a { $name }…

organize-extensions-answered = { $name }: { $log }

organize-extensions-sent = { $count ->
    [one] Enviada a { $name }.
   *[other] { $count } mensagens enviadas a { $name }.
}

organize-extensions-refused = { $count ->
    [one] Ela pediu uma coisa que não é permitida, e isso foi deixado de fora.
   *[other] Ela pediu { $count } coisas que não são permitidas, e isso foi deixado de fora.
}

# A conversation's row in the message list, shown as a tree of its replies
organize-open-conversation = Abrir conversa

organize-close-conversation = Fechar conversa
