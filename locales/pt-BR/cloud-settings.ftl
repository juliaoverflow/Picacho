# Picacho in Brazilian Portuguese: a community translation of locales/en/cloud-settings.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

cloud-settings-explained = Anexos grandes demais para o seu servidor de saída são enviados para cá e mandados como links: para o Nextcloud, uma pasta WebDAV, o Google Drive, OneDrive, Proton Drive ou Tuta Drive de uma conta de e-mail, o Dropbox, um bucket compatível com S3 ou o iCloud Drive. Mensagens criptografadas nunca são compartilhadas assim.

cloud-settings-kind = Armazenamento

cloud-settings-server-address = Endereço do servidor

cloud-settings-folder-address = Endereço da pasta

cloud-settings-user-name = Nome de usuário

cloud-settings-app-password = Senha de app

cloud-settings-password-kept = Guardada no chaveiro; digite uma nova para alterá-la

cloud-settings-folder = Pasta

cloud-settings-folder-caption = Onde os arquivos ficam, os de cada mensagem em uma pasta própria

cloud-settings-public-address = Endereço público

cloud-settings-public-address-caption = O endereço web em que os arquivos da pasta são vistos, se não for o endereço WebDAV deles

cloud-settings-links-expire = Os links deixam de funcionar após

cloud-settings-never = Nunca

cloud-settings-days = { $days } dias

cloud-settings-in-use = Arquivos grandes são compartilhados a partir de { $host }.

cloud-settings-not-set-up = Não configurado: anexos grandes são enviados por e-mail.

cloud-settings-check = Verificar

cloud-settings-checking = Verificando…

cloud-settings-connected = Conectado.

cloud-settings-remove = Remover

cloud-settings-save = Salvar

cloud-settings-saved = Armazenamento na nuvem salvo

cloud-settings-needs-address-and-user = Informe o endereço do armazenamento e seu nome de usuário.

cloud-settings-account = Conta

cloud-settings-account-caption = O armazenamento próprio dela, acessado com o login da conta. O Picacho só recebe acesso aos arquivos que ele coloca lá.

cloud-settings-no-google-account = Adicione uma conta Gmail conectada com o Google para usar o Drive dela.

cloud-settings-no-graph-account = Adicione uma conta Outlook usando o Microsoft Graph para usar o OneDrive dela.

cloud-settings-choose-an-account = Escolha a conta cujo armazenamento será usado.

cloud-settings-connect = Conectar

cloud-settings-connecting = Aguardando o login no navegador…

cloud-settings-in-use-elsewhere = { $host } está configurado em um dispositivo Apple: aqui, anexos grandes são enviados por e-mail.

cloud-settings-needs-password = Informe a senha ou chave secreta: a que estava guardada era a do Dropbox.

cloud-settings-needs-endpoint-and-key = Informe o endpoint do armazenamento e seu ID de chave de acesso.

cloud-settings-endpoint = Endpoint

cloud-settings-endpoint-caption = Como s3.eu-west-1.amazonaws.com, <account>.r2.cloudflarestorage.com ou s3.us-west-004.backblazeb2.com

cloud-settings-bucket = Bucket

cloud-settings-region = Região

cloud-settings-region-placeholder = Deduzida do endpoint

cloud-settings-region-caption = Deixe vazio para AWS e Cloudflare R2; senão, como o serviço a chama (us-east-1 quando não houver)

cloud-settings-access-key = ID da chave de acesso

cloud-settings-secret-key = Chave de acesso secreta

cloud-settings-s3-public-address-caption = Onde os arquivos do bucket são vistos publicamente (um bucket público ou uma CDN), para links que não expiram; vazio para links assinados

cloud-settings-s3-links-expire-caption = Links assinados funcionam por no máximo 7 dias; com um endereço público, eles não expiram.

cloud-settings-dropbox-caption = Os arquivos vão para a pasta do Picacho no seu Dropbox, cada um com um link que qualquer pessoa que o tenha pode ver.

cloud-settings-dropbox-connected = Conectado como { $account }. Conecte novamente para usar outra conta.

cloud-settings-dropbox-not-connected = Não conectado: Conectar abre o Dropbox no seu navegador.

cloud-settings-dropbox-not-registered = Esta versão do Picacho não tem chave de app do Dropbox (Ajustes → Desenvolvedor → Configuração).

cloud-settings-dropbox-links-expire-caption = Links que expiram exigem um plano pago do Dropbox; caso contrário, eles não expiram.

cloud-settings-icloud-explained = Os arquivos são colocados na pasta do Picacho no iCloud Drive, e o iCloud cria um link do qual qualquer pessoa pode baixar uma cópia depois que eles forem enviados. O iCloud decide por quanto tempo os links funcionam.

cloud-settings-no-proton-account = Adicione uma conta Proton (conectada diretamente ao Proton, não pelo Bridge) para usar o Proton Drive dela.

cloud-settings-proton-account-caption = O Proton Drive da própria conta, com o login dela. Os arquivos são criptografados neste dispositivo antes de serem enviados; os links levam a senha depois do #.

cloud-settings-not-allowed = { $host } está configurado, mas sua organização não permite: anexos grandes são enviados por e-mail.

cloud-settings-turned-off-by-organization = Sua organização não permite compartilhar anexos grandes a partir de armazenamento na nuvem.

cloud-settings-limited-by-organization = Sua organização permite apenas os armazenamentos listados aqui.

cloud-settings-no-tuta-account = Adicione uma conta Tuta para usar o Tuta Drive dela.

cloud-settings-tuta-account-caption = O próprio Tuta Drive, pelo login da conta. Os arquivos são criptografados neste dispositivo antes do envio; os links levam a chave depois do #.

cloud-settings-link-password-on = Os links pedem uma senha

cloud-settings-link-password-on-caption = Passe a senha aos destinatários por outro meio. Desligado: qualquer pessoa com o link pode abrir o arquivo.

cloud-settings-link-password = Senha do link

cloud-settings-needs-link-password = Digite uma senha para os links.

cloud-settings-links = Links enviados

cloud-settings-links-caption = Copie, altere ou encerre os links para arquivos que você enviou do Tuta Drive.

cloud-settings-links-show = Mostrar

cloud-settings-links-refresh = Atualizar

cloud-settings-links-loading = Carregando…

cloud-settings-links-none = Nenhum link enviado ainda.

cloud-settings-links-more = { $count ->
        [one] { $count } link mais antigo não é mostrado.
       *[other] { $count } links mais antigos não são mostrados.
    }

cloud-settings-link-sent = Enviado em { $date }

cloud-settings-link-ends = Expira em { $date }

cloud-settings-link-no-end = Não expira

cloud-settings-link-protected = Pede a senha

cloud-settings-link-copy = Copiar link

cloud-settings-link-copied = Link copiado

cloud-settings-link-new-end = Para de funcionar após

cloud-settings-link-add-password = Adicionar senha

cloud-settings-link-remove-password = Remover senha

cloud-settings-link-password-title = Alterar o link?

cloud-settings-link-password-body = { $name } ganha um novo link e o antigo para de funcionar. O Picacho copia o novo link para você enviar.

cloud-settings-link-new-copied = Novo link copiado. O antigo não funciona mais.

cloud-settings-link-changed = Link alterado

cloud-settings-link-stop = Parar de compartilhar

cloud-settings-link-stop-title = Parar de compartilhar { $name }?

cloud-settings-link-stop-body = O link para de funcionar. O arquivo continua no Tuta Drive.

cloud-settings-link-stopped = Link encerrado
