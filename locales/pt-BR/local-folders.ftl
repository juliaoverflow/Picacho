# Picacho in Brazilian Portuguese: a community translation of locales/en/local-folders.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

local-folders-enter-a-name = Informe um nome de pasta.

local-folders-name-too-long = O nome de uma pasta pode ter no máximo { $max } bytes.

local-folders-name-characters = O nome de uma pasta não pode conter / \ : * ? " < > | nem caracteres de controle.

local-folders-name-dots = O nome de uma pasta não pode começar nem terminar com ponto.

local-folders-name-reserved = “{ $name }” é um nome que este computador reserva para si; escolha outro.

local-folders-too-deep = As pastas podem ser aninhadas em no máximo { $max } níveis.

local-folders-folder-exists = Já existe uma pasta chamada “{ $name }” aqui.

local-folders-folder-missing = A pasta local { $path } não existe mais.

local-folders-cant-move-into-itself = Uma pasta não pode ser movida para dentro de si mesma nem de uma de suas próprias pastas.

local-folders-already-there = Estas mensagens já estão nesta pasta.

local-folders-cant-remove-from-mailbox = Os e-mails desta caixa de correio podem ser arquivados, mas não removidos do servidor: as mensagens dela ficam em outras pastas.

local-folders-message-missing = Esta mensagem não está mais na pasta local dela.

local-folders-message-too-large = Esta mensagem é grande demais para abrir.

local-folders-couldnt-write = Não foi possível gravar em { $path }.

local-folders-couldnt-delete = Não foi possível excluir { $path }.

local-folders-location-unavailable = O local das Pastas locais, { $path }, não está disponível. Conecte o disco dele ou escolha outro local.

local-folders-location-not-absolute = Escolha uma pasta pelo caminho completo.

local-folders-location-not-a-folder = Isso não é uma pasta.

local-folders-location-overlaps = As Pastas locais não podem ficar ali: escolha uma pasta fora dos dados do Picacho, e não um disco inteiro.

local-folders-location-not-empty = Escolha uma pasta vazia, ou que contenha apenas pastas Maildir: as Pastas locais tratam toda pasta nela como e-mail.

local-folders-title = Pastas locais

local-folders-more = Mais

local-folders-search = Buscar remetentes, destinatários e assuntos

local-folders-folder-name = Nome da pasta

local-folders-new-folder = Nova pasta local…

local-folders-new-folder-inside = Nova pasta dentro…

local-folders-move-folder = Mover pasta para…

local-folders-to-the-top = Para o topo

local-folders-show-in-files = Mostrar no gerenciador de arquivos

local-folders-change-location = Alterar local…

local-folders-default-location = Manter na pasta de dados do Picacho

local-folders-choose = Escolher

local-folders-location-set = As Pastas locais agora ficam em { $path }.

local-folders-none = Nenhuma pasta local ainda. Crie uma para guardar e-mails neste computador, à parte de qualquer conta.

local-folders-intro = Escolha uma pasta. Os e-mails guardados aqui não pertencem a nenhuma conta: arquive uma caixa de correio aqui pelo menu dela, ou copie mensagens para cá a partir delas.

local-folders-all-folders = Todas as pastas

local-folders-folder-actions = Ações da pasta

local-folders-message-actions = Ações da mensagem

local-folders-close-preview = Fechar pré-visualização

local-folders-count = { $count ->
        [one] { $shown } mensagem
       *[other] { $shown } mensagens
    }

local-folders-picked = { $count ->
        [one] { $shown } selecionada
       *[other] { $shown } selecionadas
    }

local-folders-none-match = Nenhuma mensagem corresponde à busca.

local-folders-folder-empty = Esta pasta está vazia.

local-folders-unknown-sender = Remetente desconhecido

local-folders-from = De

local-folders-to = Para

local-folders-cc = Cc

local-folders-date = Data

local-folders-move = Mover para…

local-folders-restore = Mover para a conta…

local-folders-stop = Parar

local-folders-stopped = interrompido antes do restante

local-folders-busy = Aguarde até que isto termine: { $job }

local-folders-save-file = Salvar como arquivo…

local-folders-saved-file = { $path } salvo

local-folders-copy-to-local = { $count ->
        [one] Copiar para a pasta local…
       *[other] Copiar para a pasta local…
    }

local-folders-move-to-local = { $count ->
        [one] Mover para a pasta local…
       *[other] Mover para a pasta local…
    }

local-folders-move-to-folder = { $count ->
        [one] Mover para a pasta…
       *[other] Mover selecionadas para a pasta…
    }

local-folders-copy-to-folder = { $count ->
        [one] Copiar para a pasta…
       *[other] Copiar selecionadas para a pasta…
    }

local-folders-copy-to-account = { $count ->
        [one] Copiar para a conta…
       *[other] Copiar selecionadas para a conta…
    }

local-folders-move-to-account = { $count ->
        [one] Mover para a conta…
       *[other] Mover selecionadas para a conta…
    }

local-folders-archive-mailbox = Arquivar nas Pastas locais…

local-folders-new-named = Nova pasta { $folder }

local-folders-new-folder-title = Nova pasta local

local-folders-rename-title = Renomear pasta local

local-folders-create = Criar

local-folders-new-at-top = Uma pasta no topo das Pastas locais.

local-folders-new-inside = Uma pasta dentro de { $folder }.

local-folders-new-for-messages = { $count ->
        [one] Uma pasta para esta mensagem, no topo das Pastas locais.
       *[other] Uma pasta para estas { $shown } mensagens, no topo das Pastas locais.
    }

local-folders-rename-caption = Um novo nome para { $folder }.

local-folders-delete-folder-body = { $count ->
        [one] { $folder }, a mensagem { $shown } dela e as pastas dentro dela são excluídas deste computador permanentemente.
       *[other] { $folder }, as { $shown } mensagens dela e as pastas dentro dela são excluídas deste computador permanentemente.
    }

local-folders-delete-body = { $count ->
        [one] Esta mensagem é excluída deste computador permanentemente. Ela não fica guardada em nenhum outro lugar, a menos que você a tenha copiado.
       *[other] Estas { $shown } mensagens são excluídas deste computador permanentemente. Elas não ficam guardadas em nenhum outro lugar, a menos que você as tenha copiado.
    }

local-folders-move-title = Mover para pasta local

local-folders-move-body = { $count ->
        [one] Esta mensagem é salva em { $folder } neste computador e depois excluída do servidor dela (no Gmail, movida para a lixeira).
       *[other] Estas { $shown } mensagens são salvas em { $folder } neste computador e depois excluídas dos servidores delas (no Gmail, movidas para a lixeira).
    }

local-folders-move-confirm = Mover

local-folders-archive-title = Arquivar nas Pastas locais

local-folders-archive-intro = Salva { $mailbox } de { $account } neste computador, cada mensagem exatamente como foi entregue, em uma pasta local que não pertence a nenhuma conta.

local-folders-into = Em

local-folders-which = Mensagens

local-folders-all-mail = Todas

local-folders-older-than = { $days ->
        [30] Com mais de um mês
        [90] Com mais de 3 meses
        [365] Com mais de um ano
        [730] Com mais de 2 anos
       *[other] Com mais de { $days } dias
    }

local-folders-remove-from-server = Remover do servidor

local-folders-remove-caption = Cada mensagem é excluída do servidor depois de salva aqui (no Gmail, movida para a lixeira). Mensagens que já estão na pasta contam como salvas.

local-folders-archive-whole = A caixa de correio inteira é listada primeiro no servidor, então e-mails ainda não baixados para este computador também são arquivados.

local-folders-archive = Arquivar

local-folders-archive-and-remove = Arquivar e remover

local-folders-copying = { $count ->
        [one] Copiando { $shown } mensagem para { $place }…
       *[other] Copiando { $shown } mensagens para { $place }…
    }

local-folders-moving = { $count ->
        [one] Movendo { $shown } mensagem para { $place }…
       *[other] Movendo { $shown } mensagens para { $place }…
    }

local-folders-archiving = Arquivando em { $place }…

local-folders-archiving-removing = Arquivando em { $place } e removendo do servidor…

local-folders-importing = Importando para { $place }…

local-folders-restoring = { $count ->
        [one] Movendo { $shown } mensagem para { $place }…
       *[other] Movendo { $shown } mensagens para { $place }…
    }

local-folders-copied-to = { $count ->
        [one] { $shown } mensagem copiada para { $place }
       *[other] { $shown } mensagens copiadas para { $place }
    }

local-folders-moved-to = { $count ->
        [one] { $shown } mensagem movida para { $place }
       *[other] { $shown } mensagens movidas para { $place }
    }

local-folders-restored-to = { $count ->
        [one] { $shown } mensagem adicionada a { $place }
       *[other] { $shown } mensagens adicionadas a { $place }
    }

local-folders-imported-into = { $count ->
        [one] { $shown } mensagem importada para { $place }
       *[other] { $shown } mensagens importadas para { $place }
    }

local-folders-exported = { $count ->
        [one] { $shown } mensagem exportada
       *[other] { $shown } mensagens exportadas
    }

local-folders-already-kept = { $count ->
        [one] { $shown } já estava lá
       *[other] { $shown } já estavam lá
    }

local-folders-deleted = { $count ->
        [one] { $shown } mensagem excluída
       *[other] { $shown } mensagens excluídas
    }

local-folders-deleted-folder = { $count ->
        [one] { $folder } e { $shown } mensagem excluídas
       *[other] { $folder } e { $shown } mensagens excluídas
    }

local-folders-key-missing = A chave das Pastas locais não está no chaveiro deste computador, então as mensagens criptografadas dela não podem ser abertas.

local-folders-key-not-saved = Não foi possível guardar a chave das Pastas locais no chaveiro, então nada foi criptografado.

local-folders-other-key = Esta mensagem foi criptografada em outro computador ou perfil, com uma chave que este não tem.

local-folders-converting = Aplicando às Pastas locais a criptografia do banco de dados…

local-folders-converted = As Pastas locais agora seguem a criptografia do banco de dados.

local-folders-trash-stays = A lixeira das Pastas locais não pode ser renomeada, movida nem excluída; esvazie-a.

local-folders-empty-trash-body = Tudo na lixeira das Pastas locais é excluído deste computador permanentemente.

local-folders-emptied = { $count ->
        [one] Lixeira esvaziada: { $shown } mensagem excluída
       *[other] Lixeira esvaziada: { $shown } mensagens excluídas
    }

local-folders-to-trash-menu = { $count ->
        [one] Mover para a lixeira
       *[other] Mover selecionadas para a lixeira
    }

local-folders-to-trash = { $count ->
        [one] { $shown } mensagem movida para a lixeira
       *[other] { $shown } mensagens movidas para a lixeira
    }

local-folders-folder-to-trash-menu = Mover pasta para a lixeira

local-folders-delete-folder-for-good = Excluir pasta permanentemente…

local-folders-folder-to-trash = { $count ->
        [one] { $folder } e a mensagem { $shown } dela movidas para a lixeira
       *[other] { $folder } e as { $shown } mensagens dela movidas para a lixeira
    }

local-folders-unlisted = { $count ->
        [one] { $shown } mensagem no servidor não pôde ser listada e foi deixada lá
       *[other] { $shown } mensagens no servidor não puderam ser listadas e foram deixadas lá
    }

local-folders-offline = não foi possível acessar o servidor, então somente os e-mails deste computador foram arquivados

local-folders-show-html = Mostrar formatação

local-folders-plain-text = Texto simples

local-folders-load-remote = Carregar conteúdo remoto

local-folders-save-attachment = Salvar { $name }

local-folders-synced = Mantidas em sincronia por outro app (mbsync, offlineimap)

local-folders-synced-on = Os arquivos das Pastas locais permanecem em texto simples para o app que as sincroniza, e as alterações que ele faz aparecem aqui conforme acontecem.

local-folders-synced-off = Os arquivos das Pastas locais voltam a ser criptografados enquanto os dados do Picacho forem.

local-folders-synced-needs-location = Apenas um local que você escolheu pode ser mantido em sincronia por outro app.

local-folders-layout-nested = Pastas dentro de pastas (“Verbatim” do mbsync)

local-folders-layout-maildir-plus = Maildir++: Caixa de entrada no topo, .Pasta.Subpasta

local-folders-layout-flat = Plano: Pasta.Subpasta (offlineimap)

local-folders-name-dots-flat = Nomes de pastas não podem ter ponto aqui: este local separa as pastas com pontos.

local-folders-inbox-is-the-root = Em um local Maildir++, a caixa de entrada é o próprio local: ela não tem pastas dentro e nenhuma outra pasta pode se chamar INBOX.

local-folders-synced-zero-access = A criptografia própria desta mensagem não pode ser mantida em uma pasta que outro app sincroniza: ela chegaria legível ao servidor desse app.
