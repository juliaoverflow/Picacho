# Picacho in Brazilian Portuguese: a community translation of locales/en/encryption.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

encryption-never = Nunca

encryption-1-year = 1 ano

encryption-years = { $n } anos

encryption-good = Boa

encryption-untrusted-no-trusted-authority-vouches-for = Não confiável: nenhuma autoridade confiável garante o certificado

encryption-weak-a-key-in-its-chain-is-too-short = Fraca: uma chave na cadeia de certificados é curta demais para ser confiável

encryption-unverified-the-message-doesnt-include-the = Não verificada: a mensagem não inclui o certificado

encryption-revoked-the-certificate-was-withdrawn = Revogada: o certificado foi retirado

encryption-bad-the-signature-doesnt-match = Ruim: a assinatura não corresponde

encryption-expired = expirou em { $date }

encryption-expires = expira em { $date }

encryption-your-key = sua chave

encryption-public-key = chave pública

encryption-revoked = revogada

encryption-no-name = (sem nome)

encryption-revoked-2 = Revogada

encryption-your-key-2 = Sua chave

encryption-found-automatically-checked-by-you = Encontrada automaticamente, verificada por você

encryption-found-automatically-not-checked-compare-the = Encontrada automaticamente, não verificada: compare a impressão digital com o dono

encryption-public-key-2 = Chave pública

encryption-remove-expiry = Remover validade

encryption-renew = Renovar…

encryption-show = Mostrar

encryption-fingerprint = Impressão digital

encryption-check = Verificar…

encryption-remove = Remover

encryption-no-keys-yet = Nenhuma chave ainda.

encryption-openpgp-keys = Chaves OpenPGP

encryption-import-keys = Adicionar chaves

encryption-new-and-renewed-keys-expire = Chaves novas e renovadas expiram:

encryption-import-keys-2 = Importar chaves…

encryption-create-a-key = Criar uma chave

encryption-share-your-public-key = Compartilhar sua chave pública

encryption-save-public-keys = Salvar chaves públicas…

encryption-publish-on-keys-openpgp-org = Publicar em keys.openpgp.org

encryption-export-for-wkd = Exportar para WKD…

encryption-publish-on-keyserver = Publicar em servidor de chaves…

encryption-ask-for-encrypted-replies = Pedir respostas criptografadas ({ $email })

encryption-find-keys = Encontrar chaves

encryption-looking = Procurando…

encryption-find-key = Encontrar chave

encryption-import-certificates = Importar certificados

encryption-your-own-p12-pfx-with-the = .p12 ou .pfx (com a senha acima), .pem, .crt ou .cer.

encryption-import-certificates-2 = Importar certificados…

encryption-signers = Signatários

encryption-certificates-in-this-message = Certificados nesta mensagem

encryption-this-message-carries-certificates = { $count ->
        [one] Esta mensagem traz { $count } certificado
       *[other] Esta mensagem traz { $count } certificados
    }

encryption-imported-they-let-you-write-to = Importados, eles permitem que você escreva criptografado para os donos. Importar não garante nada: qualquer pessoa pode enviar um certificado, e uma assinatura feita por um só é confiável quando uma autoridade em que seu sistema confia o emitiu.

encryption-import-certificates-3 = Importar certificados

encryption-revocation-lists-crl = Listas de revogação (CRL)

encryption-lists-of-withdrawn-certificates-as-your = Certificados retirados contra os quais verificar assinaturas (.crl ou .pem).

encryption-revocation-lists = Listas de revogação

encryption-revoked-3 = { $revoked } revogados

encryption-an-unnamed-issuer = Um emissor sem nome

encryption-add-revocation-lists = Adicionar listas de revogação…

encryption-save-revocation-certificate = Salvar certificado de revogação…

encryption-keep-it-somewhere-safe-away-from = Guarde-o em um lugar seguro, longe deste dispositivo. Importá-lo, aqui ou em qualquer app, revoga esta chave definitivamente: use-o somente se a chave foi perdida ou outra pessoa pode tê-la.

encryption-autocrypt-setup-message = Mensagem de configuração do Autocrypt

encryption-your-encryption-key-from-another-mail = Sua chave de criptografia, de outro app de e-mail

encryption-type-the-setup-code-that-app = Digite o código de configuração que esse app mostrou (36 dígitos) para usar a mesma chave aqui.

encryption-import-key = Importar chave

encryption-import = Importar

encryption-isnt-an-armored-key-file = { $path } não é um arquivo de chave blindado.

encryption-imported-keys = { $n ->
        [one] { $n } chave importada
       *[other] { $n } chaves importadas
    }

encryption-your-key-from-the-other-app = Sua chave do outro app está pronta para uso

encryption-add-an-account-first-the-key = Adicione primeiro uma conta: a chave é para o endereço dela.

encryption-your-new-key-is-ready-save = Sua nova chave está pronta. Salve sua chave pública para compartilhá-la.

encryption-renewed-share-your-public-key-again = Renovada. Compartilhe sua chave pública novamente para que os outros vejam a nova data.

encryption-the-fingerprints-match-the-key-is = As impressões digitais correspondem: a chave está verificada

encryption-key-marked-as-checked = Chave marcada como verificada

encryption-key-removed = Chave removida

encryption-public-key-saved = Chave pública salva

encryption-revocation-certificate-saved-keep-it-somewhere = Certificado de revogação salvo. Guarde-o em um lugar seguro.

encryption-found-the-key-on-keys-openpgp = Chave encontrada em keys.openpgp.org

encryption-enter-an-email-address-or-a = Informe um endereço de e-mail ou a impressão digital de uma chave para procurá-la.

encryption-no-key-was-found-for = Nenhuma chave foi encontrada para { $email }.

encryption-found-the-key-for-on = Chave de { $email } encontrada em { $label }

encryption-found-another-key-for-on = Outra chave de { $email } foi encontrada em { $label }. Ela substitui a que você tinha.

encryption-imported-certificates = { $n ->
        [one] { $n } certificado importado
       *[other] { $n } certificados importados
    }

encryption-without-an-email-address-an-authoritys = { $skipped ->
        [one] { $skipped } certificado sem endereço de e-mail (de uma autoridade) deixado de fora
       *[other] { $skipped } certificados sem endereço de e-mail (de uma autoridade) deixados de fora
    }

encryption-imported-and-left-out = { $imported }; { $left_out }

encryption-add = Adicionar

encryption-couldnt-be-added = Não foi possível adicionar { $path }.

encryption-added-revocation = { $n ->
        [one] { $n } lista de revogação adicionada
       *[other] { $n } listas de revogação adicionadas
    }

encryption-revocation-list-removed = Lista de revogação removida

encryption-certificate-removed = Certificado removido

encryption-fingerprint-of = Impressão digital de { $who }

encryption-your-fingerprint = Sua impressão digital

encryption-check-2 = Verificar { $who }

encryption-read-it-out-to-people-who = Leia-a para as pessoas que escrevem criptografado para você, ou deixe-as escanear o código, para que saibam que a chave que têm é a sua.

encryption-ask-them-for-their-fingerprint-in = Peça a impressão digital delas (pessoalmente, em uma ligação ou em qualquer lugar que não seja este e-mail) e compare. Se elas a colarem para você, cole abaixo.

encryption-fingerprint-2 = Impressão digital { $fingerprint }

encryption-qr-code-of-this-keys-fingerprint = Código QR da impressão digital desta chave

encryption-compare = Comparar

encryption-they-match-compared-in-person = Correspondem (comparadas pessoalmente)

encryption-no-certificates-yet = Nenhum certificado ainda.

encryption-expires-2 = { $who }, { $own ->
        [yes] seu certificado
       *[no] certificado
    }, expira em { $expires }

encryption-issued-by-expires = { $kind } · emitido por { $issuer } · expira em { $expires }

encryption-s-mime-certificates = Certificados S/MIME

encryption-standard-v4 = Padrão (v4)

encryption-modern-v6 = Moderna (v6)

encryption-post-quantum-keys-are-readable-by = Poucos apps de e-mail já conseguem ler chaves pós-quânticas.

encryption-post-quantum = Pós-quântica

encryption-cant-encrypt-to-it = Não dá para criptografar para ela: { $algorithm }

encryption-key-type = Tipo de chave:

encryption-modern-keys-arent-yet-readable-by = Muitos apps de e-mail ainda não conseguem ler chaves Modernas.

encryption-out-of-date-since-add-a = desatualizada desde { $d }: adicione uma mais nova

encryption-next-update = próxima atualização { $d }

encryption-your-certificate-2 = Seu certificado

encryption-certificate = Certificado

encryption-an-unnamed-issuer-2 = um emissor sem nome

encryption-you-already-have-a-key-for = Você já tem uma chave para { $email }.

encryption-no-key-with-that-fingerprint-was = Nenhuma chave com essa impressão digital foi encontrada.

encryption-the-key-found-couldnt-be-read = Não foi possível ler a chave encontrada.

encryption-you-already-have-a-key-for-2 = Você já tem uma chave para { $email } que você mesmo importou.

encryption-found-key-isnt-the-checked-one = A chave encontrada para { $email } não é a que você tem, que já foi verificada. Se a deles mudou, remova antes a antiga.

encryption-found-key-is-no-use = Não é possível criptografar para a chave encontrada de { $email }, então a que você tem permanece.

encryption-found-key-is-gnupgs = Poucos apps além do GnuPG leem a chave encontrada de { $email }, então a que você tem permanece.

encryption-from-autocrypt = Do Autocrypt

encryption-reset-autocrypt = Redefinir Autocrypt

encryption-reset-autocrypt-for = Redefinir o Autocrypt de alguém

encryption-reset-autocrypt-caption = Esquece o que os cabeçalhos Autocrypt dos e-mails da pessoa informaram ao Picacho: se ela prefere e-mails criptografados e uma chave que só o Autocrypt deu. Chaves que você importou, encontradas no domínio dela ou em um servidor de chaves, ou verificadas permanecem. A próxima mensagem dela recomeça do zero.

encryption-enter-an-email-address-to-reset = Informe o endereço de e-mail cujo estado do Autocrypt será redefinido.

encryption-autocrypt-reset = Autocrypt redefinido para { $email }

encryption-autocrypt-nothing-to-reset = O Autocrypt não havia aprendido nada sobre { $email }
