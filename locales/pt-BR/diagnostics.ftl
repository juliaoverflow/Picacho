# Picacho in Brazilian Portuguese: a community translation of locales/en/diagnostics.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

diagnostics-title = Diagnóstico de sincronização
diagnostics-intro = Como foram as conexões do Picacho com os servidores de cada conta: o que os servidores dizem que sabem fazer (e as RFCs que definem isso), como as conexões foram protegidas e como foram as sincronizações recentes.
diagnostics-no-accounts = Adicione uma conta para ver o diagnóstico dela.
diagnostics-loading = Carregando…
diagnostics-refresh = Atualizar
diagnostics-copy-summary = Copiar resumo
diagnostics-summary-copied = Resumo copiado, sem senhas, tokens nem seus endereços
diagnostics-overview = Visão geral
diagnostics-provider = Provedor
diagnostics-sign-in = Login
diagnostics-sign-in-password = Senha
diagnostics-sign-in-oauth = Login no navegador (OAuth)
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = Certificado de cliente
diagnostics-sign-in-app-password = Senha de app
diagnostics-last-success = Última sincronização bem-sucedida
diagnostics-never = Nunca
diagnostics-last-error = Último erro
diagnostics-none = Nenhum
diagnostics-runs = Sincronizações e envios recentes
diagnostics-failures = Com falha
diagnostics-failing-now = Falhas seguidas
diagnostics-median = Tempo habitual de sincronização
diagnostics-slowest = Sincronização mais lenta
diagnostics-servers = Servidores
diagnostics-role-incoming = E-mail recebido
diagnostics-role-outgoing = E-mail enviado
diagnostics-role-api = API de e-mail
diagnostics-role-identity = E-mail enviado de { $address }
diagnostics-role-other = Também contatado
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = Última conexão
diagnostics-not-connected-yet = Nenhuma conexão vista ainda. Ela é registrada na próxima vez que o Picacho se conectar.
diagnostics-handshake-failed = A negociação TLS falhou: { $error }
diagnostics-verified = Certificado verificado
diagnostics-by-exception = Aceito por uma exceção de certificado
diagnostics-client-certificate = Seu certificado de cliente foi apresentado
diagnostics-seen = Visto em { $when }
diagnostics-certificate = Certificado
diagnostics-issued-by = Emitido por { $issuer }
diagnostics-valid-until = Válido até { $date }
diagnostics-expired = Expirou em { $date }
diagnostics-capabilities = Capacidades
diagnostics-not-heard-yet = Ainda não conhecidas. Elas são registradas na próxima vez que o Picacho fizer login.
diagnostics-sasl = Métodos de login oferecidos
diagnostics-detail-greeting = Saudação
diagnostics-detail-before-sign-in = Só antes do login
diagnostics-detail-software = Software do servidor
diagnostics-detail-push = Push
diagnostics-recent-syncs = Sincronizações recentes
diagnostics-no-runs = Nenhuma sincronização registrada ainda.
diagnostics-run-sync = Sincronização
diagnostics-run-send = Envio
diagnostics-run-ok = Concluído
diagnostics-run-retried = tentado duas vezes
diagnostics-checks = Verificações de segurança
diagnostics-checks-caption = Conecta a cada servidor para examinar o TLS e o certificado dele, e consulta o DNS sobre os registros DANE dele e os registros MX, MTA-STS e TLS-RPT do domínio do seu e-mail. Nada é enviado além do necessário: nem senha nem e-mail.
diagnostics-run-checks = Verificar
diagnostics-checking = Verificando…
diagnostics-checked-at = Verificado em { $when }
diagnostics-refused = Recusado: { $error }
diagnostics-problems = Problemas
diagnostics-chain = Certificados que o servidor mostrou
diagnostics-dnssec-secure = Assinado com DNSSEC
diagnostics-dnssec-insecure = Sem assinatura DNSSEC
diagnostics-dnssec-bogus = A validação DNSSEC falhou
diagnostics-dane-none = Nenhum registro TLSA
diagnostics-dane-unsigned = Há registros TLSA, mas eles não são assinados com DNSSEC, então não contam
diagnostics-dane-bogus = Os registros TLSA não passam na validação DNSSEC
diagnostics-dane-matched = Corresponde ao certificado do servidor ({ $record })
diagnostics-dane-mismatch = Nenhum registro TLSA corresponde ao certificado do servidor
diagnostics-dane-unusable = Nenhum dos registros TLSA é de um tipo que o DANE define
diagnostics-dane-not-compared = Não foi possível ver o certificado do servidor para comparar
diagnostics-domain = Domínio de e-mail { $domain }
diagnostics-domain-caption = Como outros servidores entregam e-mails para você.
diagnostics-mx = Servidores de e-mail (MX)
diagnostics-mx-none = Nenhum registro MX
diagnostics-mta-sts-none = Nenhuma política MTA-STS publicada
diagnostics-mta-sts-no-policy = O registro MTA-STS está publicado, mas a política dele não foi encontrada
diagnostics-mta-sts-enforce = Obrigatória
diagnostics-mta-sts-testing = Só em teste
diagnostics-mta-sts-off = Desativada
diagnostics-mta-sts-covers-all = A política cita todos os hosts MX
diagnostics-mta-sts-uncovered = A política não cita estes hosts MX: { $hosts }
diagnostics-tls-rpt-none = Não pede relatórios TLS
diagnostics-mx-dane-usable = Protegido por DANE
diagnostics-mx-dane-none = Nenhum registro DANE utilizável
diagnostics-rejections = Certificados recusados recentemente
diagnostics-export-title = Pacote de diagnóstico
diagnostics-export-caption = Um arquivo ZIP para anexar a um relatório de bug: o que esta página mostra de cada conta, as verificações feitas e as mensagens do próprio log do Picacho. Senhas, tokens, seus endereços e nomes, os nomes das suas pastas e todos os e-mails ficam de fora.
diagnostics-export = Exportar pacote de diagnóstico censurado
diagnostics-exported = Pacote de diagnóstico salvo
diagnostics-clear-title = Limpar o diagnóstico registrado
diagnostics-clear-caption = Esquece as sincronizações registradas de cada conta e o que se soube dos servidores delas. As sincronizações daqui em diante voltam a ser registradas.
diagnostics-clear-body = As sincronizações registradas de cada conta, os erros delas e o que se soube dos servidores são esquecidos. Seus e-mails e ajustes não mudam.
diagnostics-clear = Limpar
diagnostics-cleared = Diagnóstico registrado limpo

diagnostics-health-mx-null = Não aceita e-mails (MX nulo)
diagnostics-health-spf-none = Sem registro SPF: os receptores não sabem quais servidores podem enviar em nome deste domínio
diagnostics-health-spf-lookups-ok = Consultas DNS: { $n } das 10 que os receptores seguem
diagnostics-health-spf-lookups = Consultas DNS: { $n }; os receptores seguem 10 e consideram o resto como falha
diagnostics-health-spf-neutral-all = Termina em “?all”: e-mails de outros servidores ficam neutros, não falham
diagnostics-health-spf-several = Mais de um registro SPF: os receptores consideram todos como falha
diagnostics-health-spf-ptr = Usa “ptr”, no qual os receptores são orientados a não confiar
diagnostics-health-spf-no-all = Não termina em “-all” nem “~all”: e-mails de outros servidores ficam neutros
diagnostics-health-spf-pass-all = “+all” deixa qualquer servidor passar
diagnostics-health-spf-missing-include = { $domain } está incluído, mas não publica registro SPF
diagnostics-health-spf-unknown = Os receptores não conseguem ler “{ $term }”
diagnostics-health-dkim-none = Nenhuma chave DKIM encontrada (seletores tentados: { $n }, dos seus e-mails, dos relatórios DMARC e os comuns)
diagnostics-health-dkim-broken = { $selector }: a chave não pode ser lida
diagnostics-health-dkim-revoked = { $selector }: revogada (chave vazia)
diagnostics-health-dkim-testing = { $selector }: em teste (t=y), então suas assinaturas contam como ausentes
diagnostics-health-dkim-short = { $selector }: RSA de { $bits } bits é fraca; use 2048
diagnostics-health-dkim-key = { $selector }: { $kind }, { $bits } bits
diagnostics-health-dkim-reports = Os relatórios de assinaturas com falha vão para { $to } ({ $percent }% das assinaturas com falha)
diagnostics-health-dkim-reports-no-address = O registro _report._domainkey não indica nenhum endereço (ra=), então nenhum relatório é enviado
diagnostics-health-dkim-reports-unusable = O registro _report._domainkey não pode ser lido ou há vários, então nenhum relatório é enviado
diagnostics-health-dmarc-none = Sem política DMARC: os receptores decidem sozinhos o que fazer com e-mails que falham
diagnostics-health-dmarc-invalid = O registro DMARC não indica uma política válida (p=)
diagnostics-health-dmarc-policy = Política “{ $policy }” para { $percent }% dos e-mails que falham, publicada em { $at }
diagnostics-health-dmarc-policy-at = Política “{ $policy }”, publicada em { $at }
diagnostics-health-dmarc-testing = Em modo de teste (t=y): os destinatários aplicam uma política um nível mais branda
diagnostics-health-dmarc-pct = pct={ $percent } não faz mais parte do DMARC: use t=y para testar uma política
diagnostics-health-dmarc-monitor = “p=none” apenas monitora: mude para quarantine ou reject quando os relatórios estiverem corretos
diagnostics-health-dmarc-no-reports = Não pede relatórios agregados (rua)
diagnostics-health-dmarc-reports = Os relatórios agregados vão para { $to }
diagnostics-health-dmarc-unauthorized = { $to } não aceitou receber os relatórios deste domínio, então os receptores não enviam nenhum
diagnostics-health-tls-rpt = Os relatórios vão para { $to }
diagnostics-health-bimi-none = Sem registro BIMI
diagnostics-health-bimi-not-eligible = Logotipos só aparecem com política DMARC quarantine ou reject para 100% dos e-mails
diagnostics-health-bimi-location = O endereço do logotipo deve ser um link HTTPS para um arquivo SVG
diagnostics-health-bimi-no-certificate = Sem certificado de marca (a=): o Gmail e o Apple Mail não exibem logotipo sem ele
diagnostics-health-bimi-verified = Certificado de marca verificada (VMC) de { $holder }, válido até { $until }
diagnostics-health-bimi-common = Certificado de marca comum (CMC) de { $holder }, válido até { $until }
diagnostics-health-bimi-certificate-failed = O certificado de marca não é válido: { $error }
diagnostics-health-wkd-advanced = método avançado
diagnostics-health-wkd-direct = método direto
diagnostics-health-wkd-key = Fornece a chave { $fingerprint } para { $email } ({ $method })
diagnostics-health-wkd-no-key = Há um diretório de chaves na web ({ $method }), mas ele não fornece chave utilizável para { $email }
diagnostics-health-wkd-none = Sem diretório de chaves na web: seus contatos não encontram sua chave OpenPGP pelo seu domínio
diagnostics-health-dnsbl-listed = { $subject } está na { $list }: servidores que a usam recusam os e-mails ou os marcam como spam
diagnostics-health-dnsbl-clear = Não está em { $lists }
diagnostics-health-dnsbl-checked = Verificado: { $subjects }
diagnostics-health-dnsbl-unusable = { $lists } não respondeu corretamente pelo seu servidor DNS, então não foi verificada
diagnostics-health-dnsbl-nothing = Nenhum endereço público para verificar
diagnostics-tab = Diagnóstico de sincronização
diagnostics-record = Registrar diagnóstico de sincronização
diagnostics-record-caption-off = Desativado: nada sobre seus servidores, conexões ou sincronizações é registrado. Ative para ver o que seus servidores sabem fazer, como as conexões foram protegidas e como vão as sincronizações daqui em diante, e para exportar um pacote para um relatório de bug.
diagnostics-record-caption-on = Ativado: o Picacho registra como vão suas conexões e sincronizações, só neste computador (nunca sincronizado). Desativar esquece tudo o que foi registrado.
diagnostics-pim = Agendas e contatos
diagnostics-pinned = Certificado verificado e fixado
diagnostics-run-drafts = Rascunhos
diagnostics-run-calendar = Agenda
diagnostics-run-contacts = Contatos
diagnostics-dns-reason =
    { $code ->
        [0] Outro erro
        [1] Tipo de chave DNSSEC não suportado
        [2] Tipo de resumo DNSSEC não suportado
        [3] Resposta desatualizada
        [4] Resposta substituída por uma política
        [5] Não foi possível verificar o DNSSEC
        [6] Falha na validação DNSSEC
        [7] Assinatura DNSSEC expirada
        [8] Assinatura DNSSEC ainda não válida
        [9] Falta a chave DNSSEC
        [10] Faltam as assinaturas DNSSEC
        [11] Chave DNSSEC não destinada a zonas
        [12] Falta a prova DNSSEC
        [13] Erro lembrado
        [14] Servidor não está pronto
        [15] Bloqueado pelo operador do servidor
        [16] Bloqueado por ordem externa
        [17] Bloqueado por um filtro que você pediu
        [18] Não é permitido consultar este servidor
        [19] Resposta desatualizada de que o nome não existe
        [20] Servidor não responsável pelo domínio
        [21] Consulta não suportada
        [22] Não foi possível acessar os servidores de nomes do domínio
        [23] Erro de rede
        [24] Os dados do domínio não podem ser usados
        [25] A assinatura DNSSEC expira antes de começar
        [26] Consulta feita cedo demais
        [27] Número de iterações NSEC3 não suportado
        [28] Não é possível seguir a política pedida
        [29] Resposta criada pelo servidor
        [30] Tipo de registro inválido
        [31] Consultas demais
        [32] Cota esgotada
        [33] DNSSEC desativado para o domínio
        [34] O domínio precisa de um DNS mais recente
        [35] Bloqueado por outro servidor DNS
       *[other] Motivo desconhecido
    }
diagnostics-dns-says = O servidor DNS diz: { $reason } (código { $code })
diagnostics-dns-says-more = O servidor DNS diz: { $reason } (código { $code }), “{ $text }”

diagnostics-health-caa-none = Sem registro CAA “issuemail”: qualquer autoridade pode emitir certificados S/MIME para os endereços do domínio

diagnostics-health-caa-issuers = Só { $issuers } pode emitir certificados S/MIME para os endereços do domínio, segundo { $at }

diagnostics-health-caa-nobody = Nenhuma autoridade pode emitir certificados S/MIME para os endereços do domínio, segundo { $at }
