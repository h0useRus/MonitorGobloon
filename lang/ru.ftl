# Monitor Gobloon, русский.
language-name = Русский

# Tray
tray-sleep-others = Усыпить остальные экраны
tray-wake-all = Разбудить все экраны
tray-settings = Настройки
tray-exit = Выход
tray-tooltip = { $on ->
    [one] { $on } экран включён
    [few] { $on } экрана включены
   *[other] { $on } экранов включено
}{ $asleep ->
    [0] {""}
   *[other] , спят: { $asleep }
}
toast-signal = Экран { $n } ({ $name }) работает ниже своих возможностей
signal-hz = Частота { $now } Гц, доступно { $best } Гц
signal-bits = Цвет { $now } бит, доступно { $best } бит
signal-subsampled = Цвет передаётся как { $format }: текст выглядит размыто. Для RGB нужна большая полоса: ниже частота или кабель получше

# Ports, inputs, presets
port-dp = DisplayPort
port-hdmi = HDMI
port-dvi = DVI
port-vga = VGA
port-usbc = USB-C
port-internal = Встроенный
port-other = Другой
screen-builtin = Встроенный экран
input-vga = VGA { $n }
input-dvi = DVI { $n }
input-composite = Композитный { $n }
input-svideo = S-Video { $n }
input-component = Компонентный { $n }
input-dp = DisplayPort { $n }
input-hdmi = HDMI { $n }
input-usbc = USB-C { $n }
input-other = Вход { $code }
preset-srgb = sRGB
preset-native = Родной
preset-kelvin = { $n } K
preset-user = Пользовательский { $n }
preset-other = Режим { $code }

# Panel
panel-sleep-others = Усыпить остальные экраны
panel-wake-all = Разбудить все экраны
panel-settings = Настройки
panel-back = Назад
panel-close = Закрыть
panel-no-screens = Экраны не найдены.
panel-no-tray = Monitor Gobloon не запущен. Запустите его, чтобы управлять экранами.
panel-start = Запустить Monitor Gobloon
panel-usage = Monitor Gobloon: { $mem } МБ · ЦП { $cpu } %
panel-usage-tip = Сколько использует приложение в трее (память и процессор за последнюю секунду). Эта панель занимает { $panel } МБ, пока открыта, и ничего после закрытия.
screen-main = Основной
screen-sleep = Усыпить
screen-wake = Разбудить
screen-awake = Включён
screen-idle = без дела { $time }
screen-idle-of = без дела { $time } из { $limit }
screen-asleep-black = Спит · чёрный экран
screen-asleep-standby = Спит · режим ожидания
screen-standby-in = ожидание через { $time }
screen-hdr = HDR
screen-sdr = SDR
screen-sdr-tip = У этого экрана нет HDR
screen-best = Включить лучший режим
screen-reading = Читаю настройки монитора…
screen-no-ddc = Этот экран не поддерживает DDC/CI: яркость, контраст, громкость и вход недоступны.
screen-brightness = Яркость
screen-contrast = Контраст
screen-volume = Громкость
screen-input = Вход
screen-color = Цвет
screen-sleep-options = Настройки сна
screen-when-asleep = Во сне
screen-standby = Ожидание
screen-standby-tip = Собственное энергосбережение монитора через DDC/CI. Некоторые мониторы при этом отключаются, и Windows переносит их окна.
screen-standby-none = Этот монитор не умеет уходить в ожидание через DDC/CI.
screen-black = Чёрный экран
screen-black-tip = Чёрный экран: монитор остаётся подключённым, окна никуда не переезжают.
screen-auto-sleep = Усыпить через
screen-black-to-standby = Чёрный экран через
duration-off = Выкл.
duration-min = { $n } мин
duration-h = { $n } ч

# Settings
settings-hotkeys = Горячие клавиши
settings-general = Общие
settings-press = Нажмите клавиши…
settings-none = Нет
settings-hotkeys-help = Нажмите на сочетание и введите новое. Esc отменяет, Backspace очищает.
settings-taken = Эти клавиши заняты другой программой.
hotkey-sleep = Усыпить или разбудить экран { $n }
hotkey-sleep-others = Усыпить остальные экраны
hotkey-wake-all = Разбудить все экраны
hotkey-hdr = HDR на экране с указателем
hotkey-brighter = Ярче на экране с указателем
hotkey-dimmer = Темнее на экране с указателем
settings-autostart = Запускать вместе с Windows
settings-click-wakes = Будить чёрный экран щелчком
settings-hide-cursor = Скрывать указатель на чёрном экране
settings-fullscreen = Полноэкранная игра или видео считаются работой
settings-playing = Видео в окне или геймпад считаются работой
settings-signal = Проверять сигнал каждого экрана
settings-signal-toast = Сообщать, когда экран работает ниже своих возможностей
settings-theme = Тема
theme-system = Как в системе
theme-light = Светлая
theme-dark = Тёмная
settings-language = Язык
settings-accent = Цвет акцента
settings-accent-reset = Вернуть зелёный Gobloon
settings-language-system = Язык Windows
settings-version = Версия { $version }

## О программе и обновления
settings-about = О программе
settings-check-updates = Проверять новую версию при запуске и устанавливать её
about-text = Усыпляет один экран, пока остальные работают, и настраивает яркость, громкость и вход каждого экрана.
about-alpha = альфа-версия
about-created = Автор: { $name }
about-support = Поддержать разработку
about-support-tip = Внести вклад через PayPal
about-site = Сайт
about-source = Исходный код
about-issues = Сообщить о проблеме
about-releases = Выпуски
about-license = Свободная программа с открытым кодом под лицензией MIT.
star-title = Нравится Monitor Gobloon?
star-text = Звезда на GitHub помогает другим найти программу. Кнопка Star справа вверху на странице.
star-open = Поставить звезду
star-later = В другой раз
update-check = Проверить обновления
update-channel-release = Только релизы
update-channel-release-tip = Обновления приносят только финальные релизы, проверенные лучше всего.
update-channel-alpha = Также альфа-сборки
update-channel-alpha-tip = Обновления приносят самую новую сборку: альфа-сборки с последними изменениями сразу после выхода и финальные релизы.
update-channel-tip = Какие сборки обновляют Monitor Gobloon
update-checking = Поиск новой версии…
update-latest = У вас последняя версия
update-available = Доступна версия { $version }
update-install = Обновить
update-downloading = Загрузка версии { $version }…
update-error = Не удалось проверить обновления
update-debug = Отладочные сборки не обновляются
update-install-error = Не удалось установить обновление: { $error }
