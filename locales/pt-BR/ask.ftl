# Picacho in Brazilian Portuguese: a translation of locales/en/ask.ftl (see that file for each message's comments).

ask-turn-on-first = Ative primeiro Pergunte à caixa em Ajustes → IA local.

ask-type-a-question = Digite uma pergunta.

ask-no-model = Nenhum modelo pode responder aqui ainda. Configure um servidor de modelos ou baixe o Qwen3 em Resumos.

ask-empty-answer = { $model } não deu nenhuma resposta.

ask-server-bad-address = Esse não é o endereço de um servidor. Use http:// ou https:// com um host, como http://127.0.0.1:11434.

ask-server-off = Sua organização não permite enviar e-mails a servidores de modelos.

ask-server-internet = Esse servidor está na internet. Só servidores neste dispositivo ou na sua própria rede podem ser usados.

ask-server-not-this-computer = Aqui só pode ser usado um servidor de modelos neste dispositivo.

ask-server-unresolved = O nome desse servidor não foi encontrado.

ask-server-unreachable = Não foi possível acessar o servidor de modelos.

ask-server-answered = O servidor de modelos respondeu { $status }.

ask-server-unreadable = Não foi possível ler a resposta do servidor de modelos.

ask-server-choose-a-model = Escolha um modelo.

ask-server-bad-key = Essa chave não pode ser usada.

ask-server-kind-other = Outro servidor

ask-policy-sets-no-model-servers = E-mails nunca são enviados a servidores de modelos.

ask-policy-sets-model-servers-here = Só servidores de modelos neste dispositivo podem ser usados.

ask-policy-invalid-model-servers = O ajuste { $key } da política não é válido, então nada é enviado a servidores de modelos.

ask-inbox-ask-your-inbox = Pergunte à caixa

ask-inbox-palette-keywords = pergunta resposta IA buscar e-mail

ask-inbox-placeholder = Pergunte sobre seus e-mails, como “Quando renova o seguro do carro?”

ask-inbox-ask = Perguntar

ask-inbox-stop = Parar

ask-inbox-caption = As respostas vêm de e-mails, anexos, eventos e notas deste dispositivo, com um link para a fonte de cada informação.

ask-inbox-searching = Procurando nos seus e-mails…

ask-inbox-writing = { $model } está escrevendo a resposta…

ask-inbox-writing-plain = Escrevendo a resposta…

ask-inbox-nothing-found = Nada neste dispositivo corresponde. Tente outras palavras.

ask-inbox-uncited = Esta resposta não cita nada. Confira antes de confiar nela.

ask-inbox-sources = Fontes

ask-inbox-page = página { $page }

ask-inbox-answered-by = { $count ->
    [one] Respondido por { $model } a partir de 1 item deste dispositivo.
   *[other] Respondido por { $model } a partir de { $count } itens deste dispositivo.
}

ask-inbox-check = Um e-mail pode tentar enganar um modelo. Confira o que importa nas fontes.

ask-inbox-withheld = { $count ->
    [one] 1 item criptografado ficou de fora para o servidor de modelos.
   *[other] { $count } itens criptografados ficaram de fora para o servidor de modelos.
}

ask-inbox-switch-caption = Responde perguntas a partir de e-mails, anexos, eventos e notas deste dispositivo, com links para a fonte de cada resposta.

ask-inbox-who = Fazer uma pergunta

ask-inbox-who-caption = Um servidor de modelos responde se houver um configurado; senão, o modelo da Apple, o Gemini Nano ou o Qwen3, se estiver neste dispositivo. Também na paleta de comandos.

ask-inbox-open = Abrir Pergunte à caixa

ask-inbox-use-a-server = Usar um servidor de modelos

ask-inbox-server-caption = Ollama, llama.cpp, LM Studio ou outro servidor com API compatível com OpenAI, neste dispositivo ou na sua própria rede. E-mails criptografados só vão para um neste dispositivo.

ask-inbox-server-caption-here = Ollama, llama.cpp, LM Studio ou outro servidor com API compatível com OpenAI, neste dispositivo.

ask-inbox-server-kind = Servidor

ask-inbox-address = Endereço

ask-inbox-address-caption = Deixe vazio para o endereço habitual do servidor neste dispositivo. Um servidor na sua rede ou tailnet: o endereço dele lá, como http://192.168.1.20:11434.

ask-inbox-model = Modelo

ask-inbox-find-models = Encontrar modelos

ask-inbox-no-models = O servidor não lista nenhum modelo.

ask-inbox-key = Chave

ask-inbox-key-caption = Só se o servidor pedir uma. Guardada no chaveiro do sistema.

ask-inbox-key-kept = Há uma chave guardada no chaveiro do sistema. Digite outra para substituí-la.

ask-inbox-key-placeholder = Chave

ask-inbox-forget-key = Esquecer chave

ask-inbox-context = Contexto

ask-inbox-context-caption = Quanto o modelo lê de uma vez. Maior encontra mais, se o servidor estiver configurado para isso.

ask-inbox-context-k = { $size }K

ask-inbox-save = Salvar

ask-inbox-saving = Salvando…

ask-inbox-server-saved = Salvo.

ask-server-service-name = Seu servidor de modelos

ask-server-private = E-mails criptografados não são enviados a um servidor de modelos em outro computador, e nada neste dispositivo os resume.

ask-inbox-server-summaries = Usar para os resumos

ask-inbox-server-summaries-caption = E-mails novos são enviados ao servidor para serem resumidos assim que chegam. Os criptografados, só a um servidor neste dispositivo.

ask-inbox-server-writing = Usar para a ajuda na escrita

ask-inbox-server-writing-caption = Seu rascunho e a mensagem que você responde vão para o servidor quando você pede ajuda. E-mails criptografados, só a um servidor neste dispositivo.
