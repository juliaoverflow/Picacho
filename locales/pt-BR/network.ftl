# Picacho in Brazilian Portuguese: a community translation of locales/en/network.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

sync-proxy-connection-failed = a conexão falhou: { $error }
sync-proxy-auth-required = o proxy pede nome de usuário e senha
sync-proxy-auth-rejected = o proxy não aceitou o nome de usuário e a senha
sync-proxy-refused = o proxy recusou: { $reason }
sync-proxy-garbled = a resposta do proxy não é uma que o Picacho entenda
sync-proxy-unsendable = o nome do servidor ou as credenciais não podem ser enviados ao proxy
sync-proxy-closed-early = o proxy fechou a conexão
sync-proxy-timed-out = tempo esgotado
sync-proxy-proxy-unresolved = não foi possível resolver o nome do proxy
sync-proxy-unresolved = não foi possível resolver { $host }
sync-proxy-inside = { $host } leva a este computador ou à rede dele, que esta conexão não pode acessar
sync-proxy-could-not-connect = Não foi possível conectar a { $host }:{ $port }: { $error }
sync-proxy-proxied-inside = { $host } não foi solicitado pelo proxy, que poderia acessar este computador ou a rede dele (veja Ajustes → Leitura)
sync-proxy-through-failed = Não foi possível conectar a { $host }:{ $port } pelo proxy { $proxy }: { $error }
sync-proxy-unsupported = O proxy { $proxy } é acessado por TLS, que as conexões de e-mail não podem usar

sync-proxy-socks-general-failure = falha geral
sync-proxy-socks-not-allowed = não permitido pelas regras dele
sync-proxy-socks-network-unreachable = rede inacessível
sync-proxy-socks-host-unreachable = servidor inacessível
sync-proxy-socks-connection-refused = conexão recusada pelo servidor
sync-proxy-socks-ttl-expired = a conexão expirou no caminho
sync-proxy-socks-command-not-supported = ele não oferece suporte a conectar
sync-proxy-socks-address-not-supported = ele não oferece suporte a esse tipo de endereço
sync-proxy-socks-code = resposta { $code }

sync-proxy-pac-bad-url = O endereço do arquivo PAC deve começar com http://, https:// ou file://.
sync-proxy-pac-too-large = O arquivo PAC é maior que 1 MB.
sync-proxy-pac-unreadable = O arquivo PAC não é JavaScript válido: { $error }
sync-proxy-pac-no-function = O arquivo PAC não tem a função FindProxyForURL.
sync-proxy-pac-too-slow = O arquivo PAC demorou demais para responder.
sync-proxy-pac-timed-out = O arquivo PAC não respondeu a tempo.
sync-proxy-pac-busy = O arquivo PAC está ocupado respondendo a outras solicitações.
sync-proxy-pac-wedged = O arquivo PAC parou de responder.
sync-proxy-pac-stopped = O processo do arquivo PAC parou.
sync-proxy-pac-failed = Não foi possível usar o arquivo PAC: { $error }

sync-proxy-problem-host = Informe o nome ou o endereço do servidor do proxy.
sync-proxy-problem-port = Informe a porta do proxy (1–65535).
sync-proxy-problem-user = O nome de usuário é longo demais ou tem caracteres que o proxy não aceita (o de um proxy HTTP não pode ter dois-pontos).
sync-proxy-problem-password = A senha é longa demais (no máximo 255 bytes) ou tem quebras de linha.
sync-proxy-problem-tor-host = Informe o endereço em que o Tor escuta, como 127.0.0.1.
sync-proxy-problem-tor-port = Informe a porta SOCKS do Tor: 9050, ou 9150 para o Navegador Tor.
sync-proxy-problem-pac-url = Informe o endereço do arquivo PAC, começando com http://, https:// ou file://.
sync-proxy-problem-bypass = A lista de servidores a acessar diretamente é longa demais ou tem quebras de linha ou outros caracteres de controle.

sync-proxy-test-through = Conectado a { $server } por { $proxy }.
sync-proxy-test-direct = Conectado a { $server } diretamente (estes ajustes não usam proxy para ele).
sync-proxy-test-reached = Proxy em { $proxy } alcançado. Adicione uma conta para testar uma conexão inteira por ele.
sync-proxy-test-unreachable = Não foi possível alcançar o proxy em { $proxy }: { $error }
sync-proxy-test-pac-loaded = O arquivo PAC foi carregado. Adicione uma conta para testar uma conexão inteira por ele.
sync-proxy-test-nothing = Estes ajustes não usam um proxy próprio.

network-proxy = Proxy
network-explained = As conexões do Picacho, com serviços web e (a menos que você desative) com servidores de e-mail, podem passar por um proxy. Servidores neste computador, como o Proton Mail Bridge, são sempre acessados diretamente.
network-mode-system = Sistema
network-mode-direct = Sem proxy
network-mode-manual = Manual
network-mode-tor = Tor
network-mode-pac = Automático (PAC)
network-system-web = As solicitações web usam o proxy do sistema: { $proxy }.
network-system-web-none = O sistema não tem proxy definido para solicitações web.
network-system-mail = Os servidores de e-mail usam o proxy em ALL_PROXY: { $proxy }.
network-system-mail-none = Os servidores de e-mail são acessados diretamente: ALL_PROXY, o ajuste para todos os protocolos, não está definido (HTTP_PROXY e HTTPS_PROXY são só para solicitações web).
network-direct-explained = Todos os servidores são acessados diretamente, independentemente dos ajustes de proxy do sistema.
network-kind = Tipo
network-host = Servidor
network-host-placeholder = proxy.exemplo.com
network-port = Porta
network-user = Nome de usuário
network-password = Senha
network-optional = Opcional
network-password-kept = Uma senha está salva; deixe vazio para mantê-la.
network-password-forgotten = A senha salva será esquecida quando você salvar.
network-forget-password = Esquecer senha
network-keep-password = Manter senha
network-remote-dns = Consultar nomes pelo proxy
network-remote-dns-caption = O proxy encontra o endereço de cada servidor, então o DNS deste computador não fica sabendo a quais servidores o Picacho se conecta.
network-bypass = Conectar diretamente a
network-bypass-caption = Servidores que não passam pelo proxy, separados por vírgulas: nomes (um nome também cobre seus subdomínios), endereços ou intervalos como 10.0.0.0/8, e <local> para nomes sem ponto.
network-bypass-placeholder = intranet.exemplo.com, 10.0.0.0/8, <local>
network-mail-too = Usar para servidores de e-mail
network-mail-too-caption = IMAP, POP3, SMTP e ManageSieve também se conectam pelo proxy, não apenas as solicitações web. Um proxy HTTP deve permitir CONNECT para as portas de e-mail.
network-tor-explained = O Tor deve estar em execução neste computador. Todas as conexões passam por ele, cada servidor em um circuito próprio, e nada o contorna: se o Tor não estiver em execução, nada se conecta.
network-tor-host = Endereço do Tor
network-tor-port = Porta SOCKS
network-tor-port-caption = 9050 para o serviço Tor, 9150 para o Navegador Tor.
network-tor-privacy = Com o Tor, o Picacho não consulta nomes por conta própria, então não verifica os registros DKIM, SPF e DMARC dos remetentes nem os registros DANE dos servidores.
network-pac-url = Endereço do arquivo PAC
network-pac-url-caption = O arquivo de configuração automática de proxy que a sua rede usa (geralmente wpad.dat), em um endereço http://, https:// ou file://. Ele é sempre buscado diretamente.
network-pac-credentials = Para proxies que o arquivo PAC indica e que perguntam quem está se conectando:
network-pac-last-error = O arquivo PAC falhou da última vez: { $error }. O Picacho se conecta diretamente até que ele funcione.
network-test = Testar
network-testing = Testando…
network-save = Salvar
network-saving = Salvando…
network-saved = Ajustes de rede salvos.

sync-proxy-kerberos-not-through-tor = O login por Kerberos não pode passar pelo Tor: o Kerberos do sistema contata por conta própria os servidores do seu realm, o que contornaria o Tor. Escolha outro ajuste em Ajustes → Rede, ou entre de outra forma.
network-kerberos-tor = As contas que entram com Kerberos não se conectam pelo Tor: o Kerberos do sistema contataria os servidores do seu realm contornando-o.
network-kerberos-direct = O login por Kerberos consulta os servidores do seu realm como o Kerberos do sistema está configurado (krb5.conf, ou o domínio do Windows), não por este proxy; os servidores de e-mail em si ainda passam.
sync-proxy-pac-stopped-running = O arquivo PAC foi interrompido: ele executou por tempo demais ou usou memória demais.
sync-proxy-pac-no-process = Não foi possível iniciar um processo para executar o arquivo PAC: { $error }

## Ajustes de rede próprios de uma conta

network-applies-to = Ajustes para
network-applies-to-profile = Todas as contas (o perfil)
network-account-own = { $account } (ajustes próprios)
network-account-explained = { $account } pode se conectar do seu jeito em vez do jeito do perfil: pelo Tor ou por um proxy próprio, ou direto aos seus servidores, enquanto as outras contas mantêm os ajustes do perfil.
network-accounts-own = Contas com ajustes próprios: { $accounts }.
network-mode-profile = Do perfil
network-account-follows = { $account } segue os ajustes do perfil ({ $mode }).
network-account-everything = Todas as conexões desta conta vão por aqui: aos servidores de e-mail e as solicitações web.
network-proton-push-tor = As notificações push do Proton Mail não chegam pelo Tor: elas chegam pela conexão própria do Firebase, que o contornaria. O Picacho procura e-mails novos em vez disso.
sync-proxy-proton-push-not-through-tor = As notificações push do Proton Mail não podem passar pelo Tor: elas chegam pela conexão própria do Firebase, que contornaria o Tor. O Picacho procura e-mails novos em vez disso.
sync-proxy-webview-cannot-follow = O Proton quer confirmar que é você, mas a verificação não pode ser mostrada com estes ajustes de rede aqui: a janela dela não consegue usar um proxy que pede senha, nem nenhum proxy neste sistema. Escolha outro ajuste em Ajustes → Rede para entrar e depois escolha este de novo.

network-set-by-organization = Sua organização define como o Picacho se conecta, então estes ajustes não podem ser alterados aqui.

network-organization-default = Sua organização sugere estes ajustes; salvar os seus os substitui.

network-doh-explained = Procure os nomes dos servidores por um serviço criptografado, para que sua rede não veja a quais servidores o Picacho se conecta.

network-doh-service = Serviço

network-doh-off = Desativado (DNS do sistema)

network-doh-custom = Personalizado

network-doh-address = Endereço

network-doh-address-caption = O endereço https do serviço, como https://dns.example/dns-query.

network-doh-tor = Com o Tor ativado, é o Tor que procura os nomes.

network-encrypted-dns = DNS criptografado

network-dns-protocol = Protocolo

network-dns-over-https = DNS sobre HTTPS

network-dns-over-tls = DNS sobre TLS

network-dot-address-caption = O nome do serviço, com a porta se não for 853, como dns.example ou dns.example:853.

network-dns-over-quic = DNS sobre QUIC

network-doh-network = O servidor DNS da minha rede

network-doh-network-caption = Criptografado se o servidor DNS da sua rede oferecer isso; caso contrário, a busca é como em Desativado.

network-dns-now-checking = Verificando o que sua rede oferece…

network-dns-now-encrypted = Criptografado agora, com { $protocol }, pelo servidor DNS da sua rede ({ $resolver }).

network-dns-now-not-offered = Sem criptografia agora: o servidor DNS da sua rede não oferece nenhuma conexão criptografada que o Picacho possa usar.

network-dns-now-unverified = Sem criptografia agora: o servidor DNS da sua rede oferece isso, mas o Picacho não conseguiu confirmar que o servidor é dele.

network-dns-now-local = O Picacho não criptografa agora: um servidor DNS neste computador responde, e o Picacho não consegue saber se ele criptografa.
