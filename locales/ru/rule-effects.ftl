# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

rule-effects-too-much-sent = Правила отправили { $count } сообщений с { $email } за последний час: остальные ждут следующего часа

rule-effects-template-gone = Шаблона «{ $name }», которым отвечает правило, больше нет: выберите другой в «Настройки → Правила и вид»

rule-effects-command-not-allowed = Команда «{ $command }» не разрешена на этом компьютере: разрешите её в «Настройки → Правила и вид»

rule-effects-after-sending-failed = Сообщение отправлено, но правило не смогло выполнить всё после отправки: { $error }

rule-effects-encrypted-not-forwarded = Зашифрованные сообщения правилами не пересылаются

rule-effects-too-many-commands = Слишком много команд ожидает выполнения: эта пропущена

rule-effects-command-didnt-start = Не удалось запустить { $program }

rule-effects-command-took-too-long = { $program } работал слишком долго и был остановлен

# $id: the extension's id (its folder's name)
rule-effects-extension-not-installed = Расширение «{ $id }» не установлено на этом компьютере

# $id: the extension's id; $why: what's wrong with its extension.json
rule-effects-extension-manifest = Расширение «{ $id }» использовать нельзя: его extension.json неверен ({ $why })

# $name: the extension's name
rule-effects-extension-not-allowed = Расширение «{ $name }» не разрешено на этом компьютере или изменилось с тех пор: разрешите его в «Настройки → Правила и вид»

rule-effects-extension-didnt-start = Не удалось запустить расширение «{ $name }»

rule-effects-extension-took-too-long = Расширение «{ $name }» работало слишком долго и было остановлено

rule-effects-extension-bad-answer = Расширение «{ $name }» ответило тем, что Picacho не понимает

# $detail: the first line of its error output, or its exit status
rule-effects-extension-failed = Расширение «{ $name }» завершилось с ошибкой: { $detail }
