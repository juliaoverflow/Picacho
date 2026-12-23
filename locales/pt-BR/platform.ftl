# Picacho in Brazilian Portuguese: a community translation of locales/en/platform.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

android-keys-security-keys-cant-be-used-on = Chaves de segurança não podem ser usadas neste telefone.

android-keys-sign-in-cancelled = Login cancelado.

android-keys-picacho-wasnt-allowed-to-use-the = O Picacho não teve permissão para usar a chave de segurança. Conecte-a novamente e permita que o Picacho a use.

android-keys-passkeys-cant-be-used-on-this = Chaves de acesso não podem ser usadas neste telefone.

android-keys-using-a-passkey-was-cancelled = O uso da chave de acesso foi cancelado.

android-keys-open-picacho-to-use-a-passkey = Abra o Picacho para usar uma chave de acesso.

android-keys-no-passkey-for-this-proton-account = Nenhuma chave de acesso desta conta Proton foi encontrada. Use outra forma, ou o código do seu app autenticador.

android-keys-passkeys-need-android-14-or-later = As chaves de acesso exigem Android 14 ou posterior aqui. Use uma chave de segurança, ou o código do seu app autenticador.

android-keys-your-password-manager-didnt-let-picacho = Seu gerenciador de senhas não deixou o Picacho usar sua chave de acesso do Proton: ele só permite que navegadores que conhece peçam chaves de acesso de outro site. Use uma chave de segurança, ou o código do seu app autenticador.

android-keys-the-passkey-didnt-work = A chave de acesso não funcionou.

android-keys-the-passkey-didnt-work-2 = A chave de acesso não funcionou ({ $detail }).

android-keys-the-passkeys-answer-couldnt-be-read = Não foi possível ler a resposta da chave de acesso.

android-keys-the-passkeys-answer-was-incomplete = A resposta da chave de acesso estava incompleta.

android-saving-isnt-available-yet = Salvar ainda não está disponível

android-couldnt-save-the-file = Não foi possível salvar o arquivo

android-saved-file-couldnt-be-checked = Não foi possível ler de volta o arquivo salvo para verificá-lo.

android-could-not-open-the-browser = Não foi possível abrir o navegador

android-proton-wants-to-check-that-its = O Proton quer verificar que é você, mas a verificação não pôde ser exibida.

android-sign-in-cancelled = Login cancelado.

android-unlock-picacho = Desbloquear o Picacho

android-use-passcode = Usar código de acesso

android-the-fingerprint-or-face-prompt-couldnt = Não foi possível exibir a solicitação de impressão digital ou rosto.

android-this-phones-android-is-too-old = O Android deste telefone é antigo demais para o desbloqueio por impressão digital ou rosto.

ios-keys-this-device-cant-read-security-keys = Este dispositivo não consegue ler chaves de segurança: ele não tem NFC. Use uma chave de acesso em outro dispositivo, ou o código do seu app autenticador.

ios-keys-that-isnt-a-security-key = Isso não é uma chave de segurança. Aproxime sua chave de segurança da parte superior do iPhone.

ios-keys-hold-your-security-key-still = Mantenha sua chave de segurança parada, perto da parte superior do iPhone.

ios-keys-sign-in-cancelled = Login cancelado.

ios-keys-no-security-key-was-found-hold = Nenhuma chave de segurança foi encontrada. Encoste-a na parte superior do iPhone e tente novamente.

ios-keys-using-the-security-key-was-cancelled = O uso da chave de segurança foi cancelado.

ios-proton-wants-to-check-that-its = O Proton quer verificar que é você, mas a verificação não pôde ser exibida.

ios-verify-that-its-you = Confirme que é você

ios-sign-in-cancelled = Login cancelado.

main-cannot-find-the-application-data-directory = Não foi possível encontrar o diretório de dados do aplicativo

main-picacho-is-already-running-but-isnt = O Picacho já está em execução, mas não está respondendo. Feche-o e abra o Picacho novamente.
main-no-such-profile = Não existe perfil chamado “{ $name }”. Os perfis são: { $profiles }.

cli-see-help = Execute “picacho help” para ver os comandos e o que eles aceitam.
cli-unknown-option = Não há nenhuma opção “{ $option }” aqui.
cli-needs-value = “{ $option }” precisa de um valor depois.
cli-not-a-number = “{ $value }” não é um número que “{ $option }” aceite.
cli-search-needs-words = Diga o que buscar.
cli-unexpected = “{ $command }” não aceita “{ $argument }”.
cli-body-unreadable = Não foi possível ler o texto da mensagem: { $error }
cli-body-too-long = O texto da mensagem é mais longo do que o Picacho aceita.
cli-not-a-file = “{ $path }” não é um arquivo que possa ser anexado.
cli-no-answer = O Picacho não respondeu a tempo.
cli-other-version = O Picacho em execução não entende esta solicitação. Feche-o e abra o Picacho novamente.
cli-bad-request = O Picacho não conseguiu ler a solicitação: { $detail }
cli-busy = O Picacho está ocupado com outras solicitações. Tente novamente em instantes.
cli-unavailable = O Picacho não pode fazer isso agora.
cli-locked = O Picacho está bloqueado. Desbloqueie-o e tente novamente.
cli-lock-off = O bloqueio do app está desativado. Ative-o em Ajustes → Privacidade.
cli-no-such-account = Não existe nenhuma conta “{ $account }”.
cli-needs-attention = Ela precisa da sua atenção no Picacho antes de poder ser verificada.
cli-throttled = O servidor dela pediu ao Picacho que espere antes de verificar de novo.
cli-not-checked = Ela não foi verificada antes de o Picacho parar.

cli-scope = Ajustes → Privacidade → Programas neste computador não permite que programas façam isto. É preciso “{ $scope }”.
cli-scope-folder = Ajustes → Privacidade → Programas neste computador mantém esta pasta longe dos programas.
cli-policy = A política da sua organização ({ $key }) não permite que programas façam isto.
cli-paused = O acesso de agentes está pausado em Ajustes → Privacidade. Desative Pausar acesso de agentes para que os programas possam consultar o Picacho sobre e-mails.

cli-cancelled = A solicitação foi cancelada antes de terminar.
cli-no-such-message = Não há mensagem “{ $id }” que os programas possam ler aqui.
cli-no-such-attachment = A mensagem não tem o anexo { $part }. Execute “picacho attachment list” para ver os anexos dela.
cli-not-downloaded = Isto não está neste computador. Abra a mensagem no Picacho para baixá-la e tente de novo.
cli-kept-in-memory = Esta mensagem é criptografada ou está em uma caixa de correio de acesso zero, então o Picacho nunca entrega o que ela contém aos programas.
cli-too-large = “{ $name }” é maior do que o Picacho permite aqui.
cli-file-exists = “{ $path }” já existe. Use --overwrite para substituí-lo.
cli-path-refused = O Picacho não deixa os programas usarem “{ $path }” ({ $reason }): links, arquivos e pastas ocultos, as pastas do sistema e os dados próprios dos apps ficam fora do alcance deles.
cli-see-command-help = Execute “picacho help { $command }” para ver o que ele exige.
cli-unknown-format = Não existe o formato “{ $format }”. Use json, jsonl, markdown ou plain.
cli-unknown-command = Não existe o comando “{ $command }”.
cli-input-source = “{ $value }” não diz onde está a entrada. Use - para a entrada padrão ou @ARQUIVO para um arquivo.
cli-stdin-twice = Apenas um entre --input-json e --body-file pode ler a entrada padrão.
cli-bad-idempotency-key = Uma chave de idempotência tem de 1 a { $max } letras, dígitos, pontos, dois-pontos, hifens e sublinhados.
cli-input-invalid = A entrada não é uma solicitação que o Picacho aceite aqui: { $error }
cli-stdin-is-terminal = A entrada padrão é um terminal e --non-interactive foi informado. Passe a entrada por um pipe ou indique um arquivo.
cli-input-unreadable = Não foi possível ler a entrada: { $error }
cli-input-too-long = A entrada é maior do que o Picacho aceita.
cli-not-all-checked = Nem todas as contas puderam ser verificadas.
cli-key-reused = Esta chave de idempotência já foi usada em uma solicitação diferente.
cli-in-progress = A solicitação enviada primeiro com esta chave de idempotência ainda está sendo respondida. Tente de novo daqui a pouco.
cli-declined = Você não permitiu esta alteração, então nada foi feito.
cli-confirmation-required = Esta alteração precisa da sua confirmação, e o programa que pediu não pôde pedi-la a você, então nada foi feito. Você pode fazê-la no Picacho.
cli-draft-in-use = { $reason ->
    [open] Você está com este rascunho aberto no Picacho, então os programas não podem alterá-lo nem excluí-lo até você fechá-lo.
    [scheduled] Este rascunho está agendado para envio, então os programas não podem alterá-lo nem excluí-lo.
   *[other] Este rascunho está sendo enviado, então os programas não podem alterá-lo nem excluí-lo.
}

cli-shim-no-location = Não foi possível saber onde este programa está: { $error }
cli-shim-not-found = O Picacho não está ao lado de { $dir } nem uma pasta acima. Instale o Picacho de novo.
cli-shim-cannot-start = Não foi possível iniciar o Picacho ({ $program }): { $error }
cli-shim-lost = Perdeu-se o contato com o Picacho ({ $program }): { $error }
cli-shim-started-by-itself = Este programa foi iniciado por outra cópia dele mesmo. Há uma cópia dele onde deveria estar o programa do próprio Picacho? Instale o Picacho de novo.
