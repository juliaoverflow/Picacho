# Picacho in Brazilian Portuguese: a community translation of locales/en/translate.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-translate-not-agreed = O Picacho não enviará e-mails para { $service } até que você permita.

manage-translate-unavailable = Nada neste dispositivo traduz entre esses idiomas.

manage-translate-incomplete = { $service } não traduziu a mensagem inteira.

manage-translate-couldnt-reach = Não foi possível acessar { $service }.

manage-translate-key-refused = { $service } recusou sua chave de API.

manage-translate-key-needed = { $service } pede uma chave de API: defina { $variable } em Ajustes → Desenvolvedor.

manage-translate-quota = A chave de API de { $service } esgotou a cota por enquanto.

manage-translate-busy = { $service } está recebendo solicitações demais agora. Tente novamente mais tarde.

manage-translate-answered = { $service } respondeu com o erro { $status }.

manage-translate-answered-with = { $service } respondeu com o erro { $status }: { $message }

manage-translate-system-failed = { $service } não conseguiu traduzir a mensagem.

manage-translate-model-wont-load = O modelo de tradução { $model } não carrega. Exclua-o e baixe-o novamente.

translate-this-message-is-in = Esta mensagem está em { $language }.

translate-translate = Traduzir

translate-always-translate = Sempre traduzir { $language }

translate-never-translate = Nunca traduzir { $language }

translate-translating-from = Traduzindo de { $language }…

translate-allow = Permitir { $service }

translate-download-instead = Baixar um modelo em vez disso ({ $size })

translate-sends-to = Traduzir esta mensagem em { $language } a envia para { $service } ({ $host }).

translate-needs-download = Traduzir { $language } neste dispositivo exige o modelo Envoy Translate dele (download de { $size }).

translate-download = Baixar

translate-downloading = Baixando o modelo de tradução de { $language }… { $percent }%

translate-original-in = Mostrando o original, em { $language }.

translate-translated-from = Traduzido de { $language } por { $service }.

translate-show-translation = Mostrar tradução

translate-show-original = Mostrar original

translate-couldnt = Não foi possível traduzir esta mensagem em { $language }: { $error }

translate-try-again = Tentar novamente

translate-nothing-translates = Esta mensagem está em { $language }, que nada neste dispositivo traduz ainda.

translate-nothing-translates-keys = Esta mensagem está em { $language }. O Picacho ainda não tem modelo de tradução para ela, e nenhum serviço de tradução está configurado: defina { $variables } em Ajustes → Desenvolvedor (ou no ambiente do Picacho) para usar um.

translate-translation = Tradução

translate-translate-mail = Traduzir e-mails

translate-translate-mail-caption = Oferece traduzir mensagens escritas em idiomas que você não lê. Desativar isto exclui os modelos de tradução que o Picacho baixou.

translate-into = Traduzir para

translate-into-system = O idioma do seu sistema

translate-target-system = Idioma do sistema ({ $language })

translate-always-title = Sempre traduzir

translate-always-caption = Mensagens nestes idiomas são traduzidas assim que abertas.

translate-never-title = Não oferecer tradução

translate-never-caption = Idiomas que você lê além de { $language }.

translate-add = Adicionar

translate-services = Quem traduz

translate-services-caption = Tentados nesta ordem: o primeiro que conhece o idioma da mensagem traduz. E-mails criptografados nunca são enviados a lugar nenhum.

translate-pill-on-device = Neste dispositivo

translate-pill-sends = Envia e-mails para { $host }

translate-asks-first = Pergunta antes

translate-stop-allowing = Parar de permitir

translate-services-need-keys = Defina { $variables } em Ajustes → Desenvolvedor (ou no ambiente do Picacho) para traduzir com mais serviços.

translate-models = Envoy Translate

translate-own-models = Usar primeiro

translate-own-models-caption = Traduz neste dispositivo com o Envoy Translate antes da tradução do sistema e dos serviços.

translate-models-caption = Cada idioma baixado traduz para { $language }, cerca de 80 MB.

translate-download-language = Baixar um idioma

translate-language-size = { $language } · { $size }

translate-none-downloaded = Nenhum idioma baixado ainda.

translate-no-models-into = O Envoy Translate ainda não traduz para { $language }.

translate-no-models-here = Esta versão do Picacho ainda não tem modelos do Envoy Translate para baixar.

translate-model-downloading = Baixando… { $percent }%

translate-delete = Excluir

translate-models-credit = Os modelos de tradução do próprio Picacho, neste dispositivo. Criados a partir do OPUS-MT do Helsinki-NLP (Apache-2.0) e dos modelos do projeto HPLT (CC-BY-4.0), convertidos para 8 bits pelo Picacho.

translate-local-ai-link = Ajustes de IA local

translate-mb = { $mb } MB

translate-local-ai-off = Desativado. O Envoy Translate, os modelos de tradução do próprio Picacho, traduz e-mails neste dispositivo, baixado por idioma.

translate-local-ai-none = Nenhum idioma do Envoy Translate baixado.

translate-local-ai-downloaded = { $count ->
    [one] 1 idioma baixado, { $size } MB
   *[other] { $count } idiomas baixados, { $size } MB
}

translate-open-settings = Ajustes de tradução
