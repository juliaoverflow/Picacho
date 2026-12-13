# Picacho in Brazilian Portuguese: a translation of locales/en/plugins.ftl
# (see that file for each message's comments). Translated on Weblate:
# see docs/TRANSLATING.md.

plugins-title = Plugins
plugins-intro = Plugins adicionam uma aba ao lado da mensagem, selos às mensagens e botões à janela de escrita. Cada um roda isolado dos seus arquivos e apps, e recebe só o que pede abaixo.
plugins-none = Nenhum plugin ainda. Instale um a partir do arquivo .zip dele, ou coloque a pasta dele em { $path }.
plugins-none-phone = Nenhum plugin ainda. Instale um a partir do arquivo .zip dele.
plugins-install = Instalar plugin…
plugins-show-folder = Mostrar pasta
plugins-installed = { $name } foi instalado. Permita-o abaixo para usá-lo.
plugins-problems = Não instalados
plugins-cant-read = { $id }: { $why }
plugins-adds = Adiciona { $slots }.
plugins-adds-panel = uma aba ao lado das mensagens
plugins-adds-badges = selos nas mensagens
plugins-adds-buttons = { $count ->
        [one] um botão na janela de escrita
       *[other] { $count } botões na janela de escrita
    }
plugins-newer-manifest = Feito para um Picacho mais recente (versão de manifesto { $version }).
plugins-needs-newer-picacho = Precisa do Picacho { $version } ou posterior.
plugins-adds-rules = { $count ->
        [one] uma ação para regras
       *[other] { $count } ações para regras
    }
plugins-optional = Opcional
plugins-ask-title = Permitir mais ao { $name }?
plugins-ask-body = Ele pede para: { $asks }.
plugins-ask-allow = Permitir
plugins-version = Versão { $version }.
plugins-by = Por { $author }.
plugins-version-by = Versão { $version }, por { $author }.
plugins-changed = Foi atualizado ou pede mais desde que você o permitiu. Permita-o de novo para usá-lo.
plugins-permissions = Permissões
plugins-asks-nothing = Nada além do que ele adiciona.
plugins-sees-envelope = Ver de quem e para quem são as mensagens, seus assuntos e datas
plugins-reads-text = Ler o texto da mensagem que você abre
plugins-reads-draft = Ler o que você escreve quando toca nos botões dele
plugins-writes-mark = Marcar mensagens como lidas ou não lidas
plugins-writes-star = Marcar mensagens com estrela
plugins-writes-label = Adicionar marcadores às mensagens
plugins-writes-note = Acrescentar às notas das mensagens
plugins-writes-compose = Escrever na mensagem que você está compondo
plugins-connects-to = Conectar-se a { $hosts }
plugins-accounts = Contas que ele vê
plugins-settings = Configurações
plugins-edit-settings = Editar configurações
plugins-save = Salvar
plugins-cancel = Cancelar
plugins-settings-saved = Configurações salvas.
plugins-secret-saved = Salvo
plugins-not-set = Não definido
plugins-setting-too-long = Essa configuração é longa demais.
plugins-remove = Remover
plugins-remove-title = Remover { $name }?
plugins-remove-body = As configurações dele e o que ele salvou neste dispositivo também serão apagados.
plugins-panel-empty = Nada para mostrar nesta mensagem.
plugins-try-again = Tentar novamente
plugins-turned-off = Sua organização desativou os plugins.
plugins-not-installed = Nenhum plugin { $id } está instalado.
plugins-not-allowed = { $name } não está permitido neste dispositivo.
plugins-not-for-account = { $name } não tem permissão para ver os e-mails desta conta.
plugins-changed-while-read = { $name } mudou enquanto era lido. Tente novamente.
plugins-bad-answer = { $name } respondeu algo que o Picacho não consegue usar.
plugins-too-much-work = { $name } demorou demais e foi interrompido.
plugins-failed = { $name } parou com um erro.
plugins-not-a-package = Isso não é um pacote de plugin. Ele precisa de um plugin.json e um plugin.wasm.
plugins-package-too-large = Esse plugin é grande demais.
plugins-bad-manifest = O plugin.json dele não pode ser usado: { $why }
plugins-bad-module = O plugin.wasm dele não pode ser executado: { $why }
