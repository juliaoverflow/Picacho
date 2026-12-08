# Picacho in Brazilian Portuguese: a community translation of locales/en/redirect.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

redirect-title = Redirecionar mensagem

redirect-menu = Redirecionar…

redirect-send = Redirecionar

redirect-to-placeholder = Para: endereços, separados por vírgulas

redirect-explained = A mensagem segue como está: de { $sender }, com assunto, texto e anexos inalterados. Os novos destinatários podem ver que você a redirecionou, e as respostas vão para { $sender }.

redirect-service-cant = { $service } não consegue redirecionar mensagens como estão, então esta é enviada como anexo de uma nova mensagem sua.

redirect-stays-encrypted = Esta mensagem está criptografada para você: redirecionada como está, os novos destinatários não conseguirão lê-la.

redirect-account-gone = A conta desta mensagem não está mais no Picacho.

redirect-redirecting = { $count ->
        [1] Redirecionando para { $to }
       *[other] Redirecionando para { $count } endereços: { $to }
    }

redirect-sent = { $count ->
        [1] Redirecionada para { $to }
       *[other] Redirecionada para { $count } endereços: { $to }
    }

redirect-sent-as-attachment = { $count ->
        [1] Enviada para { $to } como anexo
       *[other] Enviada para { $count } endereços como anexo: { $to }
    }

redirect-canceled = Redirecionamento cancelado

redirect-failed = Não foi possível redirecionar: { $error }

redirect-sent-encrypted = { $count ->
        [1] Enviado para { $to } anexado a uma mensagem criptografada, como uma regra por destinatário exige
       *[other] Enviado para { $count } endereços anexado a uma mensagem criptografada, como uma regra por destinatário exige: { $to }
    }
