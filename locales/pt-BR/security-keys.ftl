# Picacho in Brazilian Portuguese: a community translation of locales/en/security-keys.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

security-keys-no-reader = Nenhum leitor de smart card ou chave de segurança está conectado.

security-keys-no-pcsc-service = O serviço de smart card não está em execução (pcscd no Linux).

security-keys-no-card-in-reader = Não há cartão no leitor.

security-keys-pcsc-error = O serviço de smart card respondeu { $code }.

security-keys-no-pcsc-library = O serviço de smart card não está instalado ({ $error }). No Linux, instale o pcsc-lite e inicie o pcscd; em um Flatpak, o Picacho precisa de acesso a ele.

security-keys-not-on-this-device = Chaves de segurança por USB não estão disponíveis neste dispositivo.

security-keys-no-pinpad = Leitores com teclado de PIN próprio não são compatíveis.

security-keys-insert-the-card = Conecte a chave de segurança { $ident }.

security-keys-insert-the-token = Conecte a chave de segurança ou insira o smart card.

security-keys-enter-the-pin = Informe o PIN da chave de segurança.

security-keys-wrong-pin = { $tries ->
        [0] O PIN está errado, e a chave o bloqueou. Desbloqueie-o com o PUK ou o PIN de administrador.
        [one] O PIN está errado. Resta uma tentativa antes de a chave bloqueá-lo.
       *[other] O PIN está errado. Restam { $tries } tentativas antes de a chave bloqueá-lo.
    }

security-keys-the-card-refused-the-pin = A chave de segurança recusou o PIN. Desbloqueie-a novamente.

security-keys-the-token-refused-the-pin = O PIN está errado. Cada tentativa errada conta para o bloqueio dele.

security-keys-the-pin-is-blocked = O PIN está bloqueado. Desbloqueie-o com as ferramentas da própria chave.

security-keys-unlock-to-use = Desbloqueie a chave de segurança { $name } para usá-la.

security-keys-the-card-doesnt-sign = Esta chave de segurança não tem chave de assinatura.

security-keys-the-card-holds-another-key = A chave de segurança contém outra chave diferente da adicionada. Remova-a e adicione-a novamente.

security-keys-the-certificate-isnt-the-cards = Esse certificado não é das chaves desta chave de segurança.

security-keys-no-module-there = Não há módulo PKCS#11 em { $path }.

security-keys-module-wont-load = Não foi possível carregar o módulo PKCS#11: { $error }

security-keys-no-identity-on-the-token = A chave de segurança não contém certificado S/MIME de um endereço de e-mail com sua chave privada.

security-keys-the-key-isnt-on-the-token = A chave privada não está mais na chave de segurança.

security-keys-paste-the-certificate = O Picacho não encontrou o certificado desta chave (a chave pública dela) aqui, na URL da chave nem em keys.openpgp.org. Importe-o com Importar chaves (exportado do GnuPG ou do app da sua chave) e adicione a chave de segurança novamente.

security-keys-no-longer-added = Essa chave de segurança não está mais adicionada.

security-keys-title = Chaves de segurança

security-keys-none-yet = Nenhuma chave de segurança ainda. Suas chaves em uma YubiKey, Nitrokey ou smart card assinam e descriptografam lá, e nunca saem dela.

security-keys-pin = PIN

security-keys-pin-caption = O PIN da chave de segurança, para desbloqueá-la ou adicioná-la. Ele fica somente na memória, até ficar 30 minutos sem uso ou o Picacho ser bloqueado; PINs errados contam para o bloqueio da chave.

security-keys-pin-placeholder = PIN

security-keys-openpgp-cards = Cartões OpenPGP

security-keys-openpgp-cards-caption = YubiKey, Nitrokey, Gnuk e outros cartões OpenPGP, pelo serviço de smart card. O certificado da sua chave é encontrado aqui, na URL do cartão ou em keys.openpgp.org.

security-keys-find-cards = Encontrar chaves de segurança

security-keys-looking = Procurando…

security-keys-no-new-cards = Nenhum cartão OpenPGP que ainda não tenha sido adicionado está conectado.

security-keys-card-facts = { $ident } · { $tries ->
        [one] 1 tentativa de PIN restante
       *[other] { $tries } tentativas de PIN restantes
    }

security-keys-add = Adicionar

security-keys-added = { $name } foi adicionada

security-keys-pkcs11 = Tokens PKCS#11 (S/MIME)

security-keys-pkcs11-caption = Um módulo PKCS#11, como o do OpenSC ou o ykcs11 da Yubico, acessa os certificados S/MIME de um smart card ou do PIV de uma YubiKey.

security-keys-pkcs11-found = Um módulo PKCS#11, como o do OpenSC ou o ykcs11 da Yubico, acessa os certificados S/MIME de um smart card ou do PIV de uma YubiKey. Encontrados aqui: { $modules }

security-keys-module-placeholder = Caminho do módulo PKCS#11

security-keys-add-from-token = Adicionar certificados

security-keys-certificates-added = { $count ->
        [one] 1 certificado foi adicionado
       *[other] { $count } certificados foram adicionados
    }

security-keys-kind-openpgp = Cartão OpenPGP

security-keys-kind-smime = Token S/MIME

security-keys-locked = Bloqueada

security-keys-unlocked = Desbloqueada

security-keys-unlock = Desbloquear

security-keys-unlock-named = Desbloquear { $name }

security-keys-lock = Bloquear

security-keys-remove = Remover

security-keys-message-needs-key = Esta mensagem está criptografada para a sua chave de segurança. Informe o PIN dela para lê-la.

security-keys-on-key = Em { $name }

security-keys-piv-pin-length = Um PIN de PIV tem de 6 a 8 caracteres. Ele não foi enviado, então nenhuma tentativa foi gasta.

security-keys-piv-card-refused = O cartão PIV recusou a operação ({ $code }).

security-keys-piv-unsupported-key = A chave do cartão PIV é de um tipo que o S/MIME não pode usar aqui (RSA de 1024 a 4096 bits, ou EC P-256 ou P-384).

security-keys-piv-yubikey = YubiKey { $serial }

security-keys-piv-card = Cartão PIV { $serial }

security-keys-already-added = Os certificados das chaves de segurança conectadas já foram adicionados. Para adicionar outra chave, conecte-a.

security-keys-no-answer = A chave de segurança parou de responder.

security-keys-connection-lost = A conexão com a chave de segurança caiu. Conecte-a de novo.

security-keys-reader-error = O leitor de cartões informou um erro ({ $code }).

security-keys-reader-unsupported = Este leitor de cartões não é compatível. Chaves de segurança como YubiKey ou Nitrokey são.

security-keys-busy = A chave de segurança está ocupada. Tente de novo.

security-keys-cancelled = Cancelado.

security-keys-hold-to-device = Aproxime a chave de segurança do topo do iPhone.

security-keys-none-found = Nenhuma chave de segurança encontrada. Aproxime-a do celular ou conecte-a e tente de novo.

security-keys-none-found-nfc-off = Nenhuma chave de segurança encontrada. Conecte-a, ou ative o NFC e aproxime-a do celular.

security-keys-waiting-hold = Encoste a chave de segurança na parte de trás do celular, ou conecte-a.

security-keys-waiting-plug-in = Conecte sua chave de segurança.

security-keys-cancel = Cancelar

security-keys-openpgp-cards-caption-phone = YubiKey, Nitrokey e outros cartões OpenPGP, conectados ou aproximados do celular. O certificado da sua chave é procurado aqui, na URL do cartão ou em keys.openpgp.org.

security-keys-piv = Certificados S/MIME (PIV)

security-keys-piv-caption-phone = Certificados S/MIME no PIV de uma YubiKey ou outro cartão PIV, conectado ou aproximado do celular.

security-keys-read-with-key = Ler com a chave de segurança

security-keys-message-needs-tap = Esta mensagem está criptografada para a sua chave de segurança. Conecte-a ou aproxime-a do celular para lê-la.
