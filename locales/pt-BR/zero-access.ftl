# Picacho in Brazilian Portuguese: a community translation of locales/en/zero-access.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

zero-access-cant-be-opened = Isto não pode ser aberto com as chaves deste dispositivo: foi alterado, ou lacrado para outras chaves.
zero-access-not-an-encrypted-file = Este não é um arquivo criptografado da Pinal.
zero-access-unknown-key-version = Isto foi lacrado para a versão { $version } da chave do Pinal Mail, que este dispositivo não recebeu. Entre no Pinal Mail novamente para obtê-la.
zero-access-not-a-sealed-message = Esta não é uma mensagem lacrada do Pinal Mail.
zero-access-not-a-sealed-object = Este não é um item de agenda ou contato lacrado da Pinal.
zero-access-index-too-large = O índice de uma mensagem lacrada é maior do que o de qualquer mensagem poderia ser.

zero-access-grant-signature-invalid = A concessão de chaves da Pinal Accounts não está assinada pela chave de identidade da sua conta.
zero-access-grant-malformed = A concessão de chaves da Pinal Accounts está malformada ({ $field }).
zero-access-grant-unsupported = A Pinal Accounts enviou uma concessão de chaves que esta versão do Picacho não lê. Atualize o Picacho.
zero-access-grant-for-another-sign-in = A Pinal Accounts enviou uma concessão de chaves feita para outro login.
zero-access-grant-for-another-account = A Pinal Accounts enviou uma concessão de chaves para outra conta.
zero-access-identity-key-changed = A chave de identidade da sua conta Pinal não é a que este dispositivo conhece, então as chaves dela não foram aceitas. Se você redefiniu as chaves da sua conta na Pinal Accounts, remova esta conta do Picacho e adicione-a novamente.
zero-access-grant-unknown-mode = A Pinal Accounts diz que o Mail está em um modo que o Picacho não conhece ({ $mode }). Atualize o Picacho.
zero-access-grant-key-mismatch = Uma chave na concessão de chaves da Pinal Accounts não é a chave que sua conta publica.
zero-access-couldnt-reach-pinal-accounts = Não foi possível acessar a Pinal Accounts para obter suas chaves de e-mail. Verifique sua conexão e entre novamente.
zero-access-grant-refused = A Pinal Accounts não deu a este login suas chaves de e-mail. Entre novamente.
zero-access-pinal-accounts-answered = A Pinal Accounts respondeu { $status } quando foram pedidas suas chaves de e-mail.

zero-access-not-zero-access = Esta conta do Pinal Mail não é mais de acesso zero. Entre novamente para lê-la por IMAP.
zero-access-start-over = O Pinal Mail não sabe mais onde esta lista parou; ela é lida de novo desde o início.
zero-access-changed-elsewhere = Foi alterado em outro lugar nesse meio-tempo. Ele é lido de novo; faça sua alteração novamente se ainda for necessária.
zero-access-not-sealed-yet = O Pinal Mail ainda está lacrando o que guardou antes de o acesso zero ser ativado. Tente novamente em breve.
zero-access-unexpected-answer = O Pinal Mail enviou uma resposta que o Picacho não esperava.
zero-access-answer-too-large = A resposta do Pinal Mail foi maior do que qualquer uma poderia ser.
zero-access-couldnt-reach-pinal-mail = Não foi possível acessar o Pinal Mail. Verifique sua conexão.
zero-access-sign-in-again-for-access = Este login não permite isso. Entre no Pinal Mail novamente, permitindo agendas e contatos.
zero-access-add-a-recipient = Adicione pelo menos um destinatário.

zero-access-confirmation-code = A Pinal mostrará o código { $code }. Permita somente se for o mesmo código.
zero-access-calendar-access-refused = A Pinal não deu a este login acesso às suas agendas e contatos.
zero-access-no-keys = Este dispositivo não tem suas chaves do Pinal Mail. Entre no Pinal Mail novamente para obtê-las.
zero-access-keys-rotated = Suas chaves do Pinal Mail foram alteradas. Entre no Pinal Mail novamente para obter as novas.

zero-access-no-such-mailbox = O Pinal Mail não tem a caixa de correio { $name }.
zero-access-not-from-this-account = Esta mensagem não é desta conta do Pinal Mail.
zero-access-not-listed-yet = Esta mensagem ainda não foi listada pelo Pinal Mail. Verifique novos e-mails e tente novamente.
zero-access-message-too-large = Esta mensagem é maior do que o Picacho abre.
zero-access-label-not-allowed = O Pinal Mail não pode guardar a etiqueta "{ $label }": use letras, dígitos e pontuação sem espaços nem aspas.
zero-access-folder-name-not-allowed = Nomes de pastas não podem ser vazios nem conter "/".
zero-access-unopenable-subject = (Esta mensagem não pode ser aberta com as chaves deste dispositivo)

zero-access-only-zero-access-accounts = Somente contas do Pinal Mail de acesso zero guardam agendas e contatos lacrados.
zero-access-not-a-pinal-collection = Esta não é uma das agendas ou listas de contatos lacradas do Pinal Mail.
zero-access-object-too-large = Este item é grande demais para o Pinal Mail.
zero-access-object-without-uid = Este item não tem identificador (UID).
zero-access-app-passwords-need-open-mode = O Pinal Mail não aceitou a senha de app. Senhas de app só funcionam no modo Aberto, ativado na aba Privacidade da Pinal.
zero-access-not-an-app-password = Essa não é uma senha de app da Pinal. Crie uma na aba Privacidade da Pinal: ela se parece com abcd2345-efgh6789-…

zero-access-title = E-mail de acesso zero
zero-access-off = O armazenamento de acesso zero está desativado
zero-access-off-about = Ative-o para o Pinal Mail na sua conta Pinal e entre de novo aqui.
zero-access-mode-private = Modo privado: os servidores da Pinal não conseguem ler seus e-mails, agendas nem contatos; somente os apps da própria Pinal, com suas chaves, conseguem.
zero-access-mode-open = Modo aberto: apps de e-mail comuns também podem entrar, com senhas de app, enquanto os servidores da Pinal mantêm suas chaves na memória para eles.
zero-access-read-sealed = O Picacho o lê lacrado e o abre neste dispositivo; as buscas são executadas aqui.
zero-access-read-with-app-password = O Picacho o lê por IMAP com uma senha de app, como outros apps de e-mail.
zero-access-privacy-tab = Ajustes de privacidade
zero-access-app-password = Usar uma senha de app
zero-access-app-password-about = No modo Aberto, lê esta caixa de correio por IMAP e SMTP, como outros apps de e-mail, em vez de abri-la aqui. Crie a senha de app na aba Privacidade da Pinal.
zero-access-use-app-password = Usar senha de app
zero-access-open-here-instead = Abrir e-mails neste dispositivo
zero-access-open-here-instead-about = Entre na Pinal novamente para ler esta caixa de correio lacrada, com suas chaves neste dispositivo, como no modo Privado.

zero-access-sealed-name = (Não é possível abrir o nome)
zero-access-someone-elses-collection = Outra pessoa compartilha isto com você. Só ela pode alterar ou compartilhar.
zero-access-shared-to-read = Isto é compartilhado com você para leitura, não para alteração.
zero-access-shares-to-read-or-write = O Pinal Mail compartilha para leitura, ou para leitura e gravação.
zero-access-their-key = Chave dessa pessoa: { $fingerprint }. Deve ser igual à que aparece nos ajustes dela.
zero-access-their-key-changed = A chave dessa pessoa mudou para { $fingerprint }. Confira com ela e escolha o acesso novamente.
zero-access-shared-by = Compartilhado por { $address }
zero-access-leave-book-title = Sair do catálogo de endereços?
zero-access-leave-book-body = “{ $name }” é removido dos seus catálogos de endereços. Ele continua com o proprietário, que pode compartilhá-lo com você novamente.
zero-access-left-book = Você saiu do catálogo de endereços.
zero-access-key = Sua chave
zero-access-key-about = Quem compartilha um calendário ou catálogo de endereços com você pode compará-la com a que vê.
zero-access-seal-names = Ocultar nomes de calendários e catálogos
zero-access-seal-names-about = Sela nomes e cores neste dispositivo para que os servidores da Pinal não possam lê-los. Nomes já selados continuam selados quando isto está desativado.
zero-access-names-sealed = Os nomes estão selados.
zero-access-names-readable = Nomes novos não são selados.
zero-access-publish-busy = Mostrar quando estou ocupado
zero-access-publish-busy-about = Quem procura um horário para se reunir vê quando você está ocupado, nunca com o quê. Os servidores da Pinal podem ler esses horários.
zero-access-busy-published = Seus horários ocupados são mostrados.
zero-access-busy-withdrawn = Seus horários ocupados não são mostrados.
