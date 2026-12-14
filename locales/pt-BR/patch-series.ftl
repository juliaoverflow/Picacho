# Picacho in Brazilian Portuguese: a community translation of locales/en/patch-series.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

patch-series-title = Enviar patches

patch-series-palette = Enviar patches…

patch-series-palette-keywords = git send-email format-patch patch série carta de apresentação

patch-series-explained = Cada patch vai em uma mensagem própria, numerada e na conversa da primeira, como o git send-email envia.

patch-series-choose-files = Escolher arquivos de patch…

patch-series-choose-repository = Escolher repositório…

patch-series-choose-repository-first = Escolha um repositório primeiro.

patch-series-range = Commits

patch-series-range-placeholder = origin/main.. ou -3

patch-series-load = Carregar

patch-series-reading = Lendo patches…

patch-series-from = De { $address }

patch-series-to = Para

patch-series-to-placeholder = Endereços, separados por vírgulas

patch-series-cc = Cc

patch-series-cc-placeholder = Endereços, separados por vírgulas

patch-series-answer = Em resposta a “{ $subject }”

patch-series-answer-caption = Coloca a série na conversa desta mensagem, como a carta de apresentação da versão anterior.

patch-series-prefix = Prefixo

patch-series-version = Versão

patch-series-cover = Carta de apresentação

patch-series-cover-caption = Enviada primeiro, apresenta a série.

patch-series-cover-subject = Assunto da carta de apresentação

patch-series-cover-placeholder = O que a série faz e por quê

patch-series-count =
    { $count ->
        [one] { $count } patch
       *[other] { $count } patches
    }

patch-series-send =
    { $count ->
        [one] Enviar
       *[other] Enviar { $count } mensagens
    }

patch-series-sending = Enviando…

patch-series-sent =
    { $count ->
        [one] Patch enviado.
       *[other] { $count } mensagens enviadas.
    }

patch-series-stopped =
    { $sent ->
        [0] Nada foi enviado: { $error }
       *[other] Parou depois de { $sent } de { $count }: { $error }
    }

patch-series-no-account = Adicione uma conta para enviar patches.

patch-series-nothing-to-send = Escolha primeiro os patches a enviar.

patch-series-add-recipient = Adicione pelo menos um endereço em Para.

patch-series-version-invalid = A versão deve ser um número a partir de 1.

patch-series-cover-needs-subject = Dê um assunto à carta de apresentação.

patch-series-not-a-patch = Estes não são patches do git format-patch.

patch-series-file-not-a-patch = { $name } não é um patch do git format-patch.

patch-series-not-utf8 = Os patches não são texto UTF-8.

patch-series-file-not-utf8 = { $name } não é texto UTF-8.

patch-series-cant-read = Não é possível ler { $name }.

patch-series-too-large = Os patches são grandes demais para enviar.

patch-series-too-many = Uma série pode ter no máximo { $most } patches.

patch-series-range-invalid = Digite os commits como o Git aceita, como origin/main.. ou -3.

patch-series-range-empty = Não há commits nesse intervalo.

patch-series-not-a-repository = Não é possível abrir essa pasta.

patch-series-no-git = O Git não está instalado, ou o Picacho não o encontra.

patch-series-git-failed = Não foi possível executar o Git.

patch-series-git-too-long = O Git demorou demais e foi interrompido.

patch-series-git-said = O Git não conseguiu escrever os patches: { $error }

patch-series-sending-soon =
    { $count ->
        [one] Enviando o patch…
       *[other] Enviando { $count } mensagens…
    }

patch-series-canceled = Patches não enviados.

patch-series-send-rest =
    { $count ->
        [one] Enviar o último
       *[other] Enviar os outros { $count }
    }

patch-series-partly-sent = { $sent } de { $count } foram enviadas. Enviar continua com o restante como foi preparado, na mesma conversa.

patch-series-sign = Assinar cada patch

patch-series-sign-caption = Assinado com sua chave OpenPGP ou certificado S/MIME, em um anexo que o git am ignora.
