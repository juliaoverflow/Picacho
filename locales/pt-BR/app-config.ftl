# Picacho in Brazilian Portuguese: a community translation of locales/en/app-config.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

developer-title = Desenvolvedor
app-config-title = Configuração
app-config-explained = Registros de login, servidores e chaves de serviço que normalmente são compilados quando o Picacho é criado (a partir do .env). Cada campo começa com o valor da compilação, ou o do ambiente onde o Picacho o lê; o que você salvar aqui é usado no lugar, e Usar padrão volta a ele.
app-config-applies = Novos logins e solicitações usam o que está salvo imediatamente. Contas já adicionadas mantêm o registro com que entraram até entrarem novamente.
app-config-secrets = O que é salvo aqui fica no chaveiro do sistema, não no banco de dados do Picacho, e não é incluído nos backups.

app-config-outside-notice = A configuração de desenvolvedor foi alterada fora do Picacho. Ela não é usada até você revisá-la em Ajustes → Desenvolvedor.
app-config-outside-warning = A configuração de desenvolvedor no chaveiro foi alterada fora do Picacho. Até você escolher, o Picacho usa os padrões. Use estes valores somente se você mesmo os alterou: eles decidem para onde são enviados logins, tokens e e-mails.
app-config-outside-removed = A configuração salva foi removida do chaveiro.
app-config-outside-empty = (vazio)
app-config-outside-accept = Usar estes valores
app-config-outside-discard = Descartar

app-config-group-google = Google
app-config-group-microsoft = Microsoft
app-config-group-fastmail = Fastmail
app-config-group-dropbox = Dropbox (anexos grandes)
app-config-group-pinal = Pinal
app-config-group-push-relay = Relay de push (auto-hospedado)
app-config-group-proton = Proton Mail
app-config-group-proton-push = Notificações push do Proton
app-config-group-proton-pass = Proton Pass
app-config-group-firebase = Firebase (push do Proton)
app-config-group-translation = Serviços de tradução
app-config-group-local-ai = Modelos de IA local

app-config-google-client-id = ID do cliente OAuth
app-config-google-client-secret = Segredo do cliente OAuth
app-config-microsoft-client-id = ID do aplicativo (cliente) do Entra
app-config-fastmail-client-id = ID do cliente OAuth
app-config-dropbox-app-key = Chave do app
app-config-pinal-accounts = Servidor da Pinal Accounts
app-config-pinal-client-id = ID do cliente OAuth
app-config-pinal-mail-domains = Domínios de e-mail (separados por vírgula)
app-config-pinal-imap = Servidor IMAP (host:porta)
app-config-pinal-smtp = Servidor SMTP (host:porta)
app-config-pinal-mail-api = API de e-mail para e-mail de acesso zero (endereço)
app-config-push-relay = Relay de push para notificações instantâneas (endereço)
app-config-proton-app-token = Token do nome do app
app-config-proton-app-version = Versão do app
app-config-proton-app-platform = Plataforma forçada
app-config-proton-push-app-token = Token do nome do app
app-config-proton-push-app-version = Versão do app
app-config-proton-push-app-platform = Plataforma
app-config-proton-pass-app-token = Token do nome do app
app-config-proton-pass-app-version = Versão do app
app-config-proton-pass-app-platform = Plataforma
app-config-fcm-api-key = Chave de API web
app-config-fcm-app-id = ID do app Android
app-config-fcm-project-id = ID do projeto
app-config-fcm-sender-id = ID do remetente (número do projeto)
app-config-fcm-package = Nome do pacote Android
app-config-fcm-cert-sha1 = SHA-1 do certificado de assinatura
app-config-fcm-vapid-key = Chave VAPID de push web
app-config-deepl-api-key = Chave de API do DeepL
app-config-libretranslate-api-key = Chave de API do LibreTranslate (desnecessária para o seu próprio servidor sem chaves)
app-config-libretranslate-url = Servidor LibreTranslate
app-config-models-url = Baixar modelos de (verificados como os arquivos publicados)
app-config-local-models = Pasta de modelos não publicados

app-config-local-fonts = Pasta de fontes de emojis não publicadas

app-config-source-default = { $variable } · padrão
app-config-source-default-none = { $variable } · não definido
app-config-source-fallback = { $variable } · não definido, então { $fallback }
app-config-source-settings = { $variable } · definido aqui
app-config-source-off = { $variable } · desativado aqui
app-config-use-default = Usar padrão

app-config-save = Salvar
app-config-saving = Salvando…
app-config-saved = Configuração salva
app-config-unchanged = Nada foi alterado
app-config-invalid-text = não pode conter quebras de linha nem outros caracteres de controle.
app-config-invalid-url = não é um endereço http ou https.
app-config-invalid-dropbox-app-key = não é uma chave de app do Dropbox (letras e dígitos).
app-config-invalid-server = não é um host e porta, como mail.exemplo.com:993.
app-config-invalid-push-relay = não é um endereço https sem nada depois do host (http somente para este dispositivo).

app-config-invalid-libretranslate-url = não é um endereço https (http somente para este computador), ou contém nome de usuário, senha, consulta ou fragmento.
app-config-unknown = não é um valor que os Ajustes definem.

developer-diagnostics-title = Diagnóstico
developer-diagnostics = Resumo de diagnóstico
developer-diagnostics-caption = A versão, a compilação e a plataforma do Picacho, e de onde vem cada valor da Configuração, sem os valores, endereços ou pastas: para colar em um relatório de erro.
developer-copy-diagnostics = Copiar
developer-diagnostics-copied = Diagnóstico copiado
developer-logs = Registros
developer-logs-caption = As últimas linhas que a janela e o processo em segundo plano escreveram. Os registros só são mantidos quando o Picacho não é iniciado de um terminal.
developer-refresh-logs = Atualizar
developer-open-folder = Abrir
developer-log-none = Nenhum registro ainda.
developer-log-empty = O registro está vazio.
developer-couldnt-open-folder = Não foi possível abrir a pasta: { $error }

developer-locations-title = Locais dos dados
developer-location-data = Dados (contas, cache de e-mails, banco de dados)
developer-location-settings = Ajustes (settings.json, atalhos, temas)
developer-location-state = Estado da janela (state.json)
developer-location-cache = Cache (pode ser excluído com segurança)
developer-location-models = Modelos de IA local
developer-location-logs = Registros
developer-location-profiles = Outros perfis
developer-location-keychain = Serviço do chaveiro
developer-location-keychain-caption = Senhas, tokens e a configuração de desenvolvedor ficam no chaveiro do sistema com este nome.

developer-preview-title = Pré-visualização do layout de telefone
developer-preview = Mostrar o layout de telefone
developer-preview-caption-set = Escolhido aqui. Vale na próxima vez que o Picacho iniciar.
developer-preview-caption-env-on = Ativado por padrão (PICACHO_MOBILE). Vale na próxima vez que o Picacho iniciar.
developer-preview-caption-env-off = Desativado por padrão (PICACHO_MOBILE). Vale na próxima vez que o Picacho iniciar.
developer-preview-top = Espaço acima (pontos)
developer-preview-bottom = Espaço abaixo (pontos)
developer-preview-inset-caption = Vazio: { $points }, o padrão.
developer-preview-saved = Salvo. Vale na próxima vez que o Picacho iniciar.
developer-preview-bad-inset = O espaço acima e abaixo deve ser, cada um, um número de pontos de 0 a 200.

developer-tab-general = Geral
developer-tab-logs = Registros
developer-logs-title = Registros

app-config-group-tuta = Tuta Mail
app-config-tuta-client-version = Versão do cliente
app-config-tuta-client-name = Nome do cliente
app-config-tuta-platform = Substituir plataforma
app-config-tuta-api = Servidor da API
app-config-tuta-mail-namespace = Namespace do e-mail
app-config-tuta-system-sender = Remetente do sistema
app-config-invalid-mail-namespace = não tem só letras minúsculas.
app-config-invalid-address = não é um endereço de e-mail.
app-config-invalid-tuta-platform = não é linux, macos, windows, android, ios nem web.
