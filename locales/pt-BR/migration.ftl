# Picacho in Brazilian Portuguese: a community translation of locales/en/migration.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-backup-exported = { $accounts ->
        [one] 1 conta
       *[other] { $accounts } contas
    } e { $settings ->
        [one] 1 ajuste
       *[other] { $settings } ajustes
    } com backup feito.
manage-backup-imported = { $accounts ->
        [one] 1 conta
       *[other] { $accounts } contas
    } e { $settings ->
        [one] 1 ajuste
       *[other] { $settings } ajustes
    } restaurados.
manage-backup-with-credentials = { $count ->
        [one] 1 senha ou chave foi junto.
       *[other] { $count } senhas e chaves foram junto.
    }
manage-backup-accounts-kept = { $count ->
        [one] 1 conta já estava aqui e foi deixada como estava.
       *[other] { $count } contas já estavam aqui e foram deixadas como estavam.
    }
manage-backup-damaged = Este backup está danificado ou incompleto.
manage-backup-unsealed-credentials = Este backup contém senhas e chaves sem uma senha de proteção, o que o Picacho nunca grava; ele não foi lido.
manage-backup-credentials-need-passphrase = Um backup com senhas exige uma senha de proteção.
manage-backup-passphrase-too-short = A senha de proteção precisa ter pelo menos { $min } caracteres.
manage-backup-couldnt-seal = Não foi possível criptografar o backup.
manage-backup-too-large = Este arquivo é grande demais para ser um backup do Picacho.
manage-backup-not-one = Isto não é um backup do Picacho.
manage-backup-newer-version = Este backup foi feito por um Picacho mais novo ({ $version }). Atualize o Picacho para restaurá-lo.
manage-backup-needs-passphrase = Este backup está criptografado. Digite a senha de proteção dele.
manage-backup-wrong-passphrase = Essa senha de proteção não abre este backup.

manage-importers-files = Arquivos de e-mail
manage-importers-ost-unsupported = Os arquivos offline do Outlook (.ost) não podem ser lidos. Exporte os e-mails para um arquivo PST pelo Outlook (Arquivo › Abrir e Exportar › Importar/Exportar) e importe esse arquivo.
manage-importers-nothing-found = Nenhum e-mail, conta, lista de contatos ou agenda foi encontrado em { $path }.
manage-importers-no-folder = Não foi possível criar no servidor a pasta para os e-mails importados.
manage-importers-imported-mail = { $count ->
        [one] 1 mensagem importada
       *[other] { $count } mensagens importadas
    } de { $mailboxes ->
        [one] 1 caixa de correio
       *[other] { $mailboxes } caixas de correio
    }.
manage-importers-skipped = { $count ->
        [one] 1 mensagem foi deixada de fora.
       *[other] { $count } mensagens foram deixadas de fora.
    }
manage-importers-failed = Algumas não puderam ser importadas: { $error }
manage-importers-in-local-folders = Elas estão nas Pastas locais, em “{ $folder }”.
manage-importers-already = { $count ->
        [one] 1 mensagem já estava lá e não foi importada de novo.
       *[other] { $count } mensagens já estavam lá e não foram importadas de novo.
    }
manage-importers-marked-deleted = { $count ->
        [one] 1 mensagem marcada como excluída no outro app foi mantida.
       *[other] { $count } mensagens marcadas como excluídas no outro app foram mantidas.
    }
manage-importers-personal-address-book = Lista de endereços pessoal
manage-importers-collected-addresses = Endereços coletados
manage-importers-apple-full-disk-access = Não foi possível ler a pasta do Apple Mail. Para importar dela, permita o Acesso total ao disco para o Picacho em Ajustes do Sistema › Privacidade e segurança e procure novamente.
manage-importers-on-my-mac = No meu Mac
manage-importers-apple-account = Conta { $n }
manage-importers-apple-contacts = Contatos
manage-importers-pst-unreadable = Não foi possível ler este arquivo como um Arquivo de Dados do Outlook (PST): { $error }
manage-importers-pst-folder-gone = Essa pasta não está mais no Arquivo de Dados do Outlook.
manage-importers-archive-unreadable = Não foi possível ler este arquivo compactado: { $error }
manage-importers-archive-encrypted = Este arquivo compactado está criptografado com uma senha, que o Picacho não consegue abrir. Descompacte-o primeiro com a senha e escolha a pasta que ele criou.
manage-importers-archive-entry-gone = Esse arquivo não está mais no arquivo compactado.
manage-importers-archive-entry-too-large = Um arquivo no arquivo compactado é grande demais para importar.
manage-importers-olm-unreadable = Não foi possível ler este arquivo como um arquivo do Outlook para Mac (.olm): { $error }
manage-importers-olm-on-my-computer = No meu computador
manage-importers-evolution-on-this-computer = Neste computador
manage-importers-evolution-personal = Pessoal
manage-importers-evolution-old-address-book = As listas de endereços do Evolution são de uma versão anterior à 3.8, cujos arquivos não podem ser lidos. Exporte-as como arquivos vCard pelo Evolution (Arquivo › Salvar lista de endereços como vCard) e importe-os em Contatos.
manage-importers-kmail-local-folders = Pastas locais
manage-importers-kmail-akonadi = O KMail guarda os e-mails das contas IMAP no banco de dados do Akonadi, que não é lido: eles voltam do servidor depois que a conta for configurada aqui.
manage-importers-takeout-gmail = Gmail
manage-importers-takeout-tasks = Tarefas
manage-importers-takeout-unreadable = Não foi possível ler esta caixa de correio do Google Takeout: { $error }
manage-importers-thunderbird-calendar = Agenda
manage-importers-thunderbird-calendar-old = Esta agenda do Thunderbird é de uma versão anterior ao Thunderbird 3, cujas agendas não podem ser lidas. Abra-a primeiro em um Thunderbird mais novo, ou exporte-a como um arquivo .ics e importe-o na agenda.
manage-importers-thunderbird-keys-unreadable = Não foi possível ler as chaves OpenPGP do Thunderbird.
manage-importers-thunderbird-primary-password = As chaves do Thunderbird estão protegidas pela Senha principal dele. Digite-a e importe as chaves novamente.
manage-importers-imported-calendars = { $events ->
        [one] 1 evento importado
       *[other] { $events } eventos importados
    } e { $tasks ->
        [one] 1 tarefa
       *[other] { $tasks } tarefas
    }.
manage-importers-calendar-already = { $count ->
        [one] 1 já estava na agenda e foi deixado como estava.
       *[other] { $count } já estavam na agenda e foram deixados como estavam.
    }
manage-importers-calendar-left-out = { $count ->
        [one] 1 item não pôde ser lido e foi deixado de fora.
       *[other] { $count } itens não puderam ser lidos e foram deixados de fora.
    }
manage-importers-calendar-failed = { $count ->
        [one] A agenda não aceitou 1 item.
       *[other] A agenda não aceitou { $count } itens.
    }
manage-importers-imported-rules = { $count ->
        [one] 1 regra adicionada.
       *[other] { $count } regras adicionadas.
    }
manage-importers-rules-already = { $count ->
        [one] 1 já estava lá.
       *[other] { $count } já estavam lá.
    }
manage-importers-rules-waiting = { $count ->
        [one] 1 é de uma conta que ainda não foi configurada: configure-a e importe os filtros novamente.
       *[other] { $count } são de contas que ainda não foram configuradas: configure-as e importe os filtros novamente.
    }
manage-importers-rules-left-out = { $count ->
        [one] 1 filtro testa ou faz algo que as regras não conseguem e foi deixado de fora.
       *[other] { $count } filtros testam ou fazem algo que as regras não conseguem e foram deixados de fora.
    }

manage-settings-sync-no-account = Essa conta não está mais no Picacho.
manage-settings-sync-account-cant = Os ajustes não podem ser guardados no servidor de { $email }: escolha uma conta que não seja POP3.
manage-settings-sync-choose-account-first = Escolha primeiro a conta pela qual os ajustes são sincronizados.
manage-settings-sync-needs-passphrase = Os ajustes sincronizados estão criptografados. Informe a senha de sincronização que você definiu no seu outro computador para sincronizá-los aqui.
manage-settings-sync-wrong-passphrase = Os ajustes sincronizados estão criptografados com outra senha: ela pode ter sido alterada em outro computador. Informe-a aqui para continuar sincronizando.
manage-settings-sync-damaged = Não foi possível descriptografar os ajustes sincronizados no servidor: eles foram alterados lá. Nada foi baixado nem sobrescrito.
manage-settings-sync-passphrase-too-short = A senha de sincronização precisa ter pelo menos { $min } caracteres.
manage-settings-sync-passphrase-too-long = Essa senha de sincronização é longa demais.
manage-settings-sync-couldnt-seal = Não foi possível criptografar os ajustes sincronizados.
manage-shared-list-too-long = O que o Picacho guarda no servidor é longo demais para ser lido.
manage-shared-list-unreadable = Não foi possível ler o que o Picacho guarda no servidor; pode ser de uma versão mais nova do Picacho.
manage-shared-remove-old-notes = remover notas de que não precisa mais

manage-maildir-bad-reference = Uma mensagem salva cita um arquivo fora da pasta Maildir do Picacho.
manage-maildir-file-missing = O arquivo de mensagem { $path } está ausente.
manage-maildir-couldnt-write = Não foi possível gravar um arquivo de mensagem em { $path }.
manage-maildir-not-while-encrypted = O armazenamento Maildir guarda as mensagens como arquivos legíveis, então não está disponível enquanto o banco de dados estiver criptografado.

migration-profiles = Perfis
migration-profiles-caption = Cada perfil mantém suas próprias contas, ajustes e e-mails neste computador, e abre como um Picacho próprio. O Picacho também pode ser iniciado com o nome de um perfil: picacho --profile Trabalho.
migration-profile-name = Nome do perfil
migration-profile-made = Perfil “{ $name }” criado.
migration-profile-opening = Abrindo “{ $name }”…
migration-profile-is-this-one = Este é o perfil aberto agora. Abra outro perfil para remover este.
migration-this-profile = { $name } (este)
migration-open = Abrir
migration-save-name = Salvar nome
migration-add-existing = Adicionar uma pasta…
migration-cancel = Cancelar
migration-ask-caption = Mostra o Gerenciador de perfis antes de o Picacho abrir. Iniciar o Picacho com -P o mostra uma vez.

migration-backup = Backup
migration-backup-caption = Um backup contém seus ajustes, regras, assinaturas, contatos e agendas guardados aqui, e suas contas, para que outro computador ou perfil possa começar de onde este está. Os e-mails não estão nele: eles voltam dos seus servidores.
migration-passphrase = Senha de proteção
migration-passphrase-caption = Criptografa o backup. É necessária para restaurá-lo, então guarde-a em segurança.
migration-include-credentials = Incluir senhas e chaves
migration-include-credentials-caption = As senhas e logins das suas contas, chaves OpenPGP e S/MIME, e senhas de agendas e listas de contatos, para que nada precise de novo login. Exige uma senha de proteção.
migration-export = Fazer backup…
migration-restore = Restaurar…
migration-restore-from = Restaurar { $name }
migration-restore-caption = As contas que já estão aqui são mantidas como estão; os ajustes do backup substituem estes.
migration-restore-settings = Ajustes, regras e listas
migration-restore-accounts = Contas
migration-restore-credentials = Senhas e chaves
migration-restore-now = Restaurar
migration-working = Trabalhando…

migration-other-apps = Importar de outro app
migration-other-apps-caption = Traz contas, e-mails guardados neste computador, listas de contatos, agendas e tarefas do Thunderbird, Apple Mail, Outlook (arquivos PST), Outlook para Mac (arquivos .olm), Evolution e KMail, e-mails, contatos, agendas e tarefas de um download do Google Takeout, e os filtros do Thunderbird, Evolution e KMail e as chaves OpenPGP do Thunderbird. Nada no outro app é alterado.
migration-scan = Procurar apps de e-mail
migration-looking = Procurando…
migration-choose = Escolher uma pasta ou arquivo…
migration-nothing-found = Nenhum perfil do Thunderbird, Apple Mail, Outlook, Evolution ou KMail foi encontrado. Em vez disso, escolha uma pasta de perfil, um arquivo PST ou .olm, um download do Google Takeout ou arquivos de e-mail para importar.
migration-set-up = Configurar…
migration-account-added = Adicionada
migration-mailboxes = Caixas de correio guardadas neste computador
migration-mailboxes-caption = Cada uma vai para a pasta de mesmo nome no servidor (Caixa de entrada, Enviados, Lixeira e similares nas próprias), as demais dentro de “Imported”.
migration-mailboxes-local-caption = Cada uma vai para uma pasta de mesmo nome dentro de “Imported” nas Pastas locais, mantida na mesma árvore do outro app.
migration-messages = { $count ->
        [one] 1 mensagem
       *[other] { $count } mensagens
    }
migration-size = { $size } MB
migration-toggle-all = Selecionar tudo ou nada
migration-into = Em
migration-into-caption = Onde os e-mails importados são guardados: o servidor de uma conta, ou as Pastas locais neste computador, que não pertencem a nenhuma conta.
migration-into-local-folders = Pastas locais
migration-import-mail = Importar e-mails
migration-importing = Importando caixa de correio { $at } de { $total }…
migration-stop = Parar
migration-choose-account = Escolha uma conta ou as Pastas locais para importar os e-mails.
migration-choose-mailboxes = Escolha pelo menos uma caixa de correio para importar.
migration-contacts = { $count ->
        [one] 1 contato
       *[other] { $count } contatos
    }
migration-import-contacts = Importar contatos
migration-contacts-imported = { $count ->
        [one] 1 contato importado.
       *[other] { $count } contatos importados.
    }
migration-calendars = { $events ->
        [one] 1 evento
       *[other] { $events } eventos
    } e { $tasks ->
        [one] 1 tarefa
       *[other] { $tasks } tarefas
    }
migration-where-new-ones-go = Para onde vão os novos
migration-events-into = Eventos em
migration-events-into-caption = A agenda para onde os eventos vão. Um evento que já está lá é substituído, então importar de novo não adiciona nada em duplicidade; ninguém recebe convites.
migration-tasks-into = Tarefas em
migration-tasks-into-caption = A lista de tarefas para onde as tarefas vão; as concluídas vão para Concluídas.
migration-import-calendars = Importar agendas
migration-importing-calendar = Importando agenda { $at } de { $total }…
migration-rules = { $count ->
        [one] 1 filtro como regra
       *[other] { $count } filtros como regras
    }
migration-import-rules = Importar filtros
migration-keys = Chaves OpenPGP: { $own ->
        [one] 1 sua
       *[other] { $own } suas
    } e { $others ->
        [one] 1 de outras pessoas
       *[other] { $others } de outras pessoas
    }
migration-keys-caption = Suas chaves e as chaves das pessoas para quem você escreve. As chaves que o Thunderbird aceitou são confiáveis; as outras são mantidas como não verificadas.
migration-keys-caption-protected = Suas chaves são abertas com a senha que o Thunderbird guarda para elas. Se o Thunderbird pedir uma Senha principal, ou uma chave tiver uma senha própria, digite-a aqui.
migration-key-password = Senha principal ou senha da chave
migration-import-keys = Importar chaves
migration-keys-imported = { $own ->
        [one] 1 das suas chaves importada
       *[other] { $own } das suas chaves importadas
    } e { $others ->
        [one] 1 chave de outras pessoas
       *[other] { $others } chaves de outras pessoas
    }.
migration-keys-undecided = { $count ->
        [one] 1 ainda não foi aceita no Thunderbird e é mantida como não verificada.
       *[other] { $count } ainda não foram aceitas no Thunderbird e são mantidas como não verificadas.
    }
migration-keys-rejected = { $count ->
        [one] 1 chave rejeitada no Thunderbird foi deixada de fora.
       *[other] { $count } chaves rejeitadas no Thunderbird foram deixadas de fora.
    }
migration-keys-need-primary-password = { $count ->
        [one] 1 das suas chaves precisa da Senha principal do Thunderbird: digite-a e importe novamente.
       *[other] { $count } das suas chaves precisam da Senha principal do Thunderbird: digite-a e importe novamente.
    }
migration-keys-locked = { $count ->
        [one] 1 das suas chaves tem uma senha própria: digite-a e importe novamente.
       *[other] { $count } das suas chaves têm senhas próprias: digite-as uma de cada vez, importando novamente após cada uma.
    }
migration-keys-unreadable = { $count ->
        [one] 1 chave não pôde ser lida.
       *[other] { $count } chaves não puderam ser lidas.
    }

migration-settings-sync = Sincronização de ajustes
migration-sync-caption = Mantém os ajustes do Picacho iguais em cada um dos seus computadores, por meio de uma das suas contas: eles são guardados de forma privada no servidor dela, onde somente o seu Picacho os lê.
migration-sync-through = Sincronizar ajustes por
migration-sync-through-caption = Escolha a mesma conta em cada computador.
migration-sync-off-choice = Desativada
migration-sync-appearance = Aparência
migration-sync-appearance-caption = Claro ou escuro, o tema e o destaque, movimento e contraste, barras de ferramentas e tamanho do texto.
migration-sync-reading = Leitura e privacidade
migration-sync-reading-caption = Idioma, ordenação, limpeza e avisos de links, logotipos dos remetentes, sites confiáveis, padrões de leitura e opções de impressão.
migration-sync-organizing = Regras e controle da caixa de entrada
migration-sync-organizing-caption = Regras, remetentes bloqueados, buscas salvas, VIPs, a Triagem, categorias da caixa de entrada e Manter contato.
migration-sync-last = Última sincronização { $when }
migration-sync-not-yet = Ainda não sincronizado
migration-sync-now = Sincronizar agora
migration-sync-on = A sincronização de ajustes está ativada.
migration-sync-off = A sincronização de ajustes está desativada.
migration-synced = Ajustes sincronizados.
migration-sync-encryption = Criptografia
migration-sync-encryption-off-caption = Defina uma senha para criptografar os ajustes sincronizados neste computador antes de chegarem ao servidor. Então espaços de trabalho, regras de limpeza de pastas, o que a IA local aprendeu e o filtro de spam também podem ser sincronizados. Use a mesma senha em cada computador: ela não pode ser recuperada.
migration-sync-encryption-on-caption = Os ajustes sincronizados são criptografados com a sua senha neste computador: o servidor guarda apenas o que não consegue ler. Use a mesma senha em cada computador.
migration-sync-passphrase = Senha de sincronização
migration-sync-encrypt = Criptografar
migration-sync-change-passphrase = Alterar senha
migration-sync-turn-off-encryption = Desativar criptografia
migration-sync-encrypted = A sincronização de ajustes está criptografada.
migration-sync-passphrase-changed = A senha de sincronização foi alterada. Informe a nova nos seus outros computadores.
migration-sync-unencrypted = A sincronização de ajustes não está mais criptografada neste computador.
migration-sync-workspaces = Espaços de trabalho
migration-sync-workspaces-caption = Espaços de trabalho, as contas deles (por endereço), agendas, notificações e horários.
migration-sync-cleanup = Regras de limpeza
migration-sync-cleanup-caption = Regras de limpeza de pastas, esvaziamento da lixeira e do spam ao fechar, e arquivamento por data.
migration-sync-local-ai = Aprendizado da IA local
migration-sync-local-ai-caption = Como você organizou e-mails em categorias da caixa de entrada, e as respostas sugeridas que você escolheu ou recusou.
migration-sync-junk = Filtro de spam
migration-sync-junk-caption = Os ajustes do filtro de spam, e os e-mails que você marcou como spam ou não: cada computador aprende com a própria cópia.
migration-sync-notebooks = Cadernos
migration-sync-notebooks-caption = Os cadernos deste computador e as notas deles, os mais recentes primeiro, quantos couberem (2 MB compactados). Cadernos em servidores CalDAV têm o próprio servidor.
migration-sync-notebooks-left-out = { $count ->
        [one] Os cadernos deste computador e as notas deles. 1 nota mais antiga não cabe (2 MB compactados) e permanece neste computador.
       *[other] Os cadernos deste computador e as notas deles. { $count } notas mais antigas não cabem (2 MB compactados) e permanecem neste computador.
    }

migration-storage = Armazenamento
migration-maildir = Guardar e-mails baixados como arquivos Maildir
migration-maildir-caption = Cada mensagem é guardada como um arquivo em uma pasta Maildir, que o mutt, o notmuch e ferramentas de backup leem, em vez de dentro do banco de dados do Picacho. A busca e as listas do Picacho funcionam igual.
migration-maildir-on = Os e-mails baixados agora são guardados como arquivos Maildir.
migration-maildir-off = Os e-mails baixados agora são guardados no banco de dados.
migration-maildir-moving-out = Movendo { $count ->
        [one] 1 mensagem
       *[other] { $count } mensagens
    } para arquivos Maildir…
migration-maildir-moving-in = Movendo { $count ->
        [one] 1 mensagem
       *[other] { $count } mensagens
    } de volta para o banco de dados…
migration-maildir-kept = { $count ->
        [one] 1 mensagem é guardada como arquivo Maildir.
       *[other] { $count } mensagens são guardadas como arquivos Maildir.
    }
migration-maildir-in-database = Os e-mails baixados são guardados no banco de dados do Picacho.
migration-show-folder = Mostrar pasta
migration-restore-or-import = Restaurar um backup ou importar de outro app

manage-archive-folder-name = Arquivo do Picacho
manage-archive-calendar = Agenda
manage-archive-untitled-note = Nota sem título
manage-archive-readme = Este arquivo compactado foi criado pelo Picacho. Os e-mails estão em “Mail”, uma pasta por conta, cada pasta de e-mail como um arquivo mbox (as subpastas dela em uma pasta de mesmo nome ao lado), que o Thunderbird, o Apple Mail, o mutt e o Picacho podem importar. “Local Folders” contém os e-mails guardados naquele computador, da mesma forma. Agendas e tarefas são arquivos iCalendar (.ics), contatos são arquivos vCard (.vcf), e notas são arquivos de diário iCalendar e arquivos Markdown. “settings.picacho-backup” restaura os ajustes e as contas em Ajustes → Backup e sincronização. “manifest.json” diz o que está onde.
manage-archive-made = { $messages ->
        [one] 1 mensagem arquivada
       *[other] { $messages } mensagens arquivadas
    } em { $mailboxes ->
        [one] 1 caixa de correio
       *[other] { $mailboxes } caixas de correio
    }, { $events ->
        [one] 1 evento ou tarefa
       *[other] { $events } eventos e tarefas
    }, { $contacts ->
        [one] 1 contato
       *[other] { $contacts } contatos
    } e { $notes ->
        [one] 1 nota
       *[other] { $notes } notas
    }.
manage-archive-left-out = { $count ->
        [one] 1 mensagem não pôde ser lida e foi deixada de fora.
       *[other] { $count } mensagens não puderam ser lidas e foram deixadas de fora.
    }
manage-archive-not-listed = { $count ->
        [one] O servidor não conseguiu listar 1 mensagem, que não está no arquivo.
       *[other] Os servidores não conseguiram listar { $count } mensagens, que não estão no arquivo.
    }
manage-archive-offline = { $count ->
        [one] O servidor de 1 conta não pôde ser acessado: os e-mails deste computador foram arquivados.
       *[other] Os servidores de { $count } contas não puderam ser acessados: os e-mails deste computador foram arquivados.
    }
manage-archive-not-sealed-archive = Este não é um arquivo criptografado do Picacho.
manage-archive-damaged = Este arquivo está danificado ou incompleto.
manage-archive-newer-version = Este arquivo foi criado por um Picacho mais novo ({ $version }). Atualize o Picacho para abri-lo.
manage-archive-needs-passphrase = Digite primeiro a senha do arquivo em Senha de proteção.
manage-archive-wrong-passphrase = Essa senha não abre este arquivo.

manage-backup-schedule-off = Desativado
manage-backup-schedule-daily = Diariamente
manage-backup-schedule-weekly = Semanalmente
manage-backup-schedule-settings = Ajustes e contas
manage-backup-schedule-everything = Tudo
manage-backup-schedule-needs-passphrase = Backups agendados são criptografados: salve primeiro uma senha para eles.
manage-backup-schedule-choose-folder = Escolha uma pasta para os backups.
manage-backup-schedule-folder-unwritable = Não é possível gravar na pasta dos backups.
manage-backup-schedule-no-cloud = Nenhum armazenamento na nuvem configurado. Configure um em Ajustes → Escrita → Anexos grandes.
manage-backup-schedule-cloud-unsupported = Este armazenamento na nuvem não pode ser usado neste dispositivo.

migration-archive = Arquivo completo
migration-archive-caption = Tudo em um único arquivo ZIP: todos os e-mails das suas contas em todas as pastas, mantidos na árvore deles, com os anexos, as Pastas locais, agendas e tarefas, contatos, notas e ajustes. E-mails ainda não baixados são baixados para isso e liberados de novo depois de gravados. Com uma senha, o arquivo é criptografado e abre aqui de novo em um arquivo ZIP.
migration-archive-export = Exportar arquivo…
migration-archive-open = Abrir arquivo criptografado…
migration-archive-opened = O arquivo foi aberto em um arquivo ZIP.
migration-archiving = Arquivando caixa de correio { $at } de { $total }…

migration-schedule = Backups agendados
migration-schedule-caption = O Picacho faz backup sozinho, criptografado com a senha salva aqui, enquanto está aberto ou em execução em segundo plano, e mantém os backups mais recentes.
migration-schedule-how-often = Com que frequência
migration-schedule-what = O quê
migration-schedule-settings-caption = Ajustes, regras, assinaturas, contatos e agendas guardados aqui, e contas: pequeno e rápido.
migration-schedule-everything-caption = Um arquivo completo: todos os e-mails, agendas, contatos, notas e ajustes. Pode ser grande e demorar um pouco.
migration-schedule-where = Onde
migration-schedule-folder = Pasta
migration-schedule-cloud = Armazenamento na nuvem
migration-schedule-no-folder = Nenhuma pasta escolhida ainda.
migration-schedule-device-folder = Em Arquivos › No meu iPhone › Picacho › Backups.
migration-schedule-choose-folder = Escolher pasta…
migration-schedule-cloud-caption = Na pasta “Backups” de { $place }.
migration-schedule-cloud-none = Configure primeiro um armazenamento na nuvem em Ajustes → Escrita → Anexos grandes.
migration-schedule-keep = Manter
migration-schedule-keep-caption = Quantos backups são mantidos; os mais antigos são excluídos.
migration-schedule-keep-all = Todos
migration-schedule-credentials-caption = As senhas e logins das suas contas, e as suas chaves, em cada backup.
migration-schedule-passphrase = Senha do backup
migration-schedule-passphrase-kept = Uma senha está salva no chaveiro deste computador. Restaurar um backup a exige, então guarde-a também em um lugar seguro.
migration-schedule-passphrase-needed = Backups agendados são sempre criptografados. Salve a senha com que eles são criptografados; restaurar um a exige.
migration-schedule-save-passphrase = Salvar senha
migration-schedule-change-passphrase = Alterar senha
migration-schedule-forget-passphrase = Esquecer senha
migration-schedule-passphrase-saved = A senha foi salva para os backups agendados.
migration-schedule-now = Fazer backup agora
migration-schedule-making = Fazendo backup…
migration-schedule-never = Nenhum backup feito ainda.
migration-schedule-last = Último backup { $when }, em { $place }.
migration-schedule-failed = Não foi possível fazer o backup de { $when }: { $error }
migration-schedule-made = Backup feito como { $name }, em { $place }.
migration-schedule-already-running = Um backup já está sendo feito.
migration-schedule-stopped = O backup foi interrompido.
