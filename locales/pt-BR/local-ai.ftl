# Picacho in Brazilian Portuguese: a community translation of locales/en/local-ai.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

local-ai-hide-code = Ocultar código

local-ai-show-code = Mostrar código

local-ai-copy-code = Copiar código

local-ai-this-messages-sign-in-code-is = O código de login desta mensagem está visível.

local-ai-this-messages-sign-in-code-is-2 = O código de login desta mensagem está oculto.

local-ai-code-copied = Código copiado

local-ai-code-copied-cleared-after = { $minutes ->
        [one] Código copiado. Ele é removido da área de transferência em { $minutes } minuto.
       *[other] Código copiado. Ele é removido da área de transferência em { $minutes } minutos.
    }

local-ai-code-not-copied = Isto não parece um código de login, então não foi copiado. Mostre o código para copiá-lo você mesmo.

local-ai-the-code-model-isnt-ready = O modelo de códigos de login ainda não está pronto, então o código não pode ser identificado. Mostre o código para copiá-lo você mesmo.

local-ai-picacho-forgot-which-replies-you-chose = O Picacho esqueceu quais respostas você escolheu e recusou

local-ai-deleted-the = { $to_lowercase } excluído(a)

local-ai-try-again = Tentar novamente

local-ai-local-ai = IA local

local-ai-turning-this-off-deletes-every-model = Desativar isto exclui todos os modelos que ele baixou.

local-ai-features = Recursos

local-ai-hide-sign-in-codes = Ocultar códigos de login

local-ai-find-two-factor-verification-and-sign = Mostra códigos de login como { $b }{ $b }{ $b }{ $b }{ $b }{ $b } em assuntos e notificações. Download de { $size }.

local-ai-understand-typed-dates = Entender datas digitadas

local-ai-type-when-to-snooze-a-message = Adie ou envie mais tarde com palavras como “amanhã às 6”. Download de { $size }.

local-ai-find-tracking-numbers = Encontrar códigos de rastreamento

local-ai-confirm-the-tracking-numbers-found-in = Identifica códigos de rastreamento com mais confiabilidade. Download de { $size }.

local-ai-suggest-replies = Sugerir respostas

local-ai-offer-a-few-short-replies-under = Oferece respostas curtas abaixo dos e-mails recebidos. Download de { $size }.

local-ai-picacho-remembers-which-suggested-replies-you = O Picacho lembra as respostas sugeridas que você escolhe.

local-ai-picacho-remembers-which-suggested-replies-you-2 = O Picacho lembra as respostas sugeridas que você escolhe e { $hidden } que você recusou.

local-ai-forget = Esquecer

local-ai-models = Modelos

local-ai-on-this-computer = { $size } neste dispositivo.

local-ai-installing = Instalando…

local-ai-downloading-of = Baixando… { $percent }% de { $size }

local-ai-installed = Instalado · { $size }

local-ai-not-installed-download = Não instalado · download de { $size }

local-ai-used-by = { $detail } · Usado por { $features }

local-ai-delete-model = @Excluir modelo

local-ai-delete-the = Excluir { $model } ({ $size })?

local-ai-deleting-it-turns-off-these-features = { $count ->
        [one] Excluí-lo desativa este recurso:
       *[other] Excluí-lo desativa estes recursos:
    }

local-ai-turning-the-feature-on-again-downloads = Ativar o recurso novamente baixa o modelo de novo.

local-ai-cancel = Cancelar

local-ai-delete = Excluir

local-ai-delete-model-2 = Excluir modelo

local-ai-mb = { $mb } MB

local-ai-sort-the-inbox = Separar a caixa de entrada

local-ai-sort-the-inbox-caption = Um modelo de { $size } lê o remetente, o assunto e a prévia de cada mensagem para escolher a categoria dela na caixa de entrada onde as regras não têm certeza, e aprende com os e-mails que você move

local-ai-picacho-learned-from-messages-you-moved = { $count ->
        [one] O Picacho aprendeu com { $count } mensagem que você moveu para outra categoria.
       *[other] O Picacho aprendeu com { $count } mensagens que você moveu para outra categoria.
    }

local-ai-picacho-forgot-how-you-sorted = O Picacho esqueceu o que aprendeu com os e-mails que você moveu.

local-ai-translation = Tradução

local-ai-ocr-text-in-pictures = Texto em imagens

local-ai-ocr-read-text-in-pictures = Ler texto em imagens e digitalizações

local-ai-ocr-read-text-in-pictures-caption = Anexos que são imagens e PDFs que são digitalizações são lidos pelo Tesseract neste computador para que a busca encontre as palavras deles. Nada é baixado e nada sai do computador; os e-mails que já estão aqui são lidos em segundo plano.

local-ai-ocr-looking = Procurando o Tesseract…

local-ai-ocr-found = Tesseract { $version }, lendo { $languages }.

local-ai-ocr-not-found = O Tesseract não está instalado. Instale-o com seu gerenciador de pacotes (tesseract-ocr), o Homebrew (brew install tesseract) ou o instalador dele para Windows, depois reinicie o Picacho, ou informe o programa em { $variable }.

local-ai-semantic-search = Buscar por significado

local-ai-semantic-search-caption = Um modelo de { $size } encontra e-mails sobre o que você busca, e não só e-mails com as mesmas palavras: “confirmação de voo do outono passado” encontra a reserva da companhia aérea de outubro. O assunto e o texto de cada mensagem são lidos uma vez, em segundo plano.

local-ai-semantic-ready = { $count ->
        [one] { $shown } mensagem pode ser encontrada por significado.
       *[other] Todas as { $shown } mensagens podem ser encontradas por significado.
    }

local-ai-semantic-indexing = { $count ->
        [one] Lendo mensagens para a busca por significado: { $done } de { $shown }…
       *[other] Lendo mensagens para a busca por significado: { $done } de { $shown }…
    }

local-ai-writing-help = Ajuda para escrever

local-ai-writing-help-me-write = Ajudar a escrever

local-ai-writing-help-me-write-caption = No editor, sugere respostas, desenvolve anotações em uma mensagem completa, muda o tom de um rascunho e o revisa. Roda neste dispositivo: nada do que você escreve é enviado nem guardado em lugar nenhum. Nada roda até você pedir.

local-ai-writing-who = Quem ajuda

local-ai-writing-checking = Verificando o que este dispositivo tem…

local-ai-writing-ready = { $service } ajuda a escrever em { $language }.

local-ai-writing-plan-download = Baixe { $model } abaixo para receber ajuda para escrever em { $language }.

local-ai-writing-unavailable = Nada neste dispositivo ajuda a escrever em { $language }.

local-ai-writing-replies-on-open = Sugerir respostas ao iniciar uma

local-ai-writing-replies-on-open-caption = Quando você responde a uma mensagem e ainda não escreveu nada, sugere algumas respostas curtas. Cada sugestão executa o modelo neste dispositivo.
