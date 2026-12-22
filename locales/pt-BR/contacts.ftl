# Picacho in Brazilian Portuguese: a community translation of locales/en/contacts.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

contacts-contacts = Contatos

contacts-in-your-address-book-the-composer = { $count ->
        [0] Nenhum endereço salvo.
        [one] { $count } endereço salvo.
       *[other] { $count } endereços salvos.
    }

contacts-contacts-server-carddav = Servidor de contatos (CardDAV ou LDAP)

contacts-signed-in-as-read-read-again = { $how ->
        [account] { $user }, pela sua conta { $email } · Lido { $synced }
        [anonymous] Sem login · Lido { $synced }
        [kerberos] Com Kerberos · Lido { $synced }
        [browser] Conectado pelo navegador · Lido { $synced }
       *[password] { $user } · Lido { $synced }
    }

contacts-reading = Lendo…

contacts-read-now = Ler agora

contacts-disconnect = Desconectar

contacts-new-address-book = Nova lista de contatos

contacts-make-address-book = Criar lista de contatos

contacts-read-and-edit-your-address-books = Fastmail, iCloud, Nextcloud, Radicale ou outro servidor CardDAV, ou um diretório LDAP como Active Directory ou OpenLDAP.

contacts-server = Servidor

contacts-user-name = Nome de usuário

contacts-password = Senha

contacts-client-id = ID do cliente

contacts-connecting = Conectando…

contacts-connect = Conectar

contacts-files = Arquivos

contacts-vcard-files = Arquivos vCard, CSV e LDIF

contacts-files-hint = Importar lê arquivos vCard (2.1, 3.0 e 4.0), CSV (do Google, Outlook ou Thunderbird) e LDIF.

contacts-import = Importar…

contacts-export = Exportar…

contacts-export-csv = Exportar CSV…

contacts-export-ldif = Exportar LDIF…

contacts-remove-those-on-this-computer = Remover os deste dispositivo

contacts-read-contacts = { $n ->
        [one] { $n } contato lido
       *[other] { $n } contatos lidos
    }

contacts-import-2 = Importar

contacts-imported-contacts = { $n ->
        [one] { $n } contato importado
       *[other] { $n } contatos importados
    }

contacts-contacts-vcf = Contatos.vcf

contacts-contacts-csv = Contatos.csv

contacts-contacts-ldif = Contatos.ldif

contacts-exported-contacts = { $n ->
        [one] { $n } contato exportado
       *[other] { $n } contatos exportados
    }

contacts-read-contacts-from = { $n ->
        [one] { $n } contato lido de { $email }
       *[other] { $n } contatos lidos de { $email }
    }

contacts-the-server-has-no-one-else = O servidor não tem mais ninguém com isso.

contacts-found-1-more-on-the-server = Mais 1 encontrado no servidor

contacts-found-more-on-the-server = Mais { $n } encontrados no servidor

contacts-write-the-new-name-in-the = Escreva primeiro o novo nome no campo.

contacts-renamed-the-address-book = Lista de contatos renomeada para { $name }

contacts-deleted-the-address-book = Lista de contatos excluída

contacts-made-the-address-book = Lista de contatos { $name } criada

contacts-saved = { $name } salvo

contacts-address-books = Listas de contatos

contacts-rename-or-delete-the-servers-address = Renomeie ou exclua as listas de contatos do servidor.

contacts-show = Mostrar

contacts-new-contacts-go-here = { $name } (novos contatos vão para cá)

contacts-rename = Renomear

contacts-delete = Excluir

contacts-the-server-keeps-mb-of-yours = { $used } MB usados, { $left } MB restantes.

contacts-rename-uses-the-name-written-in = Renomear usa o nome do campo acima.

contacts-new-contact = Novo contato

contacts-edit-contact = Editar contato

contacts-new-contact-2 = Novo contato

contacts-edit-contact-2 = Editar contato

contacts-name = Nome

contacts-email-addresses = Endereços de e-mail

contacts-phone-numbers = Números de telefone

contacts-organization = Organização

contacts-note = Nota

contacts-postal-addresses = Endereços postais

contacts-birthday = Aniversário

contacts-job-title = Cargo

contacts-nicknames = Apelidos

contacts-web-and-chat = Web e chat

contacts-anniversary = Data comemorativa

contacts-members-makes-it-a-group = Membros (torna-o um grupo)

contacts-saved-to-your-contacts-server = Salvo no seu servidor de contatos.

contacts-saved-on-this-computer = Salvo neste dispositivo.

contacts-save = Salvar

contacts-cancel = Cancelar

contacts-no-contacts-yet = Nenhum contato ainda.

contacts-no-one-matches = Ninguém corresponde.

contacts-search-the-server = Buscar no servidor

contacts-people = Pessoas

contacts-showing-200-of-type-to-narrow = Mostrando 200 de { $total }. Digite para refinar.

contacts-never = nunca

contacts-more-address-books = Mais listas de contatos

contacts-add-another-account = Adicione os contatos de outra conta ao lado destes: o provedor de uma conta de e-mail, já conectada, ou outro servidor de contatos.

contacts-add-address-books = Adicionar listas de contatos

contacts-address-book-removed = Lista de contatos removida

contacts-remove = Remover

contacts-source-caption = { $kind ->
        [google] Contatos do Google · Lido { $synced }
        [proton] Contatos do Proton · Lido { $synced }
        [exchange] Exchange · Lido { $synced }
        [jmap] JMAP · Lido { $synced }
        [ldap] Diretório (LDAP) · Lido { $synced }
       *[carddav] CardDAV · Lido { $synced }
    }

contacts-delete-address-book-title = Excluir lista de contatos?

contacts-delete-address-book-body = “{ $name }” e todos os contatos dela são excluídos do servidor. Isto não pode ser desfeito.

contacts-delete-contact-title = Excluir contato?

contacts-delete-contact-body = “{ $name }” é excluído dos seus contatos. Isto não pode ser desfeito.

contacts-server-disconnected = Servidor de contatos desconectado

contacts-imported-removed = Contatos importados removidos

contacts-contact-deleted = Contato excluído

contacts-contacts-settings = Ajustes de contatos

contacts-optional = Opcional

contacts-pronouns = Pronomes

contacts-grammatical-gender = Gênero gramatical

contacts-gender-placeholder = feminino, masculino, neutro, comum… (opcional)

contacts-grammatical-gender-is-one-of = O gênero gramatical é um entre animate, common, feminine, inanimate, masculine ou neuter.

contacts-language = Idioma

contacts-language-placeholder = pt-BR, de-CH… (opcional)

contacts-contact-uris = Formulários de contato

contacts-social-profiles = Perfis sociais

contacts-birthplace = Local de nascimento

contacts-place-of-death = Local de falecimento

contacts-date-of-death = Data de falecimento

contacts-address-book = Lista de contatos

contacts-all-address-books = Todas

contacts-duplicates = Duplicados
contacts-duplicates-title = Contatos duplicados
contacts-duplicates-hint = Encontra pessoas guardadas mais de uma vez, por endereço de e-mail, número de telefone ou nome completo em comum, em todas as listas de contatos.
contacts-find-duplicates = Encontrar duplicados
contacts-no-duplicates = Ninguém está guardado duas vezes.
contacts-duplicates-found = { $n ->
        [one] 1 pessoa está guardada mais de uma vez. Cada uma é mesclada no cartão mostrado primeiro.
       *[other] { $n } pessoas estão guardadas mais de uma vez. Cada uma é mesclada no cartão mostrado primeiro.
    }
contacts-duplicates-close = Concluído
contacts-merge = Mesclar
contacts-merge-all = Mesclar todos
contacts-merge-all-title = Mesclar todos os duplicados?
contacts-merge-all-body = { $n ->
        [one] Os cartões de 1 pessoa se tornarão um só cartão, e os outros serão excluídos.
       *[other] Os cartões de { $n } pessoas se tornarão, cada um, um só cartão, e os outros serão excluídos.
    }
contacts-merged = { $n ->
        [one] Mesclado em { $name }
       *[other] { $n } cartões mesclados em { $name }
    }
contacts-merged-all = { $n ->
        [one] Cartões de 1 pessoa mesclados
       *[other] Cartões de { $n } pessoas mesclados
    }

contacts-ldap-hint = Para um diretório: ldaps://ldap.exemplo.com/dc=exemplo,dc=com (ou ldap://, que usa StartTLS), ou ldap:///dc=exemplo,dc=com para encontrar os servidores dele no DNS. Entre com um DN ou usuario@dominio, com Kerberos, ou com nenhum dos dois para lê-lo sem fazer login.

contacts-ldap-kept-offline = Pessoas guardadas neste dispositivo

contacts-ldap-kept-offline-hint = As pessoas do diretório que têm endereço, para sugestões enquanto você digita. Busque nele para qualquer outra pessoa.

contacts-ldap-search-only = Somente busca

contacts-ldap-people = { $n }

contacts-ldap-kerberos = Entrar com Kerberos

contacts-ldap-kerberos-hint = Para um diretório: usa o tíquete Kerberos deste computador (kinit, ou login em um domínio Windows) em vez de uma senha.

contacts-ldap-live = Consultar enquanto digita

contacts-ldap-live-hint = Pergunta ao diretório por pessoas enquanto os destinatários são digitados, além das guardadas neste dispositivo.

contacts-ldap-live-on = O diretório é consultado enquanto você digita.

contacts-ldap-live-off = O diretório não é mais consultado enquanto você digita.

contacts-ldap-signed-in-as = Conectado como { $who }

contacts-ldap-signed-in-as-no-one = O diretório trata você como usuário anônimo.

contacts-ldap-password = Senha do diretório

contacts-ldap-password-hint = Altera a senha no diretório, para tudo o que a usa.

contacts-ldap-change-password = Alterar senha

contacts-ldap-current-password = Senha atual

contacts-ldap-new-password = Nova senha

contacts-ldap-new-password-again = Nova senha novamente

contacts-ldap-passwords-differ = As novas senhas não coincidem.

contacts-ldap-password-changed = Senha alterada

contacts-ldap-password-not-saved = A senha foi alterada, mas este dispositivo não conseguiu salvá-la. Anote-a: o Picacho a esquece quando você sai. { $error }

contacts-ldap-password-not-saved-for = Não foi possível salvar a nova senha para { $directory }, que usa o mesmo login. Anote-a: o Picacho a esquece quando você sai. { $error }

contacts-ldap-password-chosen = O diretório escolheu outra senha

contacts-ldap-password-chosen-hint = Esta é a sua senha agora. Ela só é mostrada aqui.

contacts-ldap-password-copy = Copiar

contacts-ldap-password-done = Concluído

crm-people = Pessoas
crm-companies = Empresas
crm-keep-in-touch = Manter contato
crm-keep-in-touch-due = Manter contato · { $count } pendentes
crm-cadence-7 = Toda semana
crm-cadence-14 = A cada 2 semanas
crm-cadence-30 = Todo mês
crm-cadence-90 = A cada 3 meses
crm-cadence-180 = A cada 6 meses
crm-cadence-365 = Todo ano
crm-cadence-other = { $days ->
        [one] Todo dia
       *[other] A cada { $days } dias
    }
crm-off = Desligado
crm-never-written = Nenhum e-mail ainda
crm-last-written = { $days ->
        [0] Último e-mail hoje
        [1] Último e-mail ontem
       *[other] Último e-mail há { $days } dias
    }
crm-due-today = Para hoje
crm-overdue = { $days ->
        [one] { $days } dia de atraso
       *[other] { $days } dias de atraso
    }
crm-due-in = { $days ->
        [one] Em { $days } dia
       *[other] Em { $days } dias
    }
crm-snooze = Adiar uma semana
crm-done = Marcar como em contato
crm-stop = Parar de manter contato
crm-keep-in-touch-empty = Ninguém ainda. Escolha a frequência em um contato.
crm-no-companies = Nenhuma empresa ainda. Digite um domínio para abrir uma.
crm-open-domain = Abrir { $domain }
crm-people-count = { $count ->
        [one] { $count } pessoa
       *[other] { $count } pessoas
    }
crm-everyone-at = Todos em { $domain }
crm-all-companies = Todas as empresas
crm-conversations = Conversas
crm-meetings = Reuniões
crm-company-no-people = Ninguém ainda
crm-company-no-mail = Nenhum e-mail com eles
crm-company-no-attachments = Nenhum anexo compartilhado
crm-company-no-meetings = Nenhuma reunião com eles

contacts-export-vcard21 = Exportar vCard 2.1…

contacts-labels-hint = Comece uma linha com rótulos para classificá-la: work: …, home: …, cell: …, pref: … para a que será usada primeiro.

contacts-alt-names = Nome em outros idiomas

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = Escreva um código de idioma antes do nome, como em sv: { $text }

contacts-role = Função

contacts-sex = Gênero

contacts-sex-placeholder = M, F, O, N ou U; depois as palavras da pessoa (opcional)

contacts-categories = Etiquetas

contacts-category-placeholder = Etiqueta

contacts-langs = Idiomas que fala

contacts-language-invalid = { $text } não é um código de idioma, como en ou de-CH.

contacts-tz = Fuso horário

contacts-tz-placeholder = Europe/Stockholm ou +01:00 (opcional)

contacts-geo = Posição

contacts-geo-placeholder = 59.33, 18.07 (opcional)

contacts-geo-invalid = Escreva a posição como latitude, longitude.

contacts-keys = Chaves e certificados

contacts-key-placeholder = Onde está a chave da pessoa: https://…

contacts-key-openpgp = Chave OpenPGP { $id }

contacts-key-smime = Certificado S/MIME { $id }

contacts-key-other = Chave

contacts-key-invalid = { $text } não é uma chave guardada aqui nem um endereço.

contacts-cal-uris = Agendas

contacts-fb-urls = Horários livres e ocupados

contacts-cal-adr-uris = Para onde vão os convites

contacts-address-placeholder = https://…

contacts-invitations-placeholder = nome@example.com

contacts-address-invalid = { $text } não é um endereço.

contacts-expertise = Especialidades

contacts-expertise-placeholder = expert: química (beginner, average ou expert)

contacts-hobbies = Hobbies

contacts-hobby-placeholder = high: vela (high, medium ou low)

contacts-interests = Interesses

contacts-interest-placeholder = medium: jazz (high, medium ou low)

contacts-directories = Diretórios

contacts-logo = Logotipo

contacts-sound = Som

contacts-media-placeholder = O endereço: https://…

contacts-embedded-image = Imagem guardada no cartão, { $size } KB

contacts-embedded-sound = Som guardado no cartão, { $size } KB

contacts-media-invalid = { $text } não está guardado aqui nem é um endereço.

contacts-pgp = Criptografia pelo Proton

contacts-pgp-encrypt = Criptografar e-mails para a pessoa

contacts-pgp-sign = Assinar e-mails para a pessoa

contacts-pgp-scheme = Formato

contacts-pgp-default = Padrão do Proton

contacts-pgp-always = Sempre

contacts-pgp-never = Nunca

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = Inline

contacts-pgp-pinned = Há uma chave pública fixada para a pessoa.

contacts-pgp-pins = Criptografar fixa a chave pública que o Picacho tem da pessoa.

contacts-pgp-for = Configurações para

contacts-pgp-all = Todos os endereços

contacts-pgp-mime-type = Enviar como

contacts-pgp-mime-type-caption = Usado quando o e-mail para a pessoa não é assinado nem criptografado.

contacts-pgp-plain = Texto simples

contacts-pgp-html = HTML

contacts-tuta-shares-lists = O Tuta compartilha listas de contatos com outros usuários do Tuta, não os seus contatos.

contacts-tuta-list-invitations = Listas de contatos compartilhadas com você

contacts-tuta-list-accepted = Lista de contatos adicionada.

contacts-write-the-servers-address = Escreva primeiro o endereço do servidor.

contacts-sign-in-with-browser = Entrar pelo navegador
