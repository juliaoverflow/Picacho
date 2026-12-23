# Picacho in Brazilian Portuguese: a community translation of locales/en/certificates.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

trust-not-a-certificate = Este não é um certificado que o Picacho consiga ler.
trust-no-certificates-in-file = Nenhum certificado foi encontrado neste arquivo (PEM, DER ou PKCS#7).
trust-too-many-in-file = Um arquivo pode conter no máximo { $n } certificados.
trust-file-too-large = { $file } é grande demais para ser um arquivo de certificado.
trust-not-an-authority = “{ $name }” não é uma autoridade certificadora. Para aceitar o certificado próprio de um servidor, examine o servidor abaixo e confie no certificado dele.
trust-authority-expired = “{ $name }” expirou, então não pode garantir nada.
trust-too-many-authorities = O Picacho confia em no máximo { $n } autoridades próprias.
trust-too-many-exceptions = O Picacho guarda no máximo { $n } exceções de servidor.
trust-invalid-host = Informe o nome ou o endereço IP do servidor.
trust-invalid-port = Informe uma porta entre 1 e 65535.

trust-hint-settings = para confiar nele, veja Ajustes → Rede → Certificados
trust-exception-mismatch = { $host }:{ $port } apresentou um certificado diferente do que você aceitou para ele (SHA-256 { $found }). Se o certificado do servidor foi substituído, examine-o novamente em Ajustes → Rede → Certificados.
trust-exception-unverifiable-with-client-certificate = Seu certificado de cliente só vai para um servidor verificado antes, e o certificado de { $host }, aceito por uma exceção, não pode ser verificado por si só (está expirado ou não é autoassinado); não conectado. Peça um certificado que possa ser verificado ou adicione a autoridade que o emitiu em Ajustes → Rede → Certificados.
trust-no-certificate = O servidor não apresentou certificado.
trust-encrypted-hello-refused = { $host } recusou a conexão que oculta o nome dele (Encrypted Client Hello).
trust-certificate-changed = { $host } apresentou um certificado diferente em uma segunda conexão; tente novamente
trust-unknown-destination = O Picacho não conseguiu identificar para qual servidor é esta conexão
trust-handshake-failed = Não foi possível estabelecer a conexão segura: { $error }
trust-starttls-refused = O servidor não iniciou a criptografia: { $said }
trust-starttls-garbled = A resposta do servidor antes da criptografia não é uma que o Picacho entenda.
trust-data-before-tls = O servidor enviou dados inesperados antes de a criptografia começar.

trust-upgrade = Criptografia
trust-upgrade-none = TLS
trust-upgrade-imap = IMAP STARTTLS
trust-upgrade-pop = POP3 STLS
trust-upgrade-smtp = SMTP STARTTLS
trust-upgrade-sieve = Sieve STARTTLS
trust-upgrade-ldap = LDAP StartTLS

trust-problem-expired = O certificado expirou.
trust-problem-not-yet-valid = O certificado ainda não é válido.
trust-problem-self-signed = O certificado garante a si mesmo (autoassinado); nenhuma autoridade confiável o garante.
trust-problem-unknown-issuer = O certificado foi emitido por uma autoridade em que não se confia, ou o servidor não enviou as autoridades intermediárias.
trust-problem-name-mismatch = O certificado é para outros nomes que não os deste servidor.
trust-problem-other = O certificado não é verificado: { $error }

trust-authorities = Autoridades certificadoras
trust-authorities-explained = Autoridades em que o Picacho confia além das do sistema, como a raiz da sua empresa. Cada uma pode ser confiável para conexões com servidores, para assinaturas S/MIME, ou ambos. O repositório de confiança do sistema não é alterado.
trust-no-authorities = Nenhuma: o Picacho confia nas autoridades em que o sistema confia.
trust-add-authority = Adicionar autoridade…
trust-authority-caption = Emitida por { $issuer } · até { $until } · { $fingerprint }…
trust-for-connections = Conexões
trust-for-smime = S/MIME
trust-show-details = Detalhes
trust-hide-details = Ocultar detalhes
trust-remove = Remover
trust-remove-authority-title = Deixar de confiar nesta autoridade?
trust-remove-authority-body = Servidores e signatários S/MIME garantidos apenas por “{ $name }” deixarão de ser considerados confiáveis.
trust-authorities-added =
    { $n ->
        [0] Essas autoridades já eram confiáveis.
        [one] Uma autoridade confiável adicionada.
       *[other] { $n } autoridades confiáveis adicionadas.
    }
trust-authority-added = “{ $name }” adicionada como autoridade confiável.
trust-authority-removed = A autoridade não é mais confiável.
trust-saved = Salvo.
trust-saving = Salvando…

trust-exceptions = Exceções de servidor
trust-exceptions-explained = Servidores cujo certificado o Picacho aceita embora ele não seja verificado, como um autoassinado. Cada exceção vale para um servidor e porta e exatamente aquele certificado: se o servidor apresentar outro, o Picacho se recusa a conectar.
trust-no-exceptions = Nenhuma.
trust-exception-caption = { $name } · até { $until } · SHA-256 { $fingerprint }
trust-remove-exception-title = Remover esta exceção?
trust-remove-exception-body = O Picacho voltará a verificar o certificado de { $host }:{ $port } normalmente.
trust-exception-added = O Picacho aceita este certificado para { $host }:{ $port }.
trust-exception-removed = A exceção foi removida.

trust-examine-title = Examinar o certificado de um servidor
trust-recent-explained = Recusados recentemente por causa dos certificados:
trust-examine-explained = Veja qual certificado um servidor apresenta e por que não é confiável, antes de confiar nele. Nada é enviado ao servidor além do que o início da criptografia exige.
trust-host = Servidor
trust-host-placeholder = mail.exemplo.com
trust-port = Porta
trust-examine = Examinar
trust-examining = Conectando…
trust-dismiss = Dispensar
trust-close = Fechar
trust-accepted-verified = O Picacho confia neste certificado: ele é verificado.
trust-accepted-exception = O Picacho aceita este certificado: você abriu uma exceção para ele.
trust-refused = O Picacho não confia neste certificado: { $error }
trust-chain = Emitido por meio de: { $names }
trust-this-certificate = Confiar neste certificado para este servidor
trust-its-authority = Confiar na autoridade dele, “{ $name }”
trust-before-trusting = Confie apenas em um certificado cuja impressão digital SHA-256 o administrador do servidor confirmou a você. Caso contrário, alguém na rede pode estar se passando pelo servidor para ler seus e-mails e sua senha.
trust-subject = Emitido para
trust-issuer = Emitido por
trust-names = Nomes
trust-valid = Válido
trust-valid-range = { $from } a { $until }
trust-serial = Número de série
trust-and-more = , e mais { $n }

trust-managed-connections = Confiável para a sua organização em conexões

trust-managed-smime = Confiável para a sua organização em S/MIME

trust-managed-both = Confiável para a sua organização em conexões e S/MIME

trust-dane-mismatch = { $host }:{ $port } apresentou um certificado que seus registros DANE não citam; não conectou.

trust-dane-records-bogus = Os registros DANE de { $host }:{ $port } falharam nas verificações DNSSEC; não conectou.
