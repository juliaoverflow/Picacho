# Picacho на русском (перевод locales/en/ask.ftl; комментарии к сообщениям — там).

ask-turn-on-first = Сначала включите «Спросить почту» в разделе Настройки → Локальный ИИ.

ask-type-a-question = Введите вопрос.

ask-no-model = Здесь пока нет модели, которая может ответить. Настройте сервер моделей или скачайте Qwen3 в разделе «Сводки».

ask-empty-answer = { $model } не дал ответа.

ask-server-bad-address = Это не адрес сервера. Укажите http:// или https:// с именем хоста, например http://127.0.0.1:11434.

ask-server-off = Ваша организация не разрешает отправлять почту на серверы моделей.

ask-server-internet = Этот сервер находится в интернете. Можно использовать только серверы на этом устройстве или в вашей сети.

ask-server-not-this-computer = Здесь можно использовать только сервер моделей на этом устройстве.

ask-server-unresolved = Имя этого сервера не найдено.

ask-server-unreachable = Не удалось связаться с сервером моделей.

ask-server-answered = Сервер моделей ответил { $status }.

ask-server-unreadable = Не удалось прочитать ответ сервера моделей.

ask-server-choose-a-model = Выберите модель.

ask-server-bad-key = Этот ключ нельзя использовать.

ask-server-kind-other = Другой сервер

ask-policy-sets-no-model-servers = Почта никогда не отправляется на серверы моделей.

ask-policy-sets-model-servers-here = Можно использовать только серверы моделей на этом устройстве.

ask-policy-invalid-model-servers = Параметр политики { $key } недействителен, поэтому на серверы моделей ничего не отправляется.

ask-inbox-ask-your-inbox = Спросить почту

ask-inbox-palette-keywords = вопрос ответ ИИ поиск почта

ask-inbox-placeholder = Спросите о своей почте, например: «Когда продлевается страховка машины?»

ask-inbox-ask = Спросить

ask-inbox-stop = Остановить

ask-inbox-caption = Ответы берутся из писем, вложений, событий и заметок на этом устройстве, со ссылкой на источник каждого факта.

ask-inbox-searching = Ищу в вашей почте…

ask-inbox-writing = { $model } пишет ответ…

ask-inbox-writing-plain = Пишу ответ…

ask-inbox-nothing-found = На этом устройстве ничего не нашлось. Попробуйте другие слова.

ask-inbox-uncited = Этот ответ ни на что не ссылается. Проверьте его, прежде чем на него полагаться.

ask-inbox-sources = Источники

ask-inbox-page = стр. { $page }

ask-inbox-answered-by = { $count ->
    [one] Ответил { $model } по { $count } элементу на этом устройстве.
    [few] Ответил { $model } по { $count } элементам на этом устройстве.
    [many] Ответил { $model } по { $count } элементам на этом устройстве.
   *[other] Ответил { $model } по { $count } элемента на этом устройстве.
}

ask-inbox-check = Письмо может пытаться обмануть модель. Проверяйте важное в источниках.

ask-inbox-withheld = { $count ->
    [one] { $count } зашифрованный элемент не передан серверу моделей.
    [few] { $count } зашифрованных элемента не переданы серверу моделей.
    [many] { $count } зашифрованных элементов не переданы серверу моделей.
   *[other] { $count } зашифрованного элемента не передано серверу моделей.
}

ask-inbox-switch-caption = Отвечает на вопросы по письмам, вложениям, событиям и заметкам на этом устройстве, со ссылками на источник каждого ответа.

ask-inbox-who = Задать вопрос

ask-inbox-who-caption = Отвечает сервер моделей, если он настроен, иначе модель Apple, Gemini Nano или Qwen3, если он есть на этом устройстве. Также доступно в палитре команд.

ask-inbox-open = Открыть «Спросить почту»

ask-inbox-use-a-server = Использовать сервер моделей

ask-inbox-server-caption = Ollama, llama.cpp, LM Studio или другой сервер с API, совместимым с OpenAI, на этом устройстве или в вашей сети. Зашифрованная почта передаётся только серверу на этом устройстве.

ask-inbox-server-caption-here = Ollama, llama.cpp, LM Studio или другой сервер с API, совместимым с OpenAI, на этом устройстве.

ask-inbox-server-kind = Сервер

ask-inbox-address = Адрес

ask-inbox-address-caption = Оставьте пустым для обычного адреса сервера на этом устройстве. Для сервера в вашей сети или tailnet укажите его адрес там, например http://192.168.1.20:11434.

ask-inbox-model = Модель

ask-inbox-find-models = Найти модели

ask-inbox-no-models = Сервер не предлагает ни одной модели.

ask-inbox-key = Ключ

ask-inbox-key-caption = Только если сервер его требует. Хранится в системной связке ключей.

ask-inbox-key-kept = Ключ хранится в системной связке ключей. Введите другой, чтобы заменить его.

ask-inbox-key-placeholder = Ключ

ask-inbox-forget-key = Забыть ключ

ask-inbox-context = Контекст

ask-inbox-context-caption = Сколько модель читает за раз. Больше находит больше, если сервер это поддерживает.

ask-inbox-context-k = { $size }K

ask-inbox-save = Сохранить

ask-inbox-saving = Сохраняю…

ask-inbox-server-saved = Сохранено.

ask-server-service-name = Ваш сервер моделей

ask-server-private = Зашифрованная почта не отправляется на сервер моделей на другом компьютере, а на этом устройстве нечем сделать её сводку.

ask-inbox-server-summaries = Использовать для сводок

ask-inbox-server-summaries-caption = Новая почта отправляется на сервер для сводки по мере поступления. Зашифрованная — только на сервер на этом устройстве.

ask-inbox-server-writing = Использовать для помощи в письме

ask-inbox-server-writing-caption = Ваш черновик и письмо, на которое вы отвечаете, отправляются на сервер, когда вы просите помощи. Зашифрованная почта — только на сервер на этом устройстве.
