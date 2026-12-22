# Picacho in Brazilian Portuguese: a community translation of locales/en/reader.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

reader-names-and-more = { $count ->
        [one] { $names } e mais { $shown }
       *[other] { $names } e mais { $shown }
    }

reader-message = Mensagem

reader-messages-selected = { $count ->
        [one] { $shown } mensagem selecionada
       *[other] { $shown } mensagens selecionadas
    }

reader-unread-from = { $count ->
       *[other] { $shown } não lidas · de { $who }
    }

reader-from = De { $who }

reader-mark-as-read = Marcar como lida

reader-mark-as-unread = Marcar como não lida

reader-unstar = Remover estrela

reader-star = Estrela

reader-archive = Arquivar

reader-move-to-inbox = Mover para a caixa de entrada

reader-move-to-spam = Mover para spam

reader-move-to-trash = Mover para a lixeira

reader-move-to-folder = Mover para a pasta…

reader-copy-to-folder = Copiar para a pasta…

reader-clear-selection = Limpar seleção

reader-no-message-selected = Nenhuma mensagem selecionada

reader-message-actions = Ações da mensagem

reader-back-to-messages = @Voltar às mensagens

reader-reply = Responder

reader-reply-all = @Responder a todos

reader-reply-all-2 = Responder a todos

reader-reply-list = @Responder à lista

reader-reply-list-2 = Responder à lista

reader-mailing-list = Lista de e-mails

reader-list-help = Ajuda

reader-list-subscribe = Assinar

reader-list-unsubscribe = Cancelar assinatura

reader-list-post = Publicar

reader-list-owner = Responsável

reader-list-archive = Arquivo

reader-list-on-the-web = { $kind } (web)

reader-list-by-email = { $kind } (e-mail)
reader-view-in-archive = Ver no arquivo

reader-forward = Encaminhar

reader-open-in-new-window = @Abrir em nova janela

reader-archive-message = @Arquivar mensagem

reader-snooze-until = @Adiar até…

reader-remind-me-if-no-reply = @Lembrar-me se não houver resposta…

reader-mark-read-unread = @Marcar como lida / não lida

reader-move-to-trash-2 = @Mover para a lixeira

reader-delete-permanently = @Excluir permanentemente…

reader-preview = Pré-visualizar

reader-save = Salvar

reader-failed = Falhou

reader-delayed = Atrasada

reader-delivered = Entregue

reader-relayed = Retransmitida

reader-expanded = Expandida

reader-transferred = Repassada

reader-opaque = Desconhecido

reader-unknown = Desconhecido

reader-delivery-report = Relatório de entrega

reader-this-message-is-encrypted = Esta mensagem está criptografada

reader-enter-your-pinal-password-to-read = Informe sua senha da Pinal para ler e-mails criptografados neste dispositivo. Após uma redefinição de senha, use sua senha anterior ou sua chave de recuperação.

reader-password-or-recovery-key = Senha ou chave de recuperação

reader-unlocking = Desbloqueando…

reader-unlock = Desbloquear

reader-loading-message = Carregando mensagem…

reader-hide-details = Ocultar detalhes

reader-show-details = Mostrar detalhes

reader-message-details = Detalhes da mensagem

reader-checking-the-sender = Verificando o remetente…

reader-check-sender = Verificar remetente

reader-looks-up-spf-dkim-and-dmarc = Consulta SPF, DKIM, DMARC e o logotipo da marca; o DNS do remetente pode ver quando.

reader-couldnt-check-the-sender-no-dns = Não foi possível verificar o remetente (sem resposta do DNS)

reader-show-raw = Mostrar bruto

reader-light-email = E-mail claro

reader-dark-email = E-mail escuro

reader-formatted = Formatado

reader-show-the-senders-formatting = Mostrar a formatação do remetente

reader-plain-text = Texto simples

reader-show-the-plain-text-version = Mostrar a versão em texto simples

reader-remote-images-and-styles-load-from = Imagens e estilos remotos são carregados dos servidores do remetente

reader-remote-images-are-blocked-so-senders = Imagens remotas são bloqueadas para que os remetentes não saibam que você abriu isto

reader-remote-images = Imagens remotas

reader-trackers-blocked = { $count ->
        [one] { $shown } imagem de rastreamento oculta bloqueada, que avisa o remetente quando você abre isto
       *[other] { $shown } imagens de rastreamento ocultas bloqueadas, que avisam o remetente quando você abre isto
    }

reader-trackers-blocked-from = { $count ->
        [one] { $shown } rastreador bloqueado, que avisa o remetente quando você abre isto: { $providers }
       *[other] { $shown } rastreadores bloqueados, que avisam o remetente quando você abre isto: { $providers }
    }

reader-trackers-separator = { ", " }

reader-trackers-sites-you-blocked = sites que você bloqueou

reader-trackers-your-address = imagens com seu endereço de e-mail

reader-view-headers = Ver cabeçalhos

reader-view-html = Ver HTML

reader-view-raw = Ver bruto

reader-couldnt-verify-the-signing-key-may = Não foi possível verificar (a chave de assinatura pode ter mudado desde então)

reader-with-domain = { $to_uppercase } com o domínio { $d }

reader-not-checked-use-check-sender-in = Não verificado (use Verificar remetente nos detalhes da mensagem)

reader-not-recorded = Não registrado

reader-message-id = ID da mensagem

reader-created-at = Criada em

reader-from-2 = De

reader-sent-by = Enviada por

reader-to = Para

reader-subject = Assunto

reader-domain-asks-to-failures = { $verdict } (o domínio pede para { $p } as falhas)

reader-note = Observação

reader-only-the-start-of-the-message = Somente o início da mensagem é assinado; o texto depois dele pode ter sido adicionado.

reader-security = Segurança

reader-copy-to-clipboard = Copiar para a área de transferência

reader-download-raw = Baixar bruto

reader-this-message-has-no-html-part = Esta mensagem não tem parte HTML; é texto simples.

reader-suggested-replies = Respostas sugeridas

reader-suggested-by-local-ai-right-click = Sugerida pela IA local. Clique com o botão direito para parar de sugeri-la.

reader-couldnt-verify-key-may-have-changed = { $name } não pôde ser verificado (a chave pode ter mudado)

reader-conversation-messages = CONVERSA · { $count } MENSAGENS

reader-to-2 = para { $to }

reader-more-messages = mais { $hidden } mensagens

reader-to-undisclosed-recipients = para destinatários não divulgados

reader-to-cc = para { $to } · cc { $cc }

reader-cc-only = para destinatários não divulgados · cc { $cc }

reader-this-message-has-no-text-body = Esta mensagem não tem corpo de texto.

reader-hide-quoted-text = Ocultar texto citado

reader-show-quoted-text = Mostrar texto citado

reader-show-mail-labeled = Mostrar e-mails com a etiqueta “{ $shown }”

reader-me = eu

reader-server-check = servidor:
reader-the-server-verified-the-signature = O servidor de e-mail verificou a assinatura S/MIME.
reader-the-server-found-the-signature-isnt-valid = O servidor de e-mail constatou que a assinatura S/MIME não é válida.
reader-signed-the-server-hasnt-checked-it = Assinada com S/MIME; o servidor de e-mail ainda não a verificou.
reader-the-server-couldnt-check-the-signature = O servidor de e-mail não conseguiu verificar a assinatura.

reader-tls-report = Relatório TLS
reader-tls-report-from = Relatório TLS de { $organization }, de { $start } a { $end }
reader-tls-report-no-policy = sem política
reader-tls-report-sessions = { $successes } entregues por TLS, { $failures } com falha

reader-converted-by = { $known ->
        [both] { $by } converteu uma parte em { $date }, de { $was } para { $now }.
        [date] { $by } converteu uma parte em { $date }, de { $was }.
        [now] { $by } converteu uma parte de { $was } para { $now }.
       *[neither] { $by } converteu uma parte de { $was }.
    }

reader-converted-a-server = Um servidor

reader-converted-another-form = outra forma

reader-remote-content-for-this-sender = Conteúdo remoto deste remetente

reader-thread-show-as-tree = Árvore

reader-thread-show-by-date = Por data

# The open message, where a conversation's tree lists it
reader-thread-reading = Lendo agora

# A hunk of a patch in a message, quoted alone in a reply to comment under it
reader-quote-hunk = Citar na resposta

reader-copy-hunk = Copiar trecho

reader-hunk-copied = Trecho copiado

reader-hunk-too-large-to-copy = O trecho é grande demais para a área de transferência do Android

reader-patch-more-lines = { $count ->
        [one] mais { $count } linha do patch
       *[other] mais { $count } linhas do patch
    }

# Bidirectional control characters ("Trojan Source") in a patch
reader-patch-reordering = Este patch tem { $count ->
        [one] um caractere
       *[other] { $count } caracteres
    } que reordenam o texto, o que pode esconder o que uma alteração faz. Eles são mostrados como seus códigos.

reader-dmarc-report = Relatório DMARC
reader-dmarc-report-from = Relatório DMARC de { $organization } sobre { $domain }, de { $start } a { $end }
reader-dmarc-report-totals = { $messages } mensagens: { $passed } passaram no DMARC, { $failed } falharam ({ $quarantined } em quarentena, { $rejected } rejeitadas)
reader-dmarc-report-policy = Política do domínio para e-mails que falham: { $policy }, para { $percent }% deles
reader-dmarc-report-policy-all = Política do domínio para e-mails que falham: { $policy }
reader-dmarc-report-policy-testing = Política do domínio para e-mails que falham: { $policy }, em modo de teste
reader-dmarc-report-nonexistent = Subdomínios que não existem: { $policy }
reader-report-domain = Domínio
reader-report-policy = Política
reader-report-successful = Bem-sucedidas
reader-report-failed = Com falha
reader-report-failures = Falhas
reader-report-failure = Falha
reader-report-receiving-server = Servidor receptor
reader-report-sending-server = Servidor remetente
reader-report-sessions = Sessões
reader-report-messages = Mensagens
reader-report-applied = Aplicado
reader-report-from-domain = Domínio do remetente
reader-report-pass = passou
reader-report-fail = falhou
reader-report-neutral = neutro
reader-report-delivered = entregue
reader-report-quarantined = em quarentena
reader-report-rejected = rejeitado
reader-report-more = Mais { $n } não exibidos

reader-feedback-report = Relatório de feedback

reader-feedback-report-kind = { $kind ->
        [abuse] Denúncia de spam
        [fraud] Denúncia de fraude
        [virus] Aviso de vírus
        [not-spam] Aviso de não spam
        [auth-failure] Relatório de falha de autenticação
        *[other] Relatório de feedback
    }

reader-feedback-report-says = { $kind ->
        [abuse] Um destinatário marcou uma mensagem como spam.
        [fraud] Um destinatário denunciou uma mensagem como fraude ou phishing.
        [virus] Uma mensagem foi denunciada por conter vírus.
        [not-spam] Um destinatário marcou uma mensagem como não spam.
        [auth-failure] Uma mensagem falhou numa verificação do remetente (DKIM, SPF ou DMARC).
        *[other] Um provedor de e-mail enviou um feedback sobre uma mensagem.
    }

reader-feedback-detail = Dado

reader-feedback-value = Valor

reader-feedback-from = De

reader-feedback-to = Para

reader-feedback-subject = Assunto

reader-feedback-sent = Enviada

reader-feedback-message-id = ID da mensagem

reader-feedback-envelope-from = Remetente do envelope

reader-feedback-envelope-to = Destinatário do envelope

reader-feedback-arrived = Recebida

reader-feedback-failed-check = Verificação com falha
reader-feedback-check = { $check ->
        [adsp] o domínio diz que assina todos os seus e-mails (ADSP)
        [bodyhash] DKIM: o texto mudou depois de assinado
        [revoked] DKIM: a chave foi revogada
        [signature] DKIM: a assinatura não é válida
        [spf] SPF
        [dmarc] DMARC
        *[other] outra
    }
reader-feedback-unaligned = Não alinhado
reader-feedback-dkim-signature = Assinatura DKIM
reader-feedback-requested = Relatório solicitado
reader-feedback-requested-by-signature = pela assinatura DKIM (r=y)
reader-feedback-spf-record = Registro SPF
reader-feedback-delivery = Entrega

reader-feedback-link = Link

reader-feedback-auth-results = Resultados de autenticação

reader-feedback-incidents = Vezes denunciada

reader-feedback-reported-by = Denunciada por

reader-feedback-reported-with = Denunciada com

reader-keep-on-server = Guardar no servidor

reader-tuta-sender-verified = O Tuta verificou a chave do remetente.

reader-tuta-sender-verified-by-you = O Tuta verificou a chave do remetente, que você verificou.

reader-tuta-sender-failed = O Tuta não conseguiu verificar a chave do remetente.

reader-tuta-sender-downgraded = Criptografia mais antiga: o remetente não foi verificado.

reader-smime-when-it-arrived = Ao chegar: { $status }.

reader-smime-state-verified = verificada

reader-smime-state-not-valid = inválida

reader-smime-state-not-checked = não verificada

reader-smime-checked-at = Verificada { $date }.

proton-extras-deletes-itself = Esta mensagem se exclui para todos em { $when }.

proton-extras-keep = Manter

proton-extras-kept = Ela não será excluída sozinha.

proton-extras-scheduled = O Proton envia esta mensagem no horário agendado.

proton-extras-tuta-scheduled = O Tuta envia esta mensagem no horário agendado.

proton-extras-take-back = Recolher

proton-extras-taken-back = Devolvida para Rascunhos.

proton-extras-eo-banner = Esta mensagem leva a uma mensagem protegida por senha.

proton-extras-eo-password = Senha

proton-extras-eo-open = Abrir

proton-extras-eo-reply = Responder

proton-extras-eo-send-reply = Enviar resposta

proton-extras-eo-attach = Anexar arquivos…

proton-extras-eo-remove-file = Remover { $name }

proton-extras-eo-replied = Resposta enviada pelo Proton.

proton-extras-eo-replied-tuta = Resposta enviada pelo Tuta.

proton-extras-eo-password-first = Digite primeiro a senha da mensagem.

tuta-report-spam = Denunciar spam

tuta-report-phishing = Denunciar phishing

tuta-reported-spam = Denunciado ao Tuta como spam.

tuta-reported-phishing = Denunciado ao Tuta como phishing.

tuta-report-asked-title = { $count ->
        [one] Denunciar esta mensagem ao Tuta como spam?
       *[other] Denunciar { $count } mensagens ao Tuta como spam?
    }

tuta-report-asked-body = O Tuta poderá ler essas mensagens, e nenhuma outra, para melhorar o filtro de spam.

tuta-report-asked-report = Denunciar

reader-expired-on = Expirou em { $date }

reader-expired = Expirado

reader-reactions = Reações
reader-reacted = Reagiu com { $emoji }
reader-reaction-chip = { $count ->
        [one] { $emoji }, 1 reação
       *[other] { $emoji }, { $count } reações
    }
reader-reaction-you = Você
reader-reaction-add = Adicionar reação
reader-reaction-more = Mais emojis
reader-reaction-fewer = Menos emojis
reader-reaction-failed = Reação não enviada: { $error }
