# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

read-aloud-read-message = Прочитать вслух
read-aloud-read-digest = Прочитать вслух
read-aloud-player = Чтение вслух
read-aloud-play = Воспроизвести
read-aloud-pause = Пауза
read-aloud-play-again = Воспроизвести снова
read-aloud-previous = Предыдущее предложение
read-aloud-next = Следующее предложение
read-aloud-stop = Остановить чтение
read-aloud-speed-value = { $speed }×
read-aloud-speed = Скорость: { $speed }
read-aloud-progress = { $at } из { $count }
read-aloud-preparing = Подготовка…
read-aloud-finished = Чтение завершено.
read-aloud-shortcut-read = Прочитать вслух, приостановить или продолжить
read-aloud-shortcut-stop = Остановить чтение вслух
read-aloud-shortcut-faster = Читать вслух быстрее
read-aloud-shortcut-slower = Читать вслух медленнее
read-aloud-settings = Чтение вслух
read-aloud-settings-speed = Скорость
read-aloud-settings-speed-explained = Как быстро письма и дайджесты читаются голосами вашей системы.
read-aloud-settings-quoted = Читать цитаты и подписи
read-aloud-settings-quoted-explained = Читать также предыдущее письмо, которое цитирует ответ, и подпись отправителя.
read-aloud-from = От { $sender }.
read-aloud-subject = Тема: { $subject }.
read-aloud-no-subject = Без темы
read-aloud-received = Получено { $date } в { $time }.
read-aloud-sent = Отправлено { $date } в { $time }.
read-aloud-no-text = В этом письме нет текста.
read-aloud-attachments = { $count ->
    [one] В нём { $count } вложение.
    [few] В нём { $count } вложения.
    [many] В нём { $count } вложений.
   *[other] В нём { $count } вложения.
}
read-aloud-has-attachments = В нём есть вложения.
read-aloud-link = ссылка на { $site }
read-aloud-cut = Остальное слишком длинное, чтобы читать вслух.
read-aloud-digest-title = Ежедневный дайджест, { $day }
read-aloud-digest-count = { $category }: { $count }
read-aloud-message-gone = Этого письма больше нет.
read-aloud-unavailable = Чтение вслух недоступно на этом устройстве.
read-aloud-no-voices = На этом устройстве нет голоса для чтения. Добавьте его в настройках речи вашей системы.
read-aloud-no-sound = Нет звукового выхода для чтения вслух.
read-aloud-synthesis-failed = Голос вашей системы не смог это прочитать.
read-aloud-install-dispatcher = Для чтения вслух используется Speech Dispatcher. Установите его (пакет speech-dispatcher) вместе с голосом, например espeak-ng.
read-aloud-flatpak-needs-dispatcher = Для чтения вслух используется Speech Dispatcher на этом компьютере. Установите его (пакет speech-dispatcher) вместе с голосом, например espeak-ng, и запустите.
read-aloud-dispatcher-address = Адрес Speech Dispatcher (SPEECHD_ADDRESS) не подходит для Picacho: нужен сокет на этом компьютере.
read-aloud-dispatcher-gone = Speech Dispatcher остановлен.
read-aloud-dispatcher-silent = Speech Dispatcher не ответил.
read-aloud-dispatcher-refused = Speech Dispatcher отказал: { $reason }
